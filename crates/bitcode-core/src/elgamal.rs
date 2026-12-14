//! **Bitcode Encryption (BCE)** — token amounts encrypted to Bitcoin keys.
//!
//! BCE is exponential ElGamal over **secp256k1**, the curve every Bitcoin
//! wallet already uses. A Solana token balance is stored as a ciphertext that
//! only the holder's Bitcoin private key can open, while the program can still
//! add and subtract encrypted amounts without seeing them.
//!
//! ```text
//! keypair     sk ∈ Zn,  P = sk·G            (P is the holder's Bitcoin pubkey)
//! encrypt     r ← random,  C = (r·G,  m·G + r·P)
//! add         C₁ ⊕ C₂ = (R₁+R₂,  S₁+S₂)       encrypts m₁ + m₂
//! decrypt     M = S − sk·R = m·G,  then solve m with baby-step giant-step
//! ```
//!
//! Amounts are bounded to 32 bits per ciphertext (`MAX_PLAINTEXT`), which keeps
//! decryption to roughly 2¹⁶ group operations. Larger balances are split into
//! limbs by the SDK.

use k256::elliptic_curve::group::GroupEncoding;
use k256::elliptic_curve::sec1::{FromEncodedPoint, ToEncodedPoint};
use k256::elliptic_curve::PrimeField;
use k256::{AffinePoint, EncodedPoint, ProjectivePoint, Scalar};

use crate::{Error, Result};

/// Largest amount a single ciphertext can carry.
pub const MAX_PLAINTEXT: u64 = u32::MAX as u64;
/// Serialized ciphertext length: two compressed points.
pub const CIPHERTEXT_LEN: usize = 66;

/// An ElGamal ciphertext `(R, S)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ciphertext {
    /// Randomness commitment `r·G`.
    pub r: ProjectivePoint,
    /// Masked message `m·G + r·P`.
    pub s: ProjectivePoint,
}

/// A secret key (the holder's Bitcoin private key scalar).
#[derive(Clone)]
pub struct SecretKey(Scalar);

/// A public key (a compressed Bitcoin public key).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublicKey(pub ProjectivePoint);

fn scalar_from_u64(v: u64) -> Scalar {
    Scalar::from(v)
}

impl SecretKey {
    /// Builds a key from 32 big-endian bytes (a raw Bitcoin private key).
    pub fn from_bytes(bytes: &[u8; 32]) -> Result<Self> {
        let s = Option::<Scalar>::from(Scalar::from_repr((*bytes).into())).ok_or(Error::InvalidPayload)?;
        if bool::from(s.is_zero()) {
            return Err(Error::InvalidPayload);
        }
        Ok(SecretKey(s))
    }

    /// The matching public key `sk·G`.
    pub fn public_key(&self) -> PublicKey {
        PublicKey(ProjectivePoint::GENERATOR * self.0)
    }

    /// Recovers `m·G` from a ciphertext.
    pub fn decrypt_point(&self, c: &Ciphertext) -> ProjectivePoint {
        c.s - c.r * self.0
    }

    /// Decrypts a ciphertext to its amount (requires `std` for the lookup table).
    #[cfg(feature = "std")]
    pub fn decrypt(&self, c: &Ciphertext) -> Result<u64> {
        bsgs::solve(&self.decrypt_point(c)).ok_or(Error::InvalidPayload)
    }
}

impl PublicKey {
    /// Parses a 33-byte compressed SEC1 key.
    pub fn from_sec1(bytes: &[u8; 33]) -> Result<Self> {
        let ep = EncodedPoint::from_bytes(bytes).map_err(|_| Error::InvalidPayload)?;
        let ap =
            Option::<AffinePoint>::from(AffinePoint::from_encoded_point(&ep)).ok_or(Error::InvalidPayload)?;
        Ok(PublicKey(ap.into()))
    }

    /// Serializes as a 33-byte compressed SEC1 key.
    pub fn to_sec1(&self) -> [u8; 33] {
        compress(&self.0)
    }

    /// Encrypts `amount` with caller-supplied randomness `r` (32 bytes, nonzero).
    pub fn encrypt_with(&self, amount: u64, r: &[u8; 32]) -> Result<Ciphertext> {
        if amount > MAX_PLAINTEXT {
            return Err(Error::Overflow);
        }
        let r = Option::<Scalar>::from(Scalar::from_repr((*r).into())).ok_or(Error::InvalidPayload)?;
        Ok(Ciphertext {
            r: ProjectivePoint::GENERATOR * r,
            s: ProjectivePoint::GENERATOR * scalar_from_u64(amount) + self.0 * r,
        })
    }
}

impl Ciphertext {
    /// Encryption of zero with no randomness — the identity for [`Ciphertext::add`].
    pub fn zero() -> Self {
        Ciphertext { r: ProjectivePoint::IDENTITY, s: ProjectivePoint::IDENTITY }
    }

    /// Homomorphic addition.
    pub fn add(&self, other: &Ciphertext) -> Ciphertext {
        Ciphertext { r: self.r + other.r, s: self.s + other.s }
    }

    /// Homomorphic subtraction.
    pub fn sub(&self, other: &Ciphertext) -> Ciphertext {
        Ciphertext { r: self.r - other.r, s: self.s - other.s }
    }

    /// Adds a public (plaintext) amount, e.g. a deposit from a public account.
    pub fn add_plain(&self, amount: u64) -> Ciphertext {
        Ciphertext { r: self.r, s: self.s + ProjectivePoint::GENERATOR * scalar_from_u64(amount) }
    }

