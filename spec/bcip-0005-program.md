# BCIP-5 — On-chain program interface

<pre>
  BCIP:      5
  Title:     On-chain program interface
  Layer:     Interface
  Status:    Draft
  Type:      Standards Track
  Created:   2026-12-14
  License:   Apache-2.0
  Requires:  BCIP-1, BCIP-2, BCIP-3, BCIP-4
</pre>


Program ID (localnet/devnet config): `3Urx51dnSm8DdzQxDgYWAqyEF8LQU3bDtGD56x3SifcH`.
No deployment is claimed until recorded in [evidence](../docs/evidence.md).

## Accounts

| Account | Seeds | Purpose |
| --- | --- | --- |
| `Config` | `["config"]` | admin, anchor authority, proof attestor, BTC mint, treasury, fees |
| `BitcodeToken` | `["token", mint]` | creator, BTC pubkey, manifest digest, anchored epoch |
| `Pair` | `["pair", mint]` | virtual / real reserves, graduated flag |
| `Vault` | `["vault", mint, btc_pubkey_x]` | 66-byte ciphertext, nonce |
| `Epoch` | `["epoch", u32le]` | root, Bitcoin txid and height |

## Instructions

### `initialize`
One-time setup. Validates the fee schedule (≤ 5 %).

### `issue_token`
Verifies the BIP-137 signature, mints the fixed supply, revokes the mint
authority, opens the pair. See [issuance](bcip-0002-issuance.md).

### `open_vault`
Creates a vault for `(mint, btc_pubkey)`; rejects keys that are not on the curve.

### `shield`
Transfers public tokens into the vault's token account and adds `amount·G`
to the ciphertext.

### `confidential_transfer`
Requires (1) a BIP-137 signature from the source vault's Bitcoin key over
`"Bitcode transfer v1\n" ‖ from ‖ to ‖ nonce ‖ debit ‖ credit`, (2) equal `R`
on both legs, (3) the proof attestor co-signature (devnet phase).

### `buy` / `sell`
Trades against the BTC pair with slippage limits.

### `record_anchor`
Anchor authority records `epoch, root, btc_txid, btc_height`. Epochs are
strictly sequential.

## Events

`TokenIssued`, `VaultOpened`, `Shielded`, `ConfidentialTransferred`,
`Traded`, `PairGraduated`, `EpochAnchored`.

## Errors

| Code | Meaning |
| --- | --- |
| `InvalidBitcoinSignature` | recovered key ≠ declared BTC key |
| `InvalidManifest` | field rules violated or manifest too old |
| `InvalidFee` | fees above 5 % |
| `SlippageExceeded` | output below the caller's limit |
| `PairGraduated` | curve closed |
| `InvalidCiphertext` | bytes are not valid secp256k1 points |
| `InvalidTransferProof` | legs do not share `R` |
| `EpochOutOfOrder` | anchor epoch not `last + 1` |
