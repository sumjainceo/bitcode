//! Bitcoin-key launch authorization (BIP-137 compatible).
//!
//! A Bitcode creator proves control of a Bitcoin wallet by signing a short,
//! human-readable approval message with the wallet's standard
//! "Sign Message" feature (Sparrow, Electrum, Bitcoin Core, Ledger, ...).
//!
//! The digest follows the Bitcoin Signed Message convention:
//!
//! ```text
//! SHA256d( varint(24) "Bitcoin Signed Message:\n" varint(len) message )
//! ```
//!
//! On Solana the 65-byte compact signature is checked with the native
//! `secp256k1_recover` syscall; off-chain verification is available behind the
//! `recover` feature.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;
use sha2::{Digest, Sha256};

use crate::merkle::Hash;
use crate::{Error, Result};

const PREFIX: &[u8] = b"Bitcoin Signed Message:\n";

/// Builds the human-readable approval text shown in the creator's wallet.
pub fn approval_message(mint: &[u8; 32], manifest_digest: &Hash) -> String {
    let mut s = String::from("Bitcode launch approval v1\nmint: ");
    push_hex(&mut s, mint);
    s.push_str("\nmanifest: ");
    push_hex(&mut s, manifest_digest);
    s
}

fn push_hex(s: &mut String, bytes: &[u8]) {
    for b in bytes {
        let _ = write!(s, "{b:02x}");
    }
}

fn varint(n: usize, out: &mut Vec<u8>) {
    match n {
        0..=0xfc => out.push(n as u8),
        0xfd..=0xffff => {
            out.push(0xfd);
            out.extend_from_slice(&(n as u16).to_le_bytes());
        }
        _ => {
            out.push(0xfe);
            out.extend_from_slice(&(n as u32).to_le_bytes());
        }
    }
}

/// Computes the Bitcoin Signed Message digest of `message`.
pub fn signed_message_digest(message: &[u8]) -> Hash {
    let mut buf = Vec::with_capacity(PREFIX.len() + message.len() + 4);
    varint(PREFIX.len(), &mut buf);
    buf.extend_from_slice(PREFIX);
    varint(message.len(), &mut buf);
    buf.extend_from_slice(message);
    let first = Sha256::digest(&buf);
    Sha256::digest(first).into()
}

/// Address type encoded in a BIP-137 header byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressKind {
    /// Legacy P2PKH with an uncompressed key.
    P2pkhUncompressed,
    /// Legacy P2PKH with a compressed key.
    P2pkhCompressed,
    /// Nested SegWit (P2SH-P2WPKH).
    P2shP2wpkh,
    /// Native SegWit (bech32 P2WPKH).
    P2wpkh,
}

/// A parsed 65-byte BIP-137 compact signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompactSignature {
    /// Recovery id (0..=3).
    pub recovery_id: u8,
    /// Address kind declared by the header.
    pub kind: AddressKind,
    /// `r || s`.
    pub rs: [u8; 64],
}

impl CompactSignature {
    /// Parses `header || r || s`.
    pub fn parse(sig: &[u8]) -> Result<Self> {
        if sig.len() != 65 {
            return Err(Error::InvalidSignature);
        }
        let h = sig[0];
        let kind = match h {
            27..=30 => AddressKind::P2pkhUncompressed,
            31..=34 => AddressKind::P2pkhCompressed,
            35..=38 => AddressKind::P2shP2wpkh,
            39..=42 => AddressKind::P2wpkh,
            _ => return Err(Error::InvalidSignature),
        };
        let mut rs = [0u8; 64];
        rs.copy_from_slice(&sig[1..]);
        Ok(CompactSignature { recovery_id: (h - 27) % 4, kind, rs })
    }

    /// Recovers the compressed public key that produced this signature.
    #[cfg(feature = "recover")]
    pub fn recover(&self, digest: &Hash) -> Result<[u8; 33]> {
        use k256::ecdsa::{RecoveryId, Signature, VerifyingKey};
        let sig = Signature::from_slice(&self.rs).map_err(|_| Error::InvalidSignature)?;
        let rid = RecoveryId::from_byte(self.recovery_id).ok_or(Error::InvalidSignature)?;
        let vk =
            VerifyingKey::recover_from_prehash(digest, &sig, rid).map_err(|_| Error::InvalidSignature)?;
        let point = vk.to_encoded_point(true);
        let mut out = [0u8; 33];
        out.copy_from_slice(point.as_bytes());
        Ok(out)
    }
}

/// Verifies that `sig` over the approval message was produced by `pubkey`.
#[cfg(feature = "recover")]
pub fn verify_approval(mint: &[u8; 32], manifest_digest: &Hash, sig: &[u8], pubkey: &[u8; 33]) -> Result<()> {
    let msg = approval_message(mint, manifest_digest);
    let digest = signed_message_digest(msg.as_bytes());
    let recovered = CompactSignature::parse(sig)?.recover(&digest)?;
    if &recovered == pubkey {
        Ok(())
    } else {
        Err(Error::InvalidSignature)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_matches_reference_construction() {
        // Independent construction of the same preimage.
        let msg = b"hello bitcode";
        let mut pre = alloc::vec![24u8];
        pre.extend_from_slice(b"Bitcoin Signed Message:\n");
        pre.push(msg.len() as u8);
        pre.extend_from_slice(msg);
        let expect: Hash = Sha256::digest(Sha256::digest(&pre)).into();
        assert_eq!(signed_message_digest(msg), expect);
    }

    #[test]
    fn approval_message_format() {
        let m = approval_message(&[0xab; 32], &[0x01; 32]);
        assert!(m.starts_with("Bitcode launch approval v1\nmint: abab"));
        assert!(m.ends_with(&"01".repeat(32)));
    }

    #[test]
    fn header_parsing() {
        let mut s = [0u8; 65];
        s[0] = 40;
        let p = CompactSignature::parse(&s).unwrap();
        assert_eq!(p.kind, AddressKind::P2wpkh);
        assert_eq!(p.recovery_id, 1);
        s[0] = 26;
        assert_eq!(CompactSignature::parse(&s), Err(Error::InvalidSignature));
    }

    #[cfg(feature = "recover")]
    #[test]
    fn sign_and_recover_round_trip() {
        use k256::ecdsa::SigningKey;
        let sk = SigningKey::from_slice(&[0x42; 32]).unwrap();
        let pk: [u8; 33] = sk.verifying_key().to_encoded_point(true).as_bytes().try_into().unwrap();
        let mint = [9u8; 32];
        let manifest = [7u8; 32];
        let digest = signed_message_digest(approval_message(&mint, &manifest).as_bytes());
        let (sig, rid) = sk.sign_prehash_recoverable(&digest).unwrap();
        let mut compact = [0u8; 65];
        compact[0] = 31 + rid.to_byte();
        compact[1..].copy_from_slice(&sig.to_bytes());
        verify_approval(&mint, &manifest, &compact, &pk).unwrap();
        assert!(verify_approval(&[8u8; 32], &manifest, &compact, &pk).is_err());
    }
}
