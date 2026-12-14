//! End-to-end walkthrough of the Bitcode scheme, fully offline.
//!
//! ```bash
//! cargo run --release --example walkthrough --all-features
//! ```

use bitcode_core::{
    anchor::Anchor,
    btcsig::{approval_message, signed_message_digest, verify_approval},
    curve::{Curve, TOKEN_UNIT},
    elgamal::{Ciphertext, SecretKey},
    fees::FeeSchedule,
    manifest::LaunchManifest,
    merkle::{hash_leaf, verify, MerkleTree},
};
use k256::ecdsa::SigningKey;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    println!("── 1. Bitcoin identity ───────────────────────────────");
    let btc_key = [0x42u8; 32];
    let signing = SigningKey::from_slice(&btc_key).unwrap();
    let creator = SecretKey::from_bytes(&btc_key).unwrap();
    let btc_pub = creator.public_key().to_sec1();
    println!("creator btc pubkey   {}", hex(&btc_pub));

    println!("\n── 2. Bitcode manifest ───────────────────────────────");
    let manifest = LaunchManifest {
        creator: [1; 32],
        mint: [2; 32],
        name: "Orange Pill",
        symbol: "OPILL",
        uri: "ipfs://bafybeigd/opill.json",
        btc_pubkey: btc_pub,
        slot: 312_448_101,
    };
    let digest = manifest.digest().unwrap();
    println!("manifest digest      {}", hex(&digest));

    println!("\n── 3. Sign with the Bitcoin wallet (BIP-137) ─────────");
    let msg = approval_message(&manifest.mint, &digest);
    let (sig, rid) = signing.sign_prehash_recoverable(&signed_message_digest(msg.as_bytes())).unwrap();
    let mut compact = [0u8; 65];
    compact[0] = 39 + rid.to_byte();
    compact[1..].copy_from_slice(&sig.to_bytes());
    verify_approval(&manifest.mint, &digest, &compact, &btc_pub).unwrap();
    println!("signature            {}…  [ok] verified", &hex(&compact)[..32]);

    println!("\n── 4. Encrypted balances (BCE) ───────────────────────");
    let alice = creator;
    let bob = SecretKey::from_bytes(&[0x24; 32]).unwrap();
    let mut a_bal = Ciphertext::zero().add_plain(1_000_000);
    let mut b_bal = Ciphertext::zero();
    let mut r = [7u8; 32];
    r[0] = 1;
    let debit = alice.public_key().encrypt_with(250_000, &r).unwrap();
    let credit = bob.public_key().encrypt_with(250_000, &r).unwrap();
    a_bal = a_bal.sub(&debit);
    b_bal = b_bal.add(&credit);
    println!("on-chain ciphertext  {}…", &hex(&credit.to_bytes())[..48]);
    println!("alice decrypts       {}", alice.decrypt(&a_bal).unwrap());
    println!("bob decrypts         {}", bob.decrypt(&b_bal).unwrap());

    println!("\n── 5. BTC pair ───────────────────────────────────────");
    let mut pair = Curve::new();
    let q = pair.buy(2_500_000, 0, &FeeSchedule::DEFAULT).unwrap();
    println!("0.025 BTC buys       {} OPILL", q.tokens_out / TOKEN_UNIT);
    println!("pair progress        {:.2}%", pair.progress_bps() as f64 / 100.0);

    println!("\n── 6. Anchor to Bitcoin ──────────────────────────────");
    let leaves = vec![digest, [3; 32], [4; 32], [5; 32]];
    let tree = MerkleTree::from_data(&leaves);
    let anchor = Anchor { epoch: 17, root: tree.root() };
    println!("OP_RETURN            {}", hex(&anchor.to_script()));
    verify(&hash_leaf(&digest), &tree.proof(0).unwrap(), &anchor.root).unwrap();
    println!("inclusion proof      [ok] manifest is in epoch 17");
}
