# BCIP-1 — Bitcode Encryption (BCE): ElGamal over secp256k1

<pre>
  BCIP:      1
  Title:     Bitcode Encryption (BCE): ElGamal over secp256k1
  Layer:     Cryptography
  Status:    Draft
  Type:      Standards Track
  Created:   2026-12-14
  License:   Apache-2.0
  Requires:  —
</pre>


BCE encrypts token amounts **to Bitcoin public keys**. It is exponential
ElGamal over secp256k1 — the curve used by every Bitcoin wallet.

## Construction

| Step | Formula |
| --- | --- |
| Key | `sk` = holder's Bitcoin secret, `P = sk·G` (their compressed BTC pubkey) |
| Encrypt | pick random `r`; `C = (R, S) = (r·G, m·G + r·P)` |
| Add | `(R₁+R₂, S₁+S₂)` encrypts `m₁ + m₂` |
| Subtract | `(R₁−R₂, S₁−S₂)` encrypts `m₁ − m₂` |
| Public deposit | `(R, S + m·G)` adds a known amount `m` |
| Decrypt | `M = S − sk·R = m·G`; recover `m` with baby-step giant-step |

![BCE](../assets/diagrams/encryption.svg)

### Plaintext bound

`m` is limited to 32 bits per ciphertext (`MAX_PLAINTEXT = 2³² − 1`) so that
decryption is ~2¹⁶ group operations with a 65 536-entry table. The SDK splits
larger balances into limbs.

### Encoding

A ciphertext is 66 bytes: `compress(R) || compress(S)`. The point at infinity
(an empty balance) is encoded as 33 zero bytes.

## Confidential transfer

To move `m` from Alice to Bob the client encrypts `m` twice **with the same
`r`**:

```text
debit  = (r·G, m·G + r·P_alice)
credit = (r·G, m·G + r·P_bob)
```

The program checks the two legs share `R`, subtracts `debit` from Alice's
vault and adds `credit` to Bob's. The amount never appears on-chain.

```mermaid
flowchart LR
    A["Alice vault<br/>Enc_A(1,000,000)"] -- "− Enc_A(250,000)" --> A2["Alice vault<br/>Enc_A(750,000)"]
    B["Bob vault<br/>Enc_B(0)"] -- "+ Enc_B(250,000)" --> B2["Bob vault<br/>Enc_B(250,000)"]
```

## What is public and what is hidden

| Operation | Public | Encrypted |
| --- | --- | --- |
| `shield` | depositor, amount, vault | resulting balance |
| `confidential_transfer` | vaults, `R`, signer | amount, both balances |
| vault address | `PDA("vault", mint, btc_pubkey_x)` | — |

Because a vault is derived from a Bitcoin public key, vault addresses are
linkable to that key. Use a fresh Bitcoin key per vault for unlinkability.

## Reference code

- Rust: [`crates/bitcode-core/src/elgamal.rs`](../crates/bitcode-core/src/elgamal.rs)
- TypeScript: [`sdk/src/elgamal.ts`](../sdk/src/elgamal.ts)
- Both are pinned to the same output by [`test-vectors/vectors.json`](../test-vectors/vectors.json).

See [security](../docs/security.md) for the proof system that completes BCE.
