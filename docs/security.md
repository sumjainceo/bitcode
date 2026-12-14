# Security model and limitations

Bitcode is **pre-audit, devnet-stage software**. This page lists what the
current version does and does not guarantee.

## Guarantees in v0.4

| Property | Mechanism | Tested by |
| --- | --- | --- |
| Only the Bitcoin key holder can issue a token for that key | `secp256k1_recover` on BIP-137 digest | `btcsig` tests, program check |
| Fixed supply | mint authority set to `None` at issuance | program |
| Balances unreadable without the Bitcoin key | ElGamal on secp256k1 | `elgamal` tests |
| Only the source key holder can move an encrypted balance | BIP-137 signature over transfer intent + nonce | program |
| Curve cannot be drained by rounding | ceil fees / floor outputs, `k` non-decreasing | curve property tests |
| Rust and TS agree byte-for-byte | shared test vectors in CI | `vectors.test.ts` |

## Known limitations

1. **Transfer validity proofs are attested, not verified on-chain.** The
   program checks the signature and shared `R`, but proving that both legs
   encrypt the *same* `m` and that the sender's remaining balance is
   non-negative requires an equality proof and a range proof. In v0.4 a
   configured `proof_attestor` co-signs after checking these off-chain. This
   is a trust assumption and is the top item on the [roadmap](roadmap.md).
2. **Compute cost.** secp256k1 point arithmetic runs in BPF without a
   dedicated syscall; confidential transfers need a raised compute budget.
3. **Vault linkability.** Vault PDAs derive from the Bitcoin pubkey.
4. **Wrapped BTC trust.** The pair inherits the custody model of the chosen
   wrapped-BTC mint.
5. **Anchor authority.** Recording anchors is permissioned; anyone can still
   verify an anchor against Bitcoin independently.

## Not a security property

Anchoring proves *when* a manifest existed. It does not make the token
valuable, endorsed or audited.
