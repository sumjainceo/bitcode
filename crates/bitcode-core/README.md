# bitcode-core

Reference implementation of the Bitcode scheme in Rust. `no_std`-ready, `#![forbid(unsafe_code)]`.

| Module | |
| --- | --- |
| `elgamal` | BCE — exponential ElGamal over secp256k1 |
| `btcsig` | BIP-137 approval messages and digests (`recover` feature: key recovery) |
| `manifest` | canonical issuance manifest |
| `merkle` | domain-separated SHA-256 Merkle tree |
| `anchor` | 41-byte Bitcoin `OP_RETURN` payload |
| `curve` / `fees` | BTC-quoted virtual-reserve curve |

```bash
cargo test --all-features
cargo run --release --example walkthrough --all-features
```
