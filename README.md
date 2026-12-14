<a href="assets/film/bitcode-film.mp4"><img src="assets/visuals/hero.jpg" alt="bitcode" width="100%"></a>

<img src="assets/figures/datasheet.svg" alt="secp256k1 · 66-byte ciphertext · 41-byte anchor · BIP-137 · fixed supply · BTC quote · v0.4 devnet" width="100%">

<p align="right"><sub>
<a href="#abstract">ABSTRACT</a>&ensp;·&ensp;<a href="#1-three-bindings">BINDINGS</a>&ensp;·&ensp;<a href="#2-construction">CONSTRUCTION</a>&ensp;·&ensp;<a href="#3-wire-formats">WIRE FORMATS</a>&ensp;·&ensp;<a href="#4-protocol">PROTOCOL</a>&ensp;·&ensp;<a href="#5-security-model">SECURITY</a>&ensp;·&ensp;<a href="#6-measurements">MEASUREMENTS</a>&ensp;·&ensp;<a href="#7-reproduce">REPRODUCE</a>&ensp;·&ensp;<a href="#9-specification">SPEC</a>&ensp;·&ensp;<a href="#cite">CITE</a>
</sub></p>

## Abstract

**Bitcode** binds fungible tokens on Solana to Bitcoin cryptography at three points.
*Issuance* is authorized by a signature from a Bitcoin key and verified on-chain.
*Balances* are ElGamal ciphertexts over secp256k1, addressed to Bitcoin public keys — the key
that controls a holder's bitcoin is the only key that opens their token balance, while the
program adds and subtracts amounts it cannot read. *Issuance records* are aggregated per
epoch and committed to the Bitcoin chain in 41 bytes. Every token is priced against BTC from
its first trade.

No bridge, no new seed phrase, no new cipher. Every primitive is standard and checkable with
existing Bitcoin tooling; the contribution is how they are composed.

<table>
<tr>
<td width="50%" valign="top">

**Read**

[Whitepaper (PDF)](paper/bitcode.pdf) — construction and analysis<br>
[BCIP-1 … BCIP-5](spec/) — normative specifications<br>
[Security model](docs/security.md) — guarantees and open problems

</td>
<td width="50%" valign="top">

**Run**

```bash
cargo test --all-features
cargo run --release --example walkthrough --all-features
pnpm install && pnpm build && pnpm test
```

</td>
</tr>
</table>

<p align="center">
  <a href="assets/film/bitcode-film.mp4"><img src="assets/film/bitcode-film.webp" width="100%" alt="Bitcode film"></a>
  <br><sub>Film · <a href="assets/film/bitcode-film.mp4">MP4 with sound</a> · <a href="assets/media/bitcode-how-it-works.mp4">technical walkthrough (19 s)</a></sub>
</p>

---

## 1. Three bindings

<img src="assets/visuals/issuance.jpg" alt="" width="100%">

| Binding | Mechanism | Consequence | Specified in |
| --- | --- | --- | --- |
| **Key → issuance** | BIP-137 signature over the manifest digest, checked with `secp256k1_recover` | A token cannot exist without its creator's Bitcoin wallet | [BCIP-2](spec/bcip-0002-issuance.md) |
| **Key → balance** | Exponential ElGamal on secp256k1 | Only the holder's Bitcoin key decrypts; the program computes blind | [BCIP-1](spec/bcip-0001-encryption.md) |
| **Chain → record** | Merkle root of each epoch in an `OP_RETURN` | Issuance is timestamped by Bitcoin proof-of-work | [BCIP-3](spec/bcip-0003-anchoring.md) |

The market is the fourth, economic binding: each token opens against wrapped BTC on a
virtual-reserve curve denominated in satoshis ([BCIP-4](spec/bcip-0004-btc-pair.md)).

## 2. Construction

<img src="assets/visuals/encryption.jpg" alt="" width="100%">

Let $G$ generate secp256k1 of order $n$. A holder's Bitcoin key pair is $(sk,\ P = sk \cdot G)$.
An amount $m < 2^{32}$ is encrypted with fresh $r \in \mathbb{Z}_n^{*}$:

$$
\mathsf{Enc}_P(m;\,r) \;=\; (R,\ S) \;=\; \bigl(r\cdot G,\;\; m\cdot G + r\cdot P\bigr)
$$

Ciphertexts compose without decryption, which is what lets the program maintain balances:

$$
\mathsf{Enc}_P(a;\,r_1) \oplus \mathsf{Enc}_P(b;\,r_2) \;=\; \mathsf{Enc}_P(a+b;\;r_1+r_2)
\qquad
(R,\,S) \mapsto (R,\; S + m\cdot G)\ \text{for a public deposit}
$$

