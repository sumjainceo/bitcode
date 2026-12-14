import { describe, expect, it } from "vitest";
import { anchor, bytes, merkle } from "../src/index.js";

describe("Merkle tree + Bitcoin anchor", () => {
  it("every leaf proves into the root for sizes 1..40", () => {
    for (let n = 1; n <= 40; n++) {
      const data = Array.from({ length: n }, (_, i) => bytes.utf8(`launch-${i}`));
      const t = merkle.MerkleTree.fromData(data);
      data.forEach((d, i) => expect(merkle.verifyProof(merkle.hashLeaf(d), t.proof(i), t.root)).toBe(true));
    }
  });

  it("tampered leaves fail", () => {
    const t = merkle.MerkleTree.fromData(["a", "b", "c"].map(bytes.utf8));
    expect(merkle.verifyProof(merkle.hashLeaf(bytes.utf8("x")), t.proof(0), t.root)).toBe(false);
  });

  it("anchor scripts round-trip", () => {
    const a = { epoch: 99, root: new Uint8Array(32).fill(5) };
    const parsed = anchor.parseAnchorScript(anchor.anchorScript(a));
    expect(parsed.epoch).toBe(99);
    expect(parsed.root).toEqual(a.root);
  });
});
