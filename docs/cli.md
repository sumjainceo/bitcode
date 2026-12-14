# CLI

```bash
pnpm install && pnpm build
node cli/dist/index.js <command>    # or: pnpm bitcode <command>
```

| Command | Does |
| --- | --- |
| `keygen` | new secp256k1 secret + compressed pubkey |
| `encrypt --pubkey --amount` | BCE ciphertext |
| `decrypt --secret --ciphertext` | amount |
| `manifest --name --symbol --uri --creator --mint --btc-pubkey --slot` | digest + approval text |
| `sign --secret --message` | BIP-137 signature |
| `verify --message --signature --pubkey` | recover and compare |
| `quote --buy <sats>` / `--sell <tokens>` | BTC pair quote |
| `anchor --epoch --leaves` | Merkle root + `OP_RETURN` script |
| `vault --mint --btc-pubkey` | vault PDA |

![terminal demo](../assets/media/bitcode-terminal-demo.gif)
