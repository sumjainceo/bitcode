# BCIP-2 — Bitcoin-signed issuance manifests

<pre>
  BCIP:      2
  Title:     Bitcoin-signed issuance manifests
  Layer:     Application
  Status:    Draft
  Type:      Standards Track
  Created:   2026-12-14
  License:   Apache-2.0
  Requires:  BCIP-1
</pre>


A Bitcode token can only be created with a signature from the creator's
Bitcoin wallet. The signature uses the standard **Sign Message** feature
(BIP-137), so any wallet that can sign a message can issue a token: Bitcoin
Core, Electrum, Sparrow, hardware wallets.

## 1. Manifest

The manifest is a canonical byte string:

```text
"BCM1" | creator[32] | mint[32] | u8 len | name | u8 len | symbol
       | u16le len | uri | btc_pubkey[33] | slot u64le
```

| Field | Rule |
| --- | --- |
| `name` | 1–32 bytes UTF-8 |
| `symbol` | 1–10 characters `A–Z 0–9` |
| `uri` | ≤ 200 bytes |
| `btc_pubkey` | compressed secp256k1 key (`02`/`03`) |
| `slot` | recent Solana slot; the program accepts manifests ≤ 1 500 slots old |

`manifest_digest = SHA256(manifest)`.

## 2. Approval message

The wallet signs this human-readable text:

```text
Bitcode launch approval v1
mint: <mint hex>
manifest: <manifest digest hex>
```

The digest signed is the Bitcoin Signed Message hash:
`SHA256d(varint(24) "Bitcoin Signed Message:\n" varint(len) message)`.

## 3. On-chain verification

`issue_token` rebuilds the manifest from instruction data, recomputes the
digest, and calls Solana's native `secp256k1_recover` syscall on the 65-byte
compact signature. The recovered key must equal `btc_pubkey`.

On success the program:

1. mints **1 000 000 000** tokens (6 decimals) to the pair vault,
2. **revokes the mint authority** — supply is fixed forever,
3. stores `BitcodeToken { creator, btc_pubkey, manifest_digest, … }`,
4. opens the BTC pair with canonical curve parameters,
5. emits `TokenIssued`.

## Try it

```bash
bitcode keygen
bitcode manifest --name "Orange Pill" --symbol OPILL --uri ipfs://… \
  --creator <hex32> --mint <hex32> --btc-pubkey <hex33> --slot 312448101
bitcode sign --secret <hex> --message "$(cat approval.txt)"
bitcode verify --message "$(cat approval.txt)" --signature <hex65> --pubkey <hex33>
```
