<p align="center">
  <img src="assets/brand/bitcode-banner.png" alt="bitcode — Solana tokens, encrypted to Bitcoin keys" width="100%">
</p>

<p align="center">
  <a href="https://github.com/sumjainceo/bitcode/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/sumjainceo/bitcode/ci.yml?branch=main&style=for-the-badge&label=CI&labelColor=111111&color=FE7701" alt="CI"></a>
  <img src="https://img.shields.io/badge/version-0.4.0-FE7701?style=for-the-badge&labelColor=111111" alt="version">
  <img src="https://img.shields.io/badge/license-Apache--2.0-FE7701?style=for-the-badge&labelColor=111111" alt="license">
  <img src="https://img.shields.io/badge/status-devnet%20%C2%B7%20pre--audit-FE7701?style=for-the-badge&labelColor=111111" alt="status">
</p>
<p align="center">
  <img src="https://img.shields.io/badge/Bitcoin-secp256k1-111111?style=flat-square&logo=bitcoin&logoColor=FE7701" alt="Bitcoin">
  <img src="https://img.shields.io/badge/Solana-Anchor%200.31-111111?style=flat-square&logo=solana&logoColor=FE7701" alt="Solana">
  <img src="https://img.shields.io/badge/Rust-no__std%20core-111111?style=flat-square&logo=rust&logoColor=FE7701" alt="Rust">
  <img src="https://img.shields.io/badge/TypeScript-SDK%20%2B%20CLI-111111?style=flat-square&logo=typescript&logoColor=FE7701" alt="TypeScript">
  <img src="https://img.shields.io/badge/tests-59%20passing-111111?style=flat-square&logo=vitest&logoColor=FE7701" alt="tests">
</p>

<p align="center">
  <a href="#-how-it-works">How it works</a> ·
  <a href="#-bitcode-encryption">Encryption</a> ·
  <a href="#-quick-start">Quick start</a> ·
  <a href="#-architecture">Architecture</a> ·
  <a href="#-repository">Repository</a> ·
  <a href="#-documentation">Docs</a> ·
  <a href="#-roadmap">Roadmap</a>
</p>

---

**Bitcode is a scheme for launching tokens on Solana that run on Bitcoin cryptography.**
A Bitcode token is a regular SPL token, but it can only be issued with a signature from the
creator's **Bitcoin wallet**, its balances are **encrypted to Bitcoin keys**, it trades
**against BTC** from the first block, and its launch record is **anchored to the Bitcoin chain**.

Solana gives you speed. Bitcoin gives you the keys people already hold and the ledger they trust.
Bitcode joins them without a bridge and without a new seed phrase.

<p align="center">
  <a href="assets/media/bitcode-how-it-works.mp4"><img src="assets/media/bitcode-how-it-works.gif" width="760" alt="Bitcode explainer: a Bitcoin key signs the issuance, the token is minted on Solana, balances are encrypted to Bitcoin keys, the token trades against BTC and the epoch is anchored to Bitcoin"></a>
  <br>
  <sub>▶ <a href="assets/media/bitcode-how-it-works.mp4">Watch in full quality (MP4, 19 s)</a></sub>
</p>

## ⚡ How it works

<p align="center">
  <img src="assets/diagrams/pipeline.svg" alt="Bitcode pipeline" width="100%">
</p>

| # | Stage | What happens | Code |
| :-: | --- | --- | --- |
| **1** | **Bitcoin-signed issuance** | The creator signs the token manifest with any Bitcoin wallet (BIP-137 *Sign Message*). The program recovers the key with `secp256k1_recover` and rejects anything else. | [`btcsig.rs`](crates/bitcode-core/src/btcsig.rs) · [`issue_token.rs`](programs/bitcode/src/instructions/issue_token.rs) |
| **2** | **Fixed-supply mint** | 1 000 000 000 tokens are minted once, the mint authority is revoked, the manifest digest is stored on-chain. | [`manifest.rs`](crates/bitcode-core/src/manifest.rs) |
| **3** | **Encrypted vaults** | Holders shield tokens into vaults whose balances are ElGamal ciphertexts under their **Bitcoin public key**. Transfers move encrypted amounts. | [`elgamal.rs`](crates/bitcode-core/src/elgamal.rs) · [`confidential_transfer.rs`](programs/bitcode/src/instructions/confidential_transfer.rs) |
| **4** | **BTC pair** | Every token opens a market against wrapped BTC on a virtual-reserve curve priced in sats. | [`curve.rs`](crates/bitcode-core/src/curve.rs) · [`trade.rs`](programs/bitcode/src/instructions/trade.rs) |
| **5** | **Bitcoin anchor** | Manifests are batched into epochs; each Merkle root is committed to Bitcoin in a 41-byte `OP_RETURN`. | [`merkle.rs`](crates/bitcode-core/src/merkle.rs) · [`anchor.rs`](crates/bitcode-core/src/anchor.rs) |

## 🔐 Bitcode Encryption

