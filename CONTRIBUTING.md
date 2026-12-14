# Contributing to Bitcode

Thanks for helping build Bitcode. This guide covers the workflow and the
standards a change needs to meet before it is merged.

## Setup

```bash
git clone https://github.com/sumjainceo/bitcode && cd bitcode
cargo test --all-features          # Rust core
pnpm install && pnpm build && pnpm test   # SDK + CLI
```

Building the on-chain program needs the Solana CLI and Anchor 0.31:

```bash
anchor build
```

## Ground rules

1. **Rust and TypeScript stay in lockstep.** Any change to an encoding, hash or
   curve formula in `crates/bitcode-core` must be mirrored in `sdk/src`, then run
   `pnpm vectors` and commit the regenerated `test-vectors/vectors.json`.
2. **Rounding favours the protocol.** Fees round up, outputs round down.
3. **No floating point** in anything that touches amounts.
4. **Every cryptographic change needs a test** that fails without it.
5. Run `cargo fmt`, `cargo clippy --all-targets --all-features -- -D warnings`
   and `pnpm typecheck` before opening a pull request.

## Commit messages

We use [Conventional Commits](https://www.conventionalcommits.org/):
`feat(core): …`, `fix(sdk): …`, `docs: …`, `ci: …`, `chore: …`.

## Security issues

Do not open public issues for vulnerabilities. See [SECURITY.md](SECURITY.md).
