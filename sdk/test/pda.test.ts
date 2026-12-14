import { describe, expect, it } from "vitest";
import { elgamal, pda } from "../src/index.js";

describe("PDAs", () => {
  it("derive deterministic off-curve addresses", () => {
    const [a, bumpA] = pda.configAddress();
    const [b] = pda.configAddress();
    expect(a).toBe(b);
    expect(bumpA).toBeGreaterThanOrEqual(0);
  });

  it("vault address is a function of the Bitcoin key", () => {
    const mint = "So11111111111111111111111111111111111111112";
    const k1 = elgamal.publicKeyFromSecret(new Uint8Array(32).fill(1));
    const k2 = elgamal.publicKeyFromSecret(new Uint8Array(32).fill(2));
    expect(pda.vaultAddress(mint, k1)[0]).not.toBe(pda.vaultAddress(mint, k2)[0]);
  });
});
