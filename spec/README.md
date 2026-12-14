# Bitcode Improvement Proposals

Normative specifications. Where an implementation and a BCIP disagree, the BCIP is
authoritative and the implementation is a bug. Byte-level conformance is enforced by
[`test-vectors/vectors.json`](../test-vectors/vectors.json).

| BCIP | Title | Layer | Status |
| ---: | --- | --- | --- |
| [1](bcip-0001-encryption.md) | Bitcode Encryption (BCE): ElGamal over secp256k1 | Cryptography | Draft |
| [2](bcip-0002-issuance.md) | Bitcoin-signed issuance manifests | Application | Draft |
| [3](bcip-0003-anchoring.md) | Bitcoin anchoring of issuance epochs | Consensus-adjacent | Draft |
| [4](bcip-0004-btc-pair.md) | BTC-quoted virtual-reserve pair | Application | Draft |
| [5](bcip-0005-program.md) | On-chain program interface | Interface | Draft |

The key words MUST, MUST NOT, SHOULD and MAY in these documents are to be interpreted as
described in RFC 2119.

## Process

1. Open an issue describing the change and the exact byte format affected.
2. Submit a pull request adding or amending a BCIP **together with** the Rust and
   TypeScript implementation and regenerated vectors.
3. A BCIP moves `Draft → Proposed → Final` only after an external review.
