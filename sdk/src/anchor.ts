/** Bitcoin OP_RETURN anchor payloads (mirrors `anchor.rs`). */
import { concat, u32be, utf8 } from "./bytes.js";

export const MAGIC = utf8("BTCD");
export const VERSION = 1;
export const PAYLOAD_LEN = 41;

export interface Anchor {
  epoch: number;
  root: Uint8Array;
}

export function anchorPayload(a: Anchor): Uint8Array {
  if (a.root.length !== 32) throw new Error("root must be 32 bytes");
  return concat(MAGIC, Uint8Array.of(VERSION), u32be(a.epoch), a.root);
}

/** `OP_RETURN OP_PUSHBYTES_41 <payload>` — add as a 0-value output. */
export function anchorScript(a: Anchor): Uint8Array {
  return concat(Uint8Array.of(0x6a, PAYLOAD_LEN), anchorPayload(a));
}

export function parseAnchorScript(script: Uint8Array): Anchor {
  if (script.length !== PAYLOAD_LEN + 2 || script[0] !== 0x6a || script[1] !== PAYLOAD_LEN)
    throw new Error("not a Bitcode anchor script");
  const p = script.subarray(2);
  if (!p.subarray(0, 4).every((b, i) => b === MAGIC[i]) || p[4] !== VERSION) throw new Error("bad magic or version");
  const epoch = new DataView(p.buffer, p.byteOffset + 5, 4).getUint32(0, false);
  return { epoch, root: p.slice(9) };
}
