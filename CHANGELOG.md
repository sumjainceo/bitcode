# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Planned
- On-chain sigma-protocol verification for confidential transfers (replaces the devnet proof attestor).
- Range proofs for 64-bit balances split into 32-bit limbs.
- Graduation of BTC pairs into an AMM pool.

## [0.4.0] — 2026-12-14

### Added
- Normative specifications BCIP-1 … BCIP-5 under `spec/`.
- Whitepaper (`paper/bitcode.tex`, PDF).
- Property-based tests (proptest) for curve invariants, ElGamal homomorphism, Merkle proofs and anchors.
- Micro-benchmarks (`examples/bench.rs`), `justfile`, `CITATION.cff`, `deny.toml`.
- Generated wire-format figures and BTC pair curve plot.
- `bitcode-core` Rust crate: BCE (exponential ElGamal on secp256k1), BIP-137 approvals,
  canonical issuance manifests, domain-separated Merkle trees, 41-byte Bitcoin anchors,
  BTC-quoted virtual-reserve curve with fee schedule.
- Anchor program `bitcode`: `initialize`, `issue_token`, `open_vault`, `shield`,
  `confidential_transfer`, `buy`, `sell`, `record_anchor`.
- `@bitcode/sdk` TypeScript SDK mirroring the Rust core, plus cross-language test vectors.
- `bitcode` CLI: `keygen`, `encrypt`, `decrypt`, `manifest`, `sign`, `verify`, `quote`, `anchor`, `vault`.
- Documentation, diagrams, explainer film and terminal demo.