The holder recovers $m\cdot G = S - sk\cdot R$ and solves the 32-bit discrete logarithm with a
$2^{16}$-entry baby-step giant-step table[^bsgs].

A transfer of $m$ from $A$ to $B$ uses **one** $r$ for both legs, so the program can check that
they belong together without learning $m$:

$$
\delta = \mathsf{Enc}_{P_A}(m;\,r),\quad \gamma = \mathsf{Enc}_{P_B}(m;\,r),\qquad
\delta.R \overset{?}{=} \gamma.R,\qquad
C_A \leftarrow C_A \ominus \delta,\quad C_B \leftarrow C_B \oplus \gamma
$$

The pair prices a token with $k = x\,y$ over virtual reserves; a buy of $\Delta x$ sats returns
$\Delta y = y - \lceil k / (x + \Delta x) \rceil$. Fees round up and outputs round down, so
$k$ is non-decreasing under any sequence of trades — a property tested on random
sequences, not just examples.

<img src="assets/figures/btc-pair-curve.svg" alt="BTC pair spot price curve" width="100%">

## 3. Wire formats

Every structure has one canonical byte encoding. The figures below are generated from the
constants in the code ([`figures.py`](scripts/media/figures.py)), and the Rust and TypeScript
encoders are held byte-identical by [`test-vectors/vectors.json`](test-vectors/vectors.json).

<img src="assets/figures/wire-ciphertext.svg" alt="BCE ciphertext layout" width="100%">
<img src="assets/figures/wire-manifest.svg" alt="Issuance manifest layout" width="100%">
<img src="assets/figures/wire-anchor.svg" alt="Bitcoin anchor script layout" width="100%">

<details>
<summary>Reference values from the test vectors</summary>

```text
btc secret         4242…4242
btc pubkey         0324653eac434488002cc06bbfb7f10fe18991e35f9fe4302dbea6d2353dc0ab1c
Enc(250000; r)     03c01d16a85cb1b85a40f1091a5707612e61383e22ae0f78607832b9647e88288c
                   03895962c8acf3e0dfca97714dc7c1c152180237a88644dae8d15bcf644eee0ca5
manifest digest    1c135eb287dc861d1977ce9aa96bd4de1e2263f2f97ae7a3f242c6861101ce38
signed-msg digest  16c846ba124761fe7e81ecce88129cce857b78be0a6b03146d7ccc28c5905114
anchor (epoch 17)  6a29425443440100000011fe14a5426fbd70c0fa73f52342afed0da0bd23c4838662ccf6b88a3070ead97b
```
</details>

## 4. Protocol

<img src="assets/visuals/anchor.jpg" alt="" width="100%">

```mermaid
sequenceDiagram
    autonumber
    participant W as Bitcoin wallet
    participant C as Client
    participant P as Bitcode program
    participant A as Anchoring service
    participant B as Bitcoin
    C->>W: approval text (mint, manifest digest)
    W-->>C: 65-byte BIP-137 signature
    C->>P: issue_token
    Note over P: recover key = btc_pubkey<br/>mint 1e9 · revoke authority · open pair
    C->>P: open_vault · shield
    C->>P: confidential_transfer(δ, γ, signature)
    Note over P: δ.R = γ.R · nonce · C_A ⊖ δ · C_B ⊕ γ
    A->>B: OP_RETURN BTCD | 01 | epoch | root
    A->>P: record_anchor(epoch, root, txid, height)
```

```mermaid
stateDiagram-v2
    direction LR
    [*] --> Issued: issue_token
    Issued --> Trading: first buy
    Trading --> Trading: buy / sell
    Trading --> Graduated: last curve token sold
    Graduated --> [*]
    Issued --> Anchored: epoch committed to Bitcoin
    Trading --> Anchored: epoch committed to Bitcoin
```

Eight instructions, five account types, seven events — [BCIP-5](spec/bcip-0005-program.md).

## 5. Security model

<img src="assets/visuals/pair.jpg" alt="" width="100%">

| Property | Holds in v0.4 | Argument |
| --- | --- | --- |
| Balance confidentiality | yes | IND-CPA of ElGamal under DDH on secp256k1 |
| Only the key holder issues | yes | ECDSA EUF-CMA; on-chain key recovery |
| Only the key holder spends | yes | signed intent bound to vault nonce |
| Fixed supply | yes | mint authority set to `None` at issuance |
| Curve cannot be drained by rounding | yes | ceil fees, floor outputs; property-tested |
| Transfer soundness (same $m$, no negative balance) | **attested** | off-chain check by a configured key |

> [!WARNING]
> Transfer soundness currently relies on an attestor key. Equality and range proofs move
> on-chain in v0.6, following Zether[^zether] and Bulletproofs[^bp]. Until then Bitcode is
> devnet software and must not hold value.

