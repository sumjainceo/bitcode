/** Domain-separated SHA-256 Merkle tree (mirrors `merkle.rs`). */
import { sha256 } from "@noble/hashes/sha2.js";
import { concat, equal } from "./bytes.js";

export const hashLeaf = (data: Uint8Array): Uint8Array => sha256(concat(Uint8Array.of(0), data));
export const hashNode = (l: Uint8Array, r: Uint8Array): Uint8Array => sha256(concat(Uint8Array.of(1), l, r));

export interface ProofStep {
  hash: Uint8Array;
  side: "left" | "right";
}

export class MerkleTree {
  readonly levels: Uint8Array[][];

  constructor(leaves: Uint8Array[]) {
    this.levels = leaves.length ? [leaves] : [];
    while ((this.levels.at(-1)?.length ?? 0) > 1) {
      const prev = this.levels.at(-1)!;
      const next: Uint8Array[] = [];
      for (let i = 0; i < prev.length; i += 2) {
        next.push(i + 1 < prev.length ? hashNode(prev[i]!, prev[i + 1]!) : prev[i]!);
      }
      this.levels.push(next);
    }
  }

  static fromData(items: Uint8Array[]): MerkleTree {
    return new MerkleTree(items.map(hashLeaf));
  }

  get root(): Uint8Array {
    return this.levels.at(-1)?.[0] ?? new Uint8Array(32);
  }

  proof(index: number): ProofStep[] {
    if (index < 0 || index >= (this.levels[0]?.length ?? 0)) throw new Error("leaf index out of range");
    const steps: ProofStep[] = [];
    for (const level of this.levels.slice(0, -1)) {
      const sib = index ^ 1;
      if (sib < level.length) steps.push({ hash: level[sib]!, side: sib < index ? "left" : "right" });
      index >>= 1;
    }
    return steps;
  }
}

export function verifyProof(leaf: Uint8Array, proof: ProofStep[], root: Uint8Array): boolean {
  const acc = proof.reduce((h, s) => (s.side === "left" ? hashNode(s.hash, h) : hashNode(h, s.hash)), leaf);
  return equal(acc, root);
}
