/** Canonical Bitcode issuance manifest (mirrors `manifest.rs`). */
import { sha256 } from "@noble/hashes/sha2.js";
import { concat, u64le, utf8 } from "./bytes.js";

export interface Manifest {
  creator: Uint8Array; // 32-byte Solana address
  mint: Uint8Array; // 32-byte Solana address
  name: string;
  symbol: string;
  uri: string;
  btcPubkey: Uint8Array; // 33-byte compressed key
  slot: bigint;
}

export function validateManifest(m: Manifest): void {
  const name = utf8(m.name);
  const uri = utf8(m.uri);
  if (m.creator.length !== 32 || m.mint.length !== 32) throw new Error("addresses must be 32 bytes");
  if (name.length === 0 || name.length > 32) throw new Error("name must be 1-32 bytes");
  if (!/^[A-Z0-9]{1,10}$/.test(m.symbol)) throw new Error("symbol must be 1-10 of A-Z0-9");
  if (uri.length > 200) throw new Error("uri too long");
  if (m.btcPubkey.length !== 33 || (m.btcPubkey[0] !== 2 && m.btcPubkey[0] !== 3))
    throw new Error("btcPubkey must be a compressed secp256k1 key");
}

export function encodeManifest(m: Manifest): Uint8Array {
  validateManifest(m);
  const name = utf8(m.name);
  const symbol = utf8(m.symbol);
  const uri = utf8(m.uri);
  const uriLen = new Uint8Array(2);
  new DataView(uriLen.buffer).setUint16(0, uri.length, true);
  return concat(
    utf8("BCM1"),
    m.creator,
    m.mint,
    Uint8Array.of(name.length),
    name,
    Uint8Array.of(symbol.length),
    symbol,
    uriLen,
    uri,
    m.btcPubkey,
    u64le(m.slot),
  );
}

export const manifestDigest = (m: Manifest): Uint8Array => sha256(encodeManifest(m));
