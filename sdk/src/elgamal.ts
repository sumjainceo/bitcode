/**
 * Bitcode Encryption (BCE): exponential ElGamal over secp256k1.
 *
 * Mirrors `crates/bitcode-core/src/elgamal.rs`. Token amounts are encrypted
 * to a holder's Bitcoin public key; the program adds and subtracts
 * ciphertexts without learning the amounts.
 */
import { secp256k1 } from "@noble/curves/secp256k1.js";
import { concat, toHex } from "./bytes.js";

const Point = secp256k1.Point;
type Pt = InstanceType<typeof Point>;
const G = Point.BASE;
const N = Point.Fn.ORDER;

export const MAX_PLAINTEXT = 0xffff_ffffn;
export const CIPHERTEXT_LEN = 66;

export interface Ciphertext {
  r: Pt;
  s: Pt;
}

const mul = (p: Pt, k: bigint): Pt => (k % N === 0n ? Point.ZERO : p.multiplyUnsafe(k % N));

function bytesToScalar(b: Uint8Array): bigint {
  const n = BigInt("0x" + toHex(b));
  if (n === 0n || n >= N) throw new Error("scalar out of range");
  return n;
}

export function publicKeyFromSecret(secret: Uint8Array): Uint8Array {
  return compress(mul(G, bytesToScalar(secret)));
}

export function pointFromSec1(bytes: Uint8Array): Pt {
  return Point.fromBytes(bytes);
}

export function compress(p: Pt): Uint8Array {
  return p.is0() ? new Uint8Array(33) : p.toBytes(true);
}

function decompress(b: Uint8Array): Pt {
  return b.every((x) => x === 0) ? Point.ZERO : Point.fromBytes(b);
}

/** Random nonzero scalar bytes (uses WebCrypto). */
export function randomScalar(): Uint8Array {
  for (;;) {
    const b = crypto.getRandomValues(new Uint8Array(32));
    const n = BigInt("0x" + toHex(b));
    if (n !== 0n && n < N) return b;
  }
}

export function encrypt(pubkey: Uint8Array, amount: bigint, r: Uint8Array = randomScalar()): Ciphertext {
  if (amount < 0n || amount > MAX_PLAINTEXT) throw new Error("amount out of range");
  const P = pointFromSec1(pubkey);
  const k = bytesToScalar(r);
  return { r: mul(G, k), s: mul(G, amount).add(mul(P, k)) };
}

export const zero = (): Ciphertext => ({ r: Point.ZERO, s: Point.ZERO });
export const add = (a: Ciphertext, b: Ciphertext): Ciphertext => ({ r: a.r.add(b.r), s: a.s.add(b.s) });
export const sub = (a: Ciphertext, b: Ciphertext): Ciphertext => ({ r: a.r.subtract(b.r), s: a.s.subtract(b.s) });
export const addPlain = (a: Ciphertext, amount: bigint): Ciphertext => ({ r: a.r, s: a.s.add(mul(G, amount)) });

export function serialize(c: Ciphertext): Uint8Array {
  return concat(compress(c.r), compress(c.s));
}

export function deserialize(b: Uint8Array): Ciphertext {
  if (b.length !== CIPHERTEXT_LEN) throw new Error("ciphertext must be 66 bytes");
  return { r: decompress(b.subarray(0, 33)), s: decompress(b.subarray(33)) };
}

let table: Map<string, number> | undefined;
const BABY = 1 << 16;

function babySteps(): Map<string, number> {
  if (table) return table;
  table = new Map();
  let acc: Pt = Point.ZERO;
  for (let j = 0; j < BABY; j++) {
    table.set(toHex(compress(acc)), j);
    acc = acc.add(G);
  }
  return table;
}

/** Decrypts with the holder's Bitcoin secret key (baby-step giant-step). */
export function decrypt(secret: Uint8Array, c: Ciphertext): bigint {
  const M = c.s.subtract(mul(c.r, bytesToScalar(secret)));
  const t = babySteps();
  const giant = mul(G, BigInt(BABY));
  let cur = M;
  for (let i = 0; i < BABY; i++) {
    const j = t.get(toHex(compress(cur)));
    if (j !== undefined) return BigInt(i) * BigInt(BABY) + BigInt(j);
    cur = cur.subtract(giant);
  }
  throw new Error("plaintext outside 32-bit range");
}

/** Builds the two legs of a confidential transfer sharing randomness. */
export function transferLegs(senderPub: Uint8Array, recipientPub: Uint8Array, amount: bigint) {
  const r = randomScalar();
  return { debit: encrypt(senderPub, amount, r), credit: encrypt(recipientPub, amount, r) };
}
