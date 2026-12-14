# FAQ

**Is Bitcode a bridge?**
No. BTC never leaves Bitcoin through Bitcode. Bitcode uses Bitcoin *keys* for
signing and encryption and the Bitcoin *chain* for timestamps. The BTC pair
uses an existing wrapped-BTC SPL mint.

**Is this a new cipher?**
No — and that is deliberate. BCE is textbook exponential ElGamal on the
secp256k1 curve. What is new is applying it so that Solana token balances are
encrypted to existing Bitcoin keys.

**Do I need a new wallet?**
You need a Solana wallet to pay fees and any Bitcoin wallet that supports
Sign Message. The BCE secret is your Bitcoin secret; the SDK never sends it
anywhere.

**Why only 32 bits per ciphertext?**
Decryption solves a discrete log; 32 bits keeps it to milliseconds. Larger
balances are split into limbs.

**Is it audited / live on mainnet?**
No. See [security](security.md) and [evidence](evidence.md).
