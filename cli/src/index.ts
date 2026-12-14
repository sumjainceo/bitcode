#!/usr/bin/env node
/**
 * bitcode — command-line tools for the Bitcode scheme.
 *
 *   bitcode keygen
 *   bitcode encrypt  --pubkey <hex> --amount <n>
 *   bitcode decrypt  --secret <hex> --ciphertext <hex>
 *   bitcode manifest --name <s> --symbol <S> --uri <u> --creator <hex32> --mint <hex32> --btc-pubkey <hex> --slot <n>
 *   bitcode sign     --secret <hex> --message <text>
 *   bitcode verify   --message <text> --signature <hex> --pubkey <hex>
 *   bitcode quote    --buy <sats> | --sell <tokens>
 *   bitcode anchor   --epoch <n> --leaves <hex,hex,...>
 *   bitcode vault    --mint <base58> --btc-pubkey <hex>
 */
import { parseArgs } from "node:util";
import { anchor, btcsig, bytes, curve, elgamal, manifest, merkle, pda, VERSION } from "@bitcode/sdk";

const { fromHex, toHex } = bytes;
const ORANGE = "\x1b[38;5;208m";
const DIM = "\x1b[2m";
const RESET = "\x1b[0m";
const color = process.stdout.isTTY && !process.env.NO_COLOR;
const paint = (c: string, s: string) => (color ? c + s + RESET : s);

export function row(label: string, value: string): string {
  return `${paint(DIM, label.padEnd(18))} ${value}`;
}

function need(v: string | undefined, name: string): string {
  if (!v) throw new Error(`missing --${name}`);
  return v;
}

export function run(argv: string[]): string[] {
  const [cmd, ...rest] = argv;
  const { values: o } = parseArgs({
    args: rest,
    strict: false,
    options: {
      pubkey: { type: "string" },
      secret: { type: "string" },
      amount: { type: "string" },
      ciphertext: { type: "string" },
      name: { type: "string" },
      symbol: { type: "string" },
      uri: { type: "string" },
      creator: { type: "string" },
      mint: { type: "string" },
      "btc-pubkey": { type: "string" },
      slot: { type: "string" },
      message: { type: "string" },
      signature: { type: "string" },
      buy: { type: "string" },
      sell: { type: "string" },
      epoch: { type: "string" },
      leaves: { type: "string" },
    },
  });
  const s = (k: string) => o[k] as string | undefined;
  const out: string[] = [];

  switch (cmd) {
    case "keygen": {
      const secret = elgamal.randomScalar();
      out.push(row("btc secret", toHex(secret)), row("btc pubkey", toHex(elgamal.publicKeyFromSecret(secret))));
      break;
    }
    case "encrypt": {
      const ct = elgamal.encrypt(fromHex(need(s("pubkey"), "pubkey")), BigInt(need(s("amount"), "amount")));
      out.push(row("ciphertext", toHex(elgamal.serialize(ct))));
      break;
    }
    case "decrypt": {
      const ct = elgamal.deserialize(fromHex(need(s("ciphertext"), "ciphertext")));
      out.push(row("amount", elgamal.decrypt(fromHex(need(s("secret"), "secret")), ct).toString()));
      break;
    }
    case "manifest": {
      const m: manifest.Manifest = {
        name: need(s("name"), "name"),
        symbol: need(s("symbol"), "symbol"),
        uri: s("uri") ?? "",
        creator: fromHex(need(s("creator"), "creator")),
        mint: fromHex(need(s("mint"), "mint")),
        btcPubkey: fromHex(need(s("btc-pubkey"), "btc-pubkey")),
        slot: BigInt(need(s("slot"), "slot")),
      };
      const d = manifest.manifestDigest(m);
      out.push(row("manifest digest", toHex(d)), "", "Sign this in your Bitcoin wallet (Sign Message):", "");
      out.push(btcsig.approvalMessage(m.mint, d));
      break;
    }
    case "sign": {
      const sig = btcsig.signMessage(fromHex(need(s("secret"), "secret")), need(s("message"), "message"));
      out.push(row("signature", toHex(sig)));
      break;
    }
    case "verify": {
      const rec = btcsig.recoverPubkey(need(s("message"), "message"), fromHex(need(s("signature"), "signature")));
      const ok = toHex(rec) === need(s("pubkey"), "pubkey").toLowerCase();
      out.push(row("recovered", toHex(rec)), row("valid", ok ? "yes" : "NO"));
      if (!ok) process.exitCode = 1;
      break;
    }
    case "quote": {
      const c = curve.newCurve();
      if (s("buy")) {
        const q = curve.quoteBuy(c, BigInt(s("buy")!));
        out.push(
          row("tokens out", (Number(q.tokensOut) / 1e6).toLocaleString("en-US")),
          row("sats to pair", q.satsToCurve.toString()),
          row("fee (sats)", q.fee.total.toString()),
          row("graduates", String(q.graduates)),
        );
      } else {
        const q = curve.quoteSell(c, BigInt(need(s("sell"), "sell")));
        out.push(row("sats out", q.satsOut.toString()));
      }
      break;
    }
    case "anchor": {
      const leaves = need(s("leaves"), "leaves").split(",").map(fromHex);
      const t = new merkle.MerkleTree(leaves);
      const script = anchor.anchorScript({ epoch: Number(need(s("epoch"), "epoch")), root: t.root });
      out.push(row("leaves", String(leaves.length)), row("root", toHex(t.root)), row("op_return", toHex(script)));
      break;
    }
    case "vault": {
      const [addr, bump] = pda.vaultAddress(need(s("mint"), "mint"), fromHex(need(s("btc-pubkey"), "btc-pubkey")));
      out.push(row("vault", addr), row("bump", String(bump)));
      break;
    }
    case "version":
    case "--version":
      out.push(`bitcode ${VERSION}`);
      break;
    default:
      out.push(
        paint(ORANGE, "bitcode") + ` ${VERSION} — Solana tokens encrypted to Bitcoin keys`,
        "",
        "commands: keygen encrypt decrypt manifest sign verify quote anchor vault version",
      );
  }
  return out;
}

if (import.meta.url === `file://${process.argv[1]}` || process.argv[1]?.endsWith("bitcode")) {
  try {
    for (const line of run(process.argv.slice(2))) console.log(line);
  } catch (e) {
    console.error(`error: ${(e as Error).message}`);
    process.exit(1);
  }
}
