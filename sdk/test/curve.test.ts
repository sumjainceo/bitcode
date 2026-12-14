import { describe, expect, it } from "vitest";
import { curve } from "../src/index.js";

describe("BTC pair", () => {
  it("graduates and refunds when the order exceeds supply", () => {
    const q = curve.quoteBuy(curve.newCurve(), 1_000_000_000n);
    expect(q.graduates).toBe(true);
    expect(q.tokensOut).toBe(curve.CURVE_SUPPLY);
    expect(q.refund > 0n).toBe(true);
  });

  it("progress rises with buys", () => {
    const c = curve.applyBuy(curve.newCurve(), curve.quoteBuy(curve.newCurve(), 10_000_000n));
    expect(curve.progressBps(c)).toBeGreaterThan(0);
  });
});
