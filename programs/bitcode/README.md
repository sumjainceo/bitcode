# bitcode program

Anchor 0.31 program. See [spec/bcip-0005-program.md](../../spec/bcip-0005-program.md).

```bash
anchor build                                   # SBF build
cargo check --manifest-path programs/bitcode/Cargo.toml   # host check (CI)
```

```text
src/
├── lib.rs                     entrypoints
├── state.rs                   Config · BitcodeToken · Pair · Vault · Epoch
├── errors.rs · events.rs
├── utils.rs                   BIP-137 verification via secp256k1_recover
└── instructions/
    ├── initialize.rs          ├── shield.rs
    ├── issue_token.rs         ├── confidential_transfer.rs
    ├── open_vault.rs          ├── trade.rs (buy / sell)
    └── record_anchor.rs
```