    /// Serializes as `R || S` (66 bytes). The identity is encoded as 33 zero bytes.
    pub fn to_bytes(&self) -> [u8; CIPHERTEXT_LEN] {
        let mut out = [0u8; CIPHERTEXT_LEN];
        out[..33].copy_from_slice(&compress(&self.r));
        out[33..].copy_from_slice(&compress(&self.s));
        out
    }

    /// Parses `R || S`.
    pub fn from_bytes(bytes: &[u8; CIPHERTEXT_LEN]) -> Result<Self> {
        Ok(Ciphertext { r: decompress(&bytes[..33])?, s: decompress(&bytes[33..])? })
    }
}

fn compress(p: &ProjectivePoint) -> [u8; 33] {
    let mut out = [0u8; 33];
    if *p == ProjectivePoint::IDENTITY {
        return out;
    }
    out.copy_from_slice(p.to_affine().to_encoded_point(true).as_bytes());
    out
}

fn decompress(b: &[u8]) -> Result<ProjectivePoint> {
    if b.iter().all(|x| *x == 0) {
        return Ok(ProjectivePoint::IDENTITY);
    }
    let arr: [u8; 33] = b.try_into().map_err(|_| Error::InvalidPayload)?;
    let opt = AffinePoint::from_bytes(&arr.into());
    Option::<AffinePoint>::from(opt).map(Into::into).ok_or(Error::InvalidPayload)
}

#[cfg(feature = "std")]
mod bsgs {
    //! Baby-step giant-step discrete log for `m < 2^32`.
    use super::*;
    use std::collections::HashMap;
    use std::sync::OnceLock;

    const BABY: u64 = 1 << 16;

    fn table() -> &'static HashMap<[u8; 33], u32> {
        static T: OnceLock<HashMap<[u8; 33], u32>> = OnceLock::new();
        T.get_or_init(|| {
            let mut map = HashMap::with_capacity(BABY as usize);
            let mut acc = ProjectivePoint::IDENTITY;
            for j in 0..BABY {
                map.insert(compress(&acc), j as u32);
                acc += ProjectivePoint::GENERATOR;
            }
            map
        })
    }

    pub fn solve(target: &ProjectivePoint) -> Option<u64> {
        let t = table();
        let giant = ProjectivePoint::GENERATOR * Scalar::from(BABY);
        let mut cur = *target;
        for i in 0..BABY {
            if let Some(j) = t.get(&compress(&cur)) {
                return Some(i * BABY + *j as u64);
            }
            cur -= giant;
        }
        None
    }
}

/// Helper for tests and the SDK: random scalar bytes from a caller RNG.
pub fn random_scalar_bytes(mut fill: impl FnMut(&mut [u8; 32])) -> [u8; 32] {
    loop {
        let mut b = [0u8; 32];
        fill(&mut b);
        if let Some(s) = Option::<Scalar>::from(Scalar::from_repr(b.into())) {
            if !bool::from(s.is_zero()) {
                return b;
            }
        }
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;

    fn key(seed: u8) -> SecretKey {
        SecretKey::from_bytes(&[seed; 32]).unwrap()
    }

    fn r(seed: u8) -> [u8; 32] {
        let mut b = [seed; 32];
        b[0] = 1;
        b
    }

    #[test]
    fn encrypt_decrypt() {
        let sk = key(0x42);
        for m in [0u64, 1, 546, 21_000_000, 1 << 31, MAX_PLAINTEXT] {
            let c = sk.public_key().encrypt_with(m, &r(9)).unwrap();
            assert_eq!(sk.decrypt(&c).unwrap(), m);
        }
    }

    #[test]
    fn homomorphic_transfer() {
        let alice = key(0x11);
        let bob = key(0x22);
        // Alice holds 1_000 encrypted to her key.
        let bal = alice.public_key().encrypt_with(1_000, &r(1)).unwrap();
        // She sends 250: the amount is encrypted under both keys with the same r.
        let debit = alice.public_key().encrypt_with(250, &r(2)).unwrap();
        let credit = bob.public_key().encrypt_with(250, &r(2)).unwrap();
        assert_eq!(alice.decrypt(&bal.sub(&debit)).unwrap(), 750);
        assert_eq!(bob.decrypt(&Ciphertext::zero().add(&credit)).unwrap(), 250);
        assert_eq!(debit.r, credit.r, "shared randomness links the two legs");
    }

    #[test]
    fn wrong_key_cannot_decrypt() {
        let c = key(1).public_key().encrypt_with(77, &r(3)).unwrap();
        assert_ne!(key(2).decrypt(&c).ok(), Some(77));
    }

    #[test]
    fn serialization_round_trip() {
        let c = key(5).public_key().encrypt_with(12345, &r(4)).unwrap();
        assert_eq!(Ciphertext::from_bytes(&c.to_bytes()).unwrap(), c);
        let z = Ciphertext::zero();
        assert_eq!(Ciphertext::from_bytes(&z.to_bytes()).unwrap(), z);
    }

    #[test]
    fn deposit_from_public_balance() {
        let sk = key(7);
        let c = Ciphertext::zero().add_plain(5_000);
        assert_eq!(sk.decrypt(&c).unwrap(), 5_000);
    }

    #[test]
    fn bitcoin_pubkey_round_trip() {
        let pk = key(0x42).public_key();
        assert_eq!(PublicKey::from_sec1(&pk.to_sec1()).unwrap(), pk);
    }

    #[test]
    fn rejects_oversized_amount() {
        assert!(key(1).public_key().encrypt_with(MAX_PLAINTEXT + 1, &r(1)).is_err());
    }
}
