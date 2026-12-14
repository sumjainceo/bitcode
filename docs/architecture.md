# Architecture

![architecture](../assets/diagrams/architecture.svg)

## Layers

**`bitcode-core`** is the single source of truth for every byte format and
formula. It compiles for the host (tests, CLI vectors) and with
`default-features = false` for the Solana program.

**`programs/bitcode`** is an Anchor program. It calls into `bitcode-core` for
curve math, manifest digests, BIP-137 digests and ciphertext arithmetic, and
uses the `secp256k1_recover` syscall for signature checks.

**`@bitcode/sdk`** re-implements the same primitives in TypeScript on top of
`@noble/curves`. CI regenerates the Rust vectors and fails if they drift.

**Anchoring service** (roadmap 0.5) batches `TokenIssued` events per epoch,
builds the Merkle tree, broadcasts the `OP_RETURN` transaction and calls
`record_anchor` after confirmation.

## Data flow

```mermaid
flowchart TB
    subgraph Bitcoin
      W[Wallet key] 
      BC[(Bitcoin chain)]
    end
    subgraph Client
      SDK["@bitcode/sdk / CLI"]
    end
    subgraph Solana
      PRG[Bitcode program]
      V[(Vaults: ciphertexts)]
      PR[(BTC pairs)]
      EP[(Epochs)]
    end
    W -- BIP-137 signature --> SDK
    SDK -- issue_token / transfer --> PRG
    PRG --> V & PR
    SVC[Anchoring service] -- OP_RETURN root --> BC
    SVC -- record_anchor --> EP
    PRG -- TokenIssued events --> SVC
```