<p align="center">
  <img src="assets/diagrams/encryption.svg" alt="BCE: key, encrypt, compute, decrypt" width="100%">
</p>

**BCE** is exponential ElGamal over **secp256k1** — the curve every Bitcoin wallet already uses.
That single choice is what makes the scheme work: the key that holds your BTC is the key that
opens your token balance.

```text
P = sk·G                     your Bitcoin public key
C = ( r·G ,  m·G + r·P )     an encrypted amount, 66 bytes on-chain
C₁ ⊕ C₂  =  Enc(m₁ + m₂)     the program adds and subtracts without seeing m
m·G = S − sk·R               only the Bitcoin key holder can open it
```

| Operation | Public on Solana | Encrypted |
| --- | --- | --- |
| `shield` | depositor, amount, vault | resulting balance |
| `confidential_transfer` | vaults, `r·G`, signer | **amount**, **both balances** |

<details>
<summary><b>Why the two legs share <code>r</code></b></summary>

To move `m` from Alice to Bob, the client encrypts `m` under Alice's key (debit) and Bob's key
(credit) with the same randomness. The program checks both legs carry the same `r·G`, subtracts
the debit from Alice and adds the credit to Bob. Equality and range proofs are attested off-chain
in v0.4 and move fully on-chain in v0.6 — see [security](docs/security.md).

```mermaid
flowchart LR
    A["Alice · Enc_A(1,000,000)"] -- "⊖ Enc_A(250,000)" --> A2["Alice · Enc_A(750,000)"]
    B["Bob · Enc_B(0)"] -- "⊕ Enc_B(250,000)" --> B2["Bob · Enc_B(250,000)"]
```
</details>

Full specification → [docs/encryption.md](docs/encryption.md)

## 🚀 Quick start

```bash
git clone https://github.com/sumjainceo/bitcode && cd bitcode

# Rust core — 35 tests, including sign→recover and encrypt→decrypt
cargo test --all-features

# End-to-end walkthrough, fully offline
cargo run --release --example walkthrough --all-features

# TypeScript SDK + CLI — 24 tests, including Rust⇄TS byte-for-byte vectors
pnpm install && pnpm build && pnpm test
```

<p align="center">
  <a href="assets/media/bitcode-terminal-demo.mp4"><img src="assets/media/bitcode-terminal-demo.gif" width="760" alt="Terminal running the Bitcode walkthrough"></a>
</p>

### Use the CLI

```console
$ pnpm bitcode keygen
btc secret         9f3c…
btc pubkey         02a1…

$ pnpm bitcode encrypt --pubkey 02a1… --amount 250000
ciphertext         03c01d16a85cb1b85a40f1091a5707…

$ pnpm bitcode quote --buy 2500000
tokens out         81,783,520.569
sats to pair       2475247
fee (sats)         24754
graduates          false

$ pnpm bitcode anchor --epoch 17 --leaves <digest>,<digest>
op_return          6a29425443440100000011…
```

### Use the SDK

```ts
import { elgamal, btcsig, manifest, pda } from "@bitcode/sdk";

const ct = elgamal.encrypt(btcPubkey, 250_000n);          // encrypt to a Bitcoin key
const amount = elgamal.decrypt(btcSecret, ct);            // 250000n

const digest = manifest.manifestDigest(m);
const sig = btcsig.signMessage(btcSecret, btcsig.approvalMessage(m.mint, digest));

const [vault] = pda.vaultAddress(mint, btcPubkey);        // where that key's balance lives
```

## 🏗 Architecture

<p align="center">
  <img src="assets/diagrams/architecture.svg" alt="Bitcode architecture" width="100%">
</p>

```mermaid
sequenceDiagram
    autonumber
    participant W as Bitcoin wallet
    participant C as SDK / CLI
    participant P as Bitcode program
    participant A as Anchoring service
    participant B as Bitcoin
    C->>W: approval message (mint + manifest digest)
    W-->>C: BIP-137 signature
    C->>P: issue_token
    P->>P: secp256k1_recover ✔ · mint · revoke authority · open BTC pair
    C->>P: open_vault · shield · confidential_transfer
    A->>B: OP_RETURN  BTCD | 01 | epoch | merkle root
    A->>P: record_anchor(epoch, root, txid, height)
```

<details>
<summary><b>Program accounts and instructions</b></summary>

| Account | Seeds | Holds |
| --- | --- | --- |
| `Config` | `config` | admin, anchor authority, BTC mint, treasury, fees |
| `BitcodeToken` | `token, mint` | creator, **Bitcoin pubkey**, manifest digest, anchored epoch |
| `Pair` | `pair, mint` | virtual & real reserves, graduation flag |
| `Vault` | `vault, mint, btc_pubkey_x` | **66-byte ciphertext**, nonce |
| `Epoch` | `epoch, n` | Merkle root, **Bitcoin txid**, height |

Instructions: `initialize` · `issue_token` · `open_vault` · `shield` · `confidential_transfer` ·
`buy` · `sell` · `record_anchor` → [docs/program.md](docs/program.md)
</details>

