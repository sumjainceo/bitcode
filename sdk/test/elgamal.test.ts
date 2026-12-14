import { describe, expect, it } from "vitest";
import { elgamal } from "../src/index.js";

const alice = new Uint8Array(32).fill(0x11);
const bob = new Uint8Array(32).fill(0x22);
const A = elgamal.publicKeyFromSecret(alice);
const B = elgamal.publicKeyFromSecret(bob);

describe("Bitcode Encryption", () => {
  it("round-trips amounts", () => {
    for (const m of [0n, 1n, 546n, 21_000_000n, 4_294_967_295n]) {
      expect(elgamal.decrypt(alice, elgamal.encrypt(A, m))).toBe(m);
    }
  });

  it("supports homomorphic confidential transfers", () => {
    let a = elgamal.addPlain(elgamal.zero(), 1_000n);
    let b = elgamal.zero();
    const { debit, credit } = elgamal.transferLegs(A, B, 250n);
    a = elgamal.sub(a, debit);
    b = elgamal.add(b, credit);
    expect(elgamal.decrypt(alice, a)).toBe(750n);
    expect(elgamal.decrypt(bob, b)).toBe(250n);
    expect(debit.r.equals(credit.r)).toBe(true);
  });

  it("is randomized — same amount, different ciphertexts", () => {
    const x = elgamal.serialize(elgamal.encrypt(A, 5n));
    const y = elgamal.serialize(elgamal.encrypt(A, 5n));
    expect(x).not.toEqual(y);
  });

  it("serializes the identity", () => {
    const z = elgamal.zero();
    expect(elgamal.deserialize(elgamal.serialize(z)).r.is0()).toBe(true);
  });

  it("rejects out-of-range amounts", () => {
    expect(() => elgamal.encrypt(A, 2n ** 32n)).toThrow();
  });
});
