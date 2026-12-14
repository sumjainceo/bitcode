# Evidence register

This register links every public claim to something that can be checked.
Entries stay **“not yet”** until a verifiable record exists.

| Claim | Status | Evidence |
| --- | --- | --- |
| Rust core passes its test suite | ✅ verifiable | `cargo test --all-features` · CI |
| TS SDK matches Rust byte-for-byte | ✅ verifiable | `test-vectors/vectors.json` · `sdk/test/vectors.test.ts` |
| Program compiles | ✅ verifiable | `cargo check --manifest-path programs/bitcode/Cargo.toml` · CI |
| Program deployed to devnet | ⏳ not yet | deployment signature + program account |
| First Bitcoin-signed issuance | ⏳ not yet | `issue_token` signature, mint, BTC pubkey |
| First anchor on Bitcoin signet | ⏳ not yet | Bitcoin txid with `BTCD` `OP_RETURN` + `record_anchor` signature |
| Audit | ⏳ not yet | report link |

## Anchor ledger

| Epoch | Manifests | Root | Bitcoin txid | Height | Solana signature |
| --- | ---: | --- | --- | ---: | --- |
| — | — | — | — | — | — |
