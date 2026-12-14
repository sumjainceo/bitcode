# TypeScript SDK

```bash
pnpm add @bitcode/sdk
```

```ts
import { elgamal, btcsig, manifest, merkle, anchor, curve, pda } from "@bitcode/sdk";

// Encrypt a balance to a Bitcoin public key
const ct = elgamal.encrypt(btcPubkey, 250_000n);
const bytes = elgamal.serialize(ct);              // 66 bytes for the vault

// Decrypt with the Bitcoin secret key
const amount = elgamal.decrypt(btcSecret, elgamal.deserialize(bytes));

// Confidential transfer legs (shared randomness)
const { debit, credit } = elgamal.transferLegs(alicePub, bobPub, 250_000n);

// Bitcoin-signed approval
const digest = manifest.manifestDigest(m);
const msg = btcsig.approvalMessage(m.mint, digest);
const sig = btcsig.signMessage(btcSecret, msg, "p2wpkh");

// Where does this Bitcoin key's vault live?
const [vault] = pda.vaultAddress(mintBase58, btcPubkey);
```

| Module | Mirrors |
| --- | --- |
| `elgamal` | `bitcode_core::elgamal` |
| `btcsig` | `bitcode_core::btcsig` |
| `manifest` | `bitcode_core::manifest` |
| `merkle` | `bitcode_core::merkle` |
| `anchor` | `bitcode_core::anchor` |
| `curve` | `bitcode_core::curve` + `fees` |
| `pda` | program seeds |

The SDK depends only on audited, dependency-free crypto libraries
(`@noble/curves`, `@noble/hashes`, `@scure/base`).
