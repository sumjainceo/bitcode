//! Property-based tests: invariants that must hold for *every* input, not
//! just the hand-picked cases in the unit tests.

use bitcode_core::{
    anchor::Anchor,
    curve::{Curve, CURVE_SUPPLY, MIN_TRADE_SATS},
    elgamal::{Ciphertext, SecretKey},
    fees::FeeSchedule,
    merkle::{hash_leaf, verify, MerkleTree},
};
use proptest::prelude::*;

const F: FeeSchedule = FeeSchedule::DEFAULT;

fn nonzero_scalar() -> impl Strategy<Value = [u8; 32]> {
    // Top byte below 0x7f keeps the value under the secp256k1 order.
    (1u8..0x7f, any::<[u8; 31]>()).prop_map(|(h, t)| {
        let mut b = [0u8; 32];
        b[0] = h;
        b[1..].copy_from_slice(&t);
        b
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// k never decreases, whatever sequence of buys and sells is applied.
    #[test]
    fn curve_invariant_never_decreases(trades in prop::collection::vec((any::<bool>(), 546u64..50_000_000), 1..40)) {
        let mut c = Curve::new();
        let k0 = c.k();
        let mut held = 0u64;
        for (is_buy, amt) in trades {
            if is_buy {
                if let Ok(q) = c.buy(amt, 0, &F) { held += q.tokens_out; }
            } else if held > 0 {
                let sell = (amt as u128 * held as u128 / 50_000_000).max(1) as u64;
                if c.sell(sell.min(held), 0, &F).is_ok() { held -= sell.min(held); }
            }
            prop_assert!(c.k() >= k0);
            prop_assert!(c.real_tokens <= CURVE_SUPPLY);
        }
    }

    /// Buying then immediately selling everything always loses money.
    #[test]
    fn round_trip_is_never_profitable(gross in MIN_TRADE_SATS * 4..200_000_000u64) {
        let mut c = Curve::new();
        let b = c.buy(gross, 0, &F).unwrap();
        if let Ok(s) = c.sell(b.tokens_out, 0, &F) {
            prop_assert!(s.sats_out < gross);
        }
    }

    /// Encryption is correct and additively homomorphic for any keys and amounts.
    #[test]
    fn elgamal_homomorphism(sk in nonzero_scalar(), r1 in nonzero_scalar(), r2 in nonzero_scalar(),
                            a in 0u64..1_000_000, b in 0u64..1_000_000) {
        let sk = SecretKey::from_bytes(&sk).unwrap();
        let pk = sk.public_key();
        let ca = pk.encrypt_with(a, &r1).unwrap();
        let cb = pk.encrypt_with(b, &r2).unwrap();
        prop_assert_eq!(sk.decrypt(&ca.add(&cb)).unwrap(), a + b);
        let (hi, lo, chi, clo) = if a >= b { (a, b, ca, cb) } else { (b, a, cb, ca) };
        prop_assert_eq!(sk.decrypt(&chi.sub(&clo)).unwrap(), hi - lo);
        prop_assert_eq!(Ciphertext::from_bytes(&ca.to_bytes()).unwrap(), ca);
    }

    /// Every leaf of every tree proves into the root; a flipped bit does not.
    #[test]
    fn merkle_proofs(leaves in prop::collection::vec(any::<[u8; 32]>(), 1..64), pick in any::<prop::sample::Index>(), bit in 0usize..256) {
        let t = MerkleTree::from_data(&leaves);
        let i = pick.index(leaves.len());
        let proof = t.proof(i).unwrap();
        prop_assert!(verify(&hash_leaf(&leaves[i]), &proof, &t.root()).is_ok());
        let mut bad = leaves[i];
        bad[bit / 8] ^= 1 << (bit % 8);
        prop_assert!(verify(&hash_leaf(&bad), &proof, &t.root()).is_err());
    }

    /// Anchor payloads round-trip and nothing else parses.
    #[test]
    fn anchor_round_trip(epoch in any::<u32>(), root in any::<[u8; 32]>(), junk in prop::collection::vec(any::<u8>(), 0..64)) {
        let a = Anchor { epoch, root };
        prop_assert_eq!(Anchor::from_script(&a.to_script()).unwrap(), a);
        if junk.len() != 43 || junk[..2] != [0x6a, 0x29] || &junk[2..6] != b"BTCD" {
            prop_assert!(Anchor::from_script(&junk).is_err());
        }
    }
}
