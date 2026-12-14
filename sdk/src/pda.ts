/**
 * Program-derived addresses, computed without @solana/web3.js.
 * PDA = sha256(seeds || bump || programId || "ProgramDerivedAddress"), off-curve.
 */
import { sha256 } from "@noble/hashes/sha2.js";
import { ed25519 } from "@noble/curves/ed25519.js";
import { base58 } from "@scure/base";
import { concat, u32le, utf8 } from "./bytes.js";

export const PROGRAM_ID = "3Urx51dnSm8DdzQxDgYWAqyEF8LQU3bDtGD56x3SifcH";

function onCurve(b: Uint8Array): boolean {
  try {
    ed25519.Point.fromBytes(b);
    return true;
  } catch {
    return false;
  }
}

export function findProgramAddress(seeds: Uint8Array[], programId = PROGRAM_ID): [string, number] {
  const pid = base58.decode(programId);
  for (let bump = 255; bump >= 0; bump--) {
    const h = sha256(concat(...seeds, Uint8Array.of(bump), pid, utf8("ProgramDerivedAddress")));
    if (!onCurve(h)) return [base58.encode(h), bump];
  }
  throw new Error("no viable bump");
}

export const configAddress = () => findProgramAddress([utf8("config")]);
export const tokenAddress = (mint: string) => findProgramAddress([utf8("token"), base58.decode(mint)]);
export const pairAddress = (mint: string) => findProgramAddress([utf8("pair"), base58.decode(mint)]);
export const epochAddress = (epoch: number) => findProgramAddress([utf8("epoch"), u32le(epoch)]);

/** Where a Bitcoin holder's encrypted balance for `mint` lives. */
export const vaultAddress = (mint: string, btcPubkey: Uint8Array) =>
  findProgramAddress([utf8("vault"), base58.decode(mint), btcPubkey.subarray(1)]);
