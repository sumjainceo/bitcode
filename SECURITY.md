# Security Policy

## Status

Bitcode is **experimental software that has not been audited**. The program
targets Solana devnet. Do not use it to hold value you cannot afford to lose.

Known limitations are tracked in [docs/security.md](docs/security.md).

## Reporting a vulnerability

Please report vulnerabilities privately through
[GitHub Security Advisories](https://github.com/sumjainceo/bitcode/security/advisories/new).
Include a description, affected component (`bitcode-core`, program, SDK, CLI)
and a proof of concept if possible. We aim to acknowledge reports within
72 hours.

## Scope

| In scope | Out of scope |
| --- | --- |
| `crates/bitcode-core`, `programs/bitcode`, `sdk`, `cli` | Third-party wallets, RPC providers, wrapped-BTC issuers |
