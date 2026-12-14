//! Emits cross-language test vectors consumed by the TypeScript SDK.
//!
//! ```bash
//! pnpm vectors   # regenerates test-vectors/vectors.json
//! ```

use bitcode_core::{
    anchor::Anchor,
    btcsig::{approval_message, signed_message_digest},
    curve::Curve,
    elgamal::SecretKey,
    fees::FeeSchedule,
    manifest::LaunchManifest,
    merkle::MerkleTree,
};

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    let sk = SecretKey::from_bytes(&[0x42; 32]).unwrap();
    let pk = sk.public_key();
    let mut r = [0x07u8; 32];
    r[0] = 1;
    let ct = pk.encrypt_with(250_000, &r).unwrap();

    let manifest = LaunchManifest {
        creator: [1; 32],
        mint: [2; 32],
        name: "Orange Pill",
        symbol: "OPILL",
        uri: "ipfs://bafybeigd/opill.json",
        btc_pubkey: pk.to_sec1(),
        slot: 312_448_101,
    };
    let digest = manifest.digest().unwrap();
    let msg = approval_message(&manifest.mint, &digest);

    let tree = MerkleTree::from_data(["a", "b", "c", "d", "e"]);
    let anchor = Anchor { epoch: 17, root: tree.root() };

    let q = Curve::new().quote_buy(2_500_000, &FeeSchedule::DEFAULT).unwrap();
    let s = {
        let mut c = Curve::new();
        c.buy(10_000_000, 0, &FeeSchedule::DEFAULT).unwrap();
        c.quote_sell(50_000_000_000_000, &FeeSchedule::DEFAULT).unwrap()
    };

    println!("{{");
    println!("  \"elgamal\": {{ \"secret\": \"{}\", \"pubkey\": \"{}\", \"r\": \"{}\", \"amount\": 250000, \"ciphertext\": \"{}\" }},",
        hex(&[0x42; 32]), hex(&pk.to_sec1()), hex(&r), hex(&ct.to_bytes()));
    println!(
        "  \"manifest\": {{ \"encoded\": \"{}\", \"digest\": \"{}\" }},",
        hex(&manifest.encode().unwrap()),
        hex(&digest)
    );
    println!(
        "  \"btcsig\": {{ \"message\": {:?}, \"digest\": \"{}\" }},",
        msg,
        hex(&signed_message_digest(msg.as_bytes()))
    );
    println!(
        "  \"merkle\": {{ \"leaves\": [\"a\",\"b\",\"c\",\"d\",\"e\"], \"root\": \"{}\" }},",
        hex(&tree.root())
    );
    println!("  \"anchor\": {{ \"epoch\": 17, \"script\": \"{}\" }},", hex(&anchor.to_script()));
    println!("  \"curve\": {{ \"buy_sats\": 2500000, \"tokens_out\": {}, \"sats_to_curve\": {}, \"fee_protocol\": {}, \"fee_creator\": {}, \"sell_after_buy_sats\": 10000000, \"sell_tokens\": 50000000000000, \"sell_sats_out\": {} }}",
        q.tokens_out, q.sats_to_curve, q.fee.protocol, q.fee.creator, s.sats_out);
    println!("}}");
}
