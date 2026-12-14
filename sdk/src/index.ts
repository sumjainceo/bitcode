/**
 * @bitcode/sdk — Solana tokens encrypted to Bitcoin keys.
 *
 * @example
 * ```ts
 * import { elgamal, btcsig } from "@bitcode/sdk";
 * const ct = elgamal.encrypt(holderBtcPubkey, 250_000n);
 * const amount = elgamal.decrypt(holderBtcSecret, ct);
 * ```
 */
export * as anchor from "./anchor.js";
export * as btcsig from "./btcsig.js";
export * as bytes from "./bytes.js";
export * as curve from "./curve.js";
export * as elgamal from "./elgamal.js";
export * as manifest from "./manifest.js";
export * as merkle from "./merkle.js";
export * as pda from "./pda.js";

export const VERSION = "0.4.0";
