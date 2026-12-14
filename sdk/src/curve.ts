/** BTC pair pricing (mirrors `curve.rs`). All values are bigint base units. */

export const TOKEN_DECIMALS = 6;
export const TOKEN_UNIT = 10n ** 6n;
export const TOTAL_SUPPLY = 1_000_000_000n * TOKEN_UNIT;
export const CURVE_SUPPLY = 800_000_000n * TOKEN_UNIT;
export const INITIAL_VIRTUAL_SATS = 30_000_000n;
export const INITIAL_VIRTUAL_TOKENS = 1_073_000_000n * TOKEN_UNIT;
export const MIN_TRADE_SATS = 546n;

export interface FeeSchedule {
  protocolBps: number;
  creatorBps: number;
}
export const DEFAULT_FEES: FeeSchedule = { protocolBps: 50, creatorBps: 50 };

export interface CurveState {
  virtualSats: bigint;
  virtualTokens: bigint;
  realSats: bigint;
  realTokens: bigint;
  graduated: boolean;
}

export const newCurve = (): CurveState => ({
  virtualSats: INITIAL_VIRTUAL_SATS,
  virtualTokens: INITIAL_VIRTUAL_TOKENS,
  realSats: 0n,
  realTokens: CURVE_SUPPLY,
  graduated: false,
});

const divCeil = (a: bigint, b: bigint) => (a + b - 1n) / b;
const bpsCeil = (amount: bigint, bps: number) => divCeil(amount * BigInt(bps), 10_000n);

function split(amount: bigint, f: FeeSchedule) {
  const protocol = bpsCeil(amount, f.protocolBps);
  const creator = bpsCeil(amount, f.creatorBps);
  return { protocol, creator, total: protocol + creator };
}

export function quoteBuy(c: CurveState, grossSats: bigint, f: FeeSchedule = DEFAULT_FEES) {
  if (c.graduated) throw new Error("pair graduated");
  if (grossSats < MIN_TRADE_SATS) throw new Error("amount too small");
  const totalBps = BigInt(f.protocolBps + f.creatorBps);
  let net = (grossSats * 10_000n) / (10_000n + totalBps);
  const k = c.virtualSats * c.virtualTokens;
  let newVs = c.virtualSats + net;
  let newVt = divCeil(k, newVs);
  let tokensOut = c.virtualTokens - newVt;
  let graduates = false;
  if (tokensOut >= c.realTokens) {
    tokensOut = c.realTokens;
    newVt = c.virtualTokens - tokensOut;
    newVs = divCeil(k, newVt);
    net = newVs - c.virtualSats;
    graduates = true;
  }
  const fee = split(net, f);
  const refund = grossSats > net + fee.total ? grossSats - net - fee.total : 0n;
  return { tokensOut, satsToCurve: net, fee, refund, graduates };
}

export function quoteSell(c: CurveState, tokensIn: bigint, f: FeeSchedule = DEFAULT_FEES) {
  if (c.graduated) throw new Error("pair graduated");
  if (tokensIn <= 0n) throw new Error("amount too small");
  const newVt = c.virtualTokens + tokensIn;
  const newVs = divCeil(c.virtualSats * c.virtualTokens, newVt);
  const gross = c.virtualSats - newVs;
  if (gross > c.realSats) throw new Error("insufficient liquidity");
  const fee = split(gross, f);
  const satsOut = gross - fee.total;
  if (satsOut < MIN_TRADE_SATS) throw new Error("amount too small");
  return { satsOut, satsFromCurve: gross, fee };
}

export function applyBuy(c: CurveState, q: ReturnType<typeof quoteBuy>): CurveState {
  return {
    virtualSats: c.virtualSats + q.satsToCurve,
    virtualTokens: c.virtualTokens - q.tokensOut,
    realSats: c.realSats + q.satsToCurve,
    realTokens: c.realTokens - q.tokensOut,
    graduated: q.graduates,
  };
}

export const progressBps = (c: CurveState): number =>
  Number(((CURVE_SUPPLY - c.realTokens) * 10_000n) / CURVE_SUPPLY);
