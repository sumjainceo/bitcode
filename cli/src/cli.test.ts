import { test } from "node:test";
import assert from "node:assert/strict";
import { run } from "./index.js";

const SECRET = "42".repeat(32);
const PUB = "0324653eac434488002cc06bbfb7f10fe18991e35f9fe4302dbea6d2353dc0ab1c";

const value = (lines: string[], label: string) =>
  lines.find((l) => l.includes(label))!.split(/\s+/).at(-1)!;

test("encrypt → decrypt round trip", () => {
  const ct = value(run(["encrypt", "--pubkey", PUB, "--amount", "1234"]), "ciphertext");
  assert.equal(value(run(["decrypt", "--secret", SECRET, "--ciphertext", ct]), "amount"), "1234");
});

test("sign → verify", () => {
  const sig = value(run(["sign", "--secret", SECRET, "--message", "hi"]), "signature");
  const out = run(["verify", "--message", "hi", "--signature", sig, "--pubkey", PUB]);
  assert.equal(value(out, "valid"), "yes");
});

test("anchor produces an OP_RETURN script", () => {
  const out = run(["anchor", "--epoch", "1", "--leaves", ["11", "22"].map((b) => b.repeat(32)).join(",")]);
  assert.match(value(out, "op_return"), /^6a29425443440100000001/);
});

test("help lists commands", () => {
  assert.ok(run([]).some((l) => l.includes("commands")));
});