**Non-goals.** Bitcode does not move bitcoin, does not hide who transacts with whom, and an
anchor proves *when* a manifest existed — not that a token is sound or endorsed.

## 6. Measurements

Release build, single thread, 2-vCPU cloud container. Reproduce with `just bench`.

| Operation | Time |
| --- | ---: |
| BCE encrypt | 166 µs |
| BCE homomorphic add | 0.57 µs |
| BCE decrypt, $m \approx 2^{17}$ | 119 µs |
| BCE decrypt, $m \approx 2^{32}$ (worst case) | 562 ms |
| BIP-137 verify (key recovery) | 193 µs |
| Merkle tree, 1 024 leaves | 200 µs |
| Curve quote | 11 ns |

| Suite | Cases |
| --- | ---: |
| Rust unit tests | 35 |
| Property tests (256 random cases each) | 5 |
| SDK, including Rust ⇄ TypeScript vectors | 20 |
| CLI | 4 |

## 7. Reproduce

```bash
git clone https://github.com/sumjainceo/bitcode && cd bitcode
just test        # every suite
just lint        # fmt, clippy -D warnings, tsc
just bench       # table above
just demo        # walkthrough below
just paper       # typeset the whitepaper
just media       # re-render every figure and film
```

<img src="assets/media/bitcode-terminal-demo.gif" width="100%" alt="walkthrough">

<details>
<summary>Without <code>just</code></summary>

```bash
cargo test --all-features
cargo run --release --example walkthrough --all-features
pnpm install && pnpm build && pnpm test
node cli/dist/index.js quote --buy 2500000
```
</details>

## 8. Layout

```text
crates/bitcode-core   Rust reference: elgamal · btcsig · manifest · merkle · anchor · curve · fees
  tests/              property tests
  examples/           walkthrough · bench · vectors
programs/bitcode      Anchor program, 8 instructions
sdk                   @bitcode/sdk — TypeScript mirror of the core
cli                   bitcode command-line tool
spec                  BCIP-1 … BCIP-5, normative
paper                 whitepaper, LaTeX source and PDF
test-vectors          Rust-generated, TypeScript-asserted
docs                  guides, security, evidence, roadmap
scripts/media         figures, film and demo renders
```

## 9. Specification

| BCIP | Title | Status |
| ---: | --- | --- |
| 1 | [Bitcode Encryption: ElGamal over secp256k1](spec/bcip-0001-encryption.md) | Draft |
| 2 | [Bitcoin-signed issuance manifests](spec/bcip-0002-issuance.md) | Draft |
| 3 | [Bitcoin anchoring of issuance epochs](spec/bcip-0003-anchoring.md) | Draft |
| 4 | [BTC-quoted virtual-reserve pair](spec/bcip-0004-btc-pair.md) | Draft |
| 5 | [On-chain program interface](spec/bcip-0005-program.md) | Draft |

## 10. Status

| Version | Scope | State |
| --- | --- | --- |
| 0.1 – 0.4 | Core cryptography, program, SDK, CLI, conformance vectors | done |
| 0.5 | Devnet deployment, anchoring on Bitcoin signet | in progress |
| 0.6 | On-chain equality and range proofs | planned |
| 0.7 | Graduation to AMM, 64-bit balances | planned |
| 0.8 → 1.0 | External audit, mainnet | planned |

Public on-chain records are listed in the [evidence register](docs/evidence.md) and are marked
*not yet* until a signature exists.

## Cite

```bibtex
@software{bitcode2026,
  title   = {Bitcode: Solana Tokens Encrypted to Bitcoin Keys},
  author  = {{The Bitcode Authors}},
  year    = {2026},
  version = {0.4.0},
  url     = {https://github.com/sumjainceo/bitcode}
}
```

---

<sub>
Apache-2.0 · <a href="NOTICE">NOTICE</a> · <a href="CONTRIBUTING.md">CONTRIBUTING</a> · <a href="SECURITY.md">SECURITY</a> · <a href="CHANGELOG.md">CHANGELOG</a><br>
Built on Bitcoin, Solana, Rust and TypeScript. Names identify technologies and imply no endorsement. Experimental, unaudited software.
</sub>

[^bsgs]: Worst case $2^{16}$ giant steps (≈ 0.56 s); typical balances decrypt in well under a millisecond. Balances above $2^{32}$ are split into limbs by the SDK.
[^zether]: B. Bünz, S. Agrawal, M. Zamani, D. Boneh. *Zether: Towards Privacy in a Smart Contract World.* Financial Cryptography 2020.
[^bp]: B. Bünz et al. *Bulletproofs: Short Proofs for Confidential Transactions and More.* IEEE S&P 2018.
