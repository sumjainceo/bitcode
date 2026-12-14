import { describe, expect, it } from "vitest";
import { btcsig, elgamal } from "../src/index.js";

const secret = new Uint8Array(32).fill(0x42);
const pub = elgamal.publicKeyFromSecret(secret);

describe("Bitcoin Signed Message", () => {
  it("sign → recover yields the creator key", () => {
    const msg = btcsig.approvalMessage(new Uint8Array(32).fill(9), new Uint8Array(32).fill(7));
    for (const kind of ["p2pkh", "p2sh-p2wpkh", "p2wpkh"] as const) {
      const sig = btcsig.signMessage(secret, msg, kind);
      expect(sig.length).toBe(65);
      expect(btcsig.recoverPubkey(msg, sig)).toEqual(pub);
    }
  });

  it("a different message recovers a different key", () => {
    const sig = btcsig.signMessage(secret, "a");
    expect(btcsig.recoverPubkey("b", sig)).not.toEqual(pub);
  });

  it("rejects malformed headers", () => {
    const sig = btcsig.signMessage(secret, "a");
    sig[0] = 26;
    expect(() => btcsig.recoverPubkey("a", sig)).toThrow();
  });
});
