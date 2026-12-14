//! Wall-clock micro-benchmarks for the hot paths (release build).
//!
//! ```bash
//! cargo run --release --example bench --all-features
//! ```

use std::hint::black_box;
use std::time::Instant;

use bitcode_core::{
    anchor::Anchor,
    btcsig::{approval_message, signed_message_digest, verify_approval},
    curve::Curve,
    elgamal::SecretKey,
    fees::FeeSchedule,
    merkle::MerkleTree,
};
use k256::ecdsa::SigningKey;

fn bench<T>(name: &str, iters: u32, mut f: impl FnMut() -> T) {
    for _ in 0..iters.min(16) {
        black_box(f());
    }
    let t = Instant::now();
    for _ in 0..iters {
        black_box(f());
    }
    let ns = t.elapsed().as_nanos() as f64 / iters as f64;
    let (v, u) = if ns > 1e6 {
        (ns / 1e6, "ms")
    } else if ns > 1e3 {
        (ns / 1e3, "µs")
    } else {
        (ns, "ns")
    };
    println!("| {name:<34} | {v:>9.2} {u:<2} |");
}

fn main() {
    let sk = SecretKey::from_bytes(&[0x42; 32]).unwrap();
    let pk = sk.public_key();
    let mut r = [7u8; 32];
    r[0] = 1;
    let c1 = pk.encrypt_with(123_456, &r).unwrap();
    let c2 = pk.encrypt_with(654_321, &r).unwrap();
    let big = pk.encrypt_with(4_000_000_000, &r).unwrap();
    let _ = sk.decrypt(&c1); // warm the baby-step table

    let signing = SigningKey::from_slice(&[0x42; 32]).unwrap();
    let digest = [9u8; 32];
    let msg = approval_message(&[2; 32], &digest);
    let (sig, rid) = signing.sign_prehash_recoverable(&signed_message_digest(msg.as_bytes())).unwrap();
    let mut compact = [0u8; 65];
    compact[0] = 31 + rid.to_byte();
    compact[1..].copy_from_slice(&sig.to_bytes());
    let pkb = pk.to_sec1();
    let leaves: Vec<[u8; 32]> = (0..1024u32)
        .map(|i| {
            let mut b = [0u8; 32];
            b[..4].copy_from_slice(&i.to_le_bytes());
            b
        })
        .collect();

    println!("| operation                          |      time    |");
    println!("|------------------------------------|-------------:|");
    bench("BCE encrypt", 2_000, || pk.encrypt_with(42, &r).unwrap());
    bench("BCE homomorphic add", 200_000, || c1.add(&c2));
    bench("BCE serialize (66 B)", 20_000, || c1.to_bytes());
    bench("BCE decrypt, m ≈ 2^17", 200, || sk.decrypt(&c1).unwrap());
    bench("BCE decrypt, m ≈ 2^32 (worst case)", 5, || sk.decrypt(&big).unwrap());
    bench("BIP-137 verify (recover)", 2_000, || verify_approval(&[2; 32], &digest, &compact, &pkb).unwrap());
    bench("curve quote_buy", 1_000_000, || Curve::new().quote_buy(2_500_000, &FeeSchedule::DEFAULT).unwrap());
    bench("merkle tree, 1024 leaves", 500, || MerkleTree::from_data(&leaves).root());
    bench("anchor encode + parse", 1_000_000, || {
        Anchor::from_script(&Anchor { epoch: 7, root: [1; 32] }.to_script()).unwrap()
    });
}