## 📈 BTC pair

| Parameter | Value |
| --- | --- |
| Supply | 1 000 000 000 (6 decimals), fixed |
| On the curve / liquidity reserve | 800 M / 200 M |
| Initial virtual reserves | 0.30 BTC × 1 073 M tokens |
| Graduation | ≈ 0.879 BTC real reserve |
| Fees | 0.50 % protocol + 0.50 % creator, capped at 5 % |
| Rounding | fees up, outputs down — splitting an order never wins |

→ [docs/btc-pair.md](docs/btc-pair.md)

## ⛓ Bitcoin anchor

```text
6a 29 | 42 54 43 44 | 01 | 00 00 00 11 | fe14a542…70ead97b
 │  │    "BTCD"      ver    epoch 17      merkle root of the epoch's manifests
 │  └ push 41 bytes
 └ OP_RETURN
```

→ [docs/anchoring.md](docs/anchoring.md)

## 📂 Repository

```text
bitcode/
├── crates/bitcode-core/      Rust reference implementation (no_std-ready)
│   ├── src/elgamal.rs        BCE — ElGamal on secp256k1
│   ├── src/btcsig.rs         BIP-137 approvals
│   ├── src/manifest.rs       canonical issuance manifest
│   ├── src/merkle.rs         domain-separated Merkle tree
│   ├── src/anchor.rs         41-byte OP_RETURN payload
│   ├── src/curve.rs          BTC-quoted curve
│   ├── src/fees.rs           fee schedule
│   └── examples/             walkthrough · test-vector generator
├── programs/bitcode/         Anchor program (8 instructions)
├── sdk/                      @bitcode/sdk (TypeScript)
├── cli/                      bitcode CLI
├── test-vectors/             Rust → TypeScript conformance vectors
├── docs/                     specification and guides
├── scripts/media/            reproducible renders of every visual
└── assets/                   brand, diagrams, film, demo
```

## ✅ Verification

| Check | Command | Result |
| --- | --- | --- |
| Rust core | `cargo test --all-features` | 35 passed |
| Lints | `cargo clippy --all-targets --all-features -- -D warnings` | clean |
| SDK | `pnpm --filter @bitcode/sdk test` | 20 passed |
| CLI | `pnpm --filter @bitcode/cli test` | 4 passed |
| Program | `cargo check --manifest-path programs/bitcode/Cargo.toml` | builds |
| Rust ⇄ TS | `test-vectors/vectors.json` regenerated in CI | identical |

Deployment and on-chain records are tracked in the [evidence register](docs/evidence.md) and are
marked *not yet* until a signature exists.

## 📚 Documentation

| Guide | |
| --- | --- |
| [Overview](docs/overview.md) | the idea, lifecycle, repository map |
| [Encryption (BCE)](docs/encryption.md) | construction, encoding, transfers, privacy table |
| [Issuance](docs/issuance.md) | manifest format, approval message, on-chain check |
| [BTC pair](docs/btc-pair.md) | curve, fees, graduation |
| [Anchoring](docs/anchoring.md) | Merkle tree, payload, verification |
| [Architecture](docs/architecture.md) | layers and data flow |
| [Program reference](docs/program.md) | accounts, instructions, events, errors |
| [SDK](docs/sdk.md) · [CLI](docs/cli.md) | developer tooling |
| [Security](docs/security.md) | guarantees and known limitations |
| [Roadmap](docs/roadmap.md) · [FAQ](docs/faq.md) · [Evidence](docs/evidence.md) | |

## 🗺 Roadmap

- [x] **0.1** BTC-quoted curve and fee math
- [x] **0.2** Manifests, Merkle tree, Bitcoin anchor payload
- [x] **0.3** Bitcoin-signed issuance, Anchor program
- [x] **0.4** BCE encrypted vaults, TypeScript SDK, CLI, cross-language vectors
- [ ] **0.5** Devnet deployment · anchoring service on Bitcoin signet
- [ ] **0.6** On-chain equality + range proofs (removes the proof attestor)
- [ ] **0.7** Graduation into an AMM pool · 64-bit balances
- [ ] **0.8** External audit → **1.0** mainnet

## 🧱 Built with

<p align="center">
  <img src="assets/brand/built-with.svg" alt="Built with Bitcoin, Solana, Rust, TypeScript, Node.js, pnpm, Vitest and GitHub Actions" width="760">
</p>

---

<p align="center">
  <img src="assets/brand/bitcode-logo.jpg" alt="bitcode" width="72">
  <br>
  <b>bitcode</b> · Solana tokens, encrypted to Bitcoin keys
  <br>
  <sub><a href="LICENSE">Apache-2.0</a> · <a href="NOTICE">Notice</a> · <a href="CONTRIBUTING.md">Contributing</a> · <a href="SECURITY.md">Security</a></sub>
  <br>
  <sub>Experimental, unaudited software. Logos identify technologies Bitcode is built with and do not imply endorsement.</sub>
</p>
