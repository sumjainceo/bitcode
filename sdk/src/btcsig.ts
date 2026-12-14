/** BIP-137 "Bitcoin Signed Message" helpers for Bitcode approvals. */
import { sha256 } from "@noble/hashes/sha2.js";
import { secp256k1 } from "@noble/curves/secp256k1.js";
import { concat, toHex, utf8 } from "./bytes.js";

const PREFIX = utf8("Bitcoin Signed Message:\n");

function varint(n: number): Uint8Array {
  if (n < 0xfd) return Uint8Array.of(n);
  if (n <= 0xffff) return Uint8Array.of(0xfd, n & 0xff, n >> 8);
  const b = new Uint8Array(5);
  b[0] = 0xfe;
  new DataView(b.buffer).setUint32(1, n, true);
  return b;
}

export function approvalMessage(mint: Uint8Array, manifestDigest: Uint8Array): string {
  return `Bitcode launch approval v1\nmint: ${toHex(mint)}\nmanifest: ${toHex(manifestDigest)}`;
}

export function signedMessageDigest(message: Uint8Array | string): Uint8Array {
  const m = typeof message === "string" ? utf8(message) : message;
  return sha256(sha256(concat(varint(PREFIX.length), PREFIX, varint(m.length), m)));
}

export type AddressKind = "p2pkh-uncompressed" | "p2pkh" | "p2sh-p2wpkh" | "p2wpkh";

const HEADER_BASE: Record<AddressKind, number> = {
  "p2pkh-uncompressed": 27,
  p2pkh: 31,
  "p2sh-p2wpkh": 35,
  p2wpkh: 39,
};

/** Signs like a Bitcoin wallet's "Sign Message" and returns the 65-byte compact signature. */
export function signMessage(secret: Uint8Array, message: string, kind: AddressKind = "p2wpkh"): Uint8Array {
  const digest = signedMessageDigest(message);
  const sig = secp256k1.sign(digest, secret, { prehash: false, format: "recovered" });
  // noble "recovered" format is recovery || r || s
  const out = new Uint8Array(65);
  out[0] = HEADER_BASE[kind] + sig[0]!;
  out.set(sig.subarray(1), 1);
  return out;
}

/** Recovers the compressed public key from a BIP-137 signature. */
export function recoverPubkey(message: string, signature: Uint8Array): Uint8Array {
  if (signature.length !== 65) throw new Error("signature must be 65 bytes");
  const header = signature[0]!;
  if (header < 27 || header > 42) throw new Error("invalid BIP-137 header");
  const recovered = new Uint8Array(65);
  recovered[0] = (header - 27) % 4;
  recovered.set(signature.subarray(1), 1);
  return secp256k1.recoverPublicKey(recovered, signedMessageDigest(message), { prehash: false });
}
