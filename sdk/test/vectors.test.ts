import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { anchor, btcsig, bytes, curve, elgamal, manifest, merkle } from "../src/index.js";

const v = JSON.parse(readFileSync(new URL("../../test-vectors/vectors.json", import.meta.url), "utf8"));
const { fromHex, toHex, utf8 } = bytes;

describe("cross-language vectors (Rust ⇄ TypeScript)", () => {
  it("elgamal ciphertext matches bitcode-core", () => {
    const pk = elgamal.publicKeyFromSecret(fromHex(v.elgamal.secret));
    expect(toHex(pk)).toBe(v.elgamal.pubkey);
    const ct = elgamal.encrypt(pk, BigInt(v.elgamal.amount), fromHex(v.elgamal.r));
    expect(toHex(elgamal.serialize(ct))).toBe(v.elgamal.ciphertext);
  });

  it("manifest encoding and digest match", () => {
    const m: manifest.Manifest = {
      creator: new Uint8Array(32).fill(1),
      mint: new Uint8Array(32).fill(2),
      name: "Orange Pill",
      symbol: "OPILL",
      uri: "ipfs://bafybeigd/opill.json",
      btcPubkey: fromHex(v.elgamal.pubkey),
      slot: 312_448_101n,
    };
    expect(toHex(manifest.encodeManifest(m))).toBe(v.manifest.encoded);
    expect(toHex(manifest.manifestDigest(m))).toBe(v.manifest.digest);
  });

  it("bitcoin signed message digest matches", () => {
    const msg = btcsig.approvalMessage(new Uint8Array(32).fill(2), fromHex(v.manifest.digest));
    expect(msg).toBe(v.btcsig.message);
    expect(toHex(btcsig.signedMessageDigest(msg))).toBe(v.btcsig.digest);
  });

  it("merkle root and anchor script match", () => {
    const t = merkle.MerkleTree.fromData(v.merkle.leaves.map(utf8));
    expect(toHex(t.root)).toBe(v.merkle.root);
    expect(toHex(anchor.anchorScript({ epoch: v.anchor.epoch, root: t.root }))).toBe(v.anchor.script);
  });

  it("curve quotes match to the base unit", () => {
    const q = curve.quoteBuy(curve.newCurve(), BigInt(v.curve.buy_sats));
    expect(q.tokensOut).toBe(BigInt(v.curve.tokens_out));
    expect(q.satsToCurve).toBe(BigInt(v.curve.sats_to_curve));
    expect(q.fee.protocol).toBe(BigInt(v.curve.fee_protocol));
    expect(q.fee.creator).toBe(BigInt(v.curve.fee_creator));
    const after = curve.applyBuy(curve.newCurve(), curve.quoteBuy(curve.newCurve(), BigInt(v.curve.sell_after_buy_sats)));
    expect(curve.quoteSell(after, BigInt(v.curve.sell_tokens)).satsOut).toBe(BigInt(v.curve.sell_sats_out));
  });
});
