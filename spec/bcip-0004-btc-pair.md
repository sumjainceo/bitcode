# BCIP-4 — BTC-quoted virtual-reserve pair

<pre>
  BCIP:      4
  Title:     BTC-quoted virtual-reserve pair
  Layer:     Application
  Status:    Draft
  Type:      Standards Track
  Created:   2026-12-14
  License:   Apache-2.0
  Requires:  BCIP-2
</pre>


Every Bitcode token trades against **wrapped BTC** from the moment it is
issued. Prices, fees and reserves are all denominated in satoshis.

## Curve

A constant-product curve over virtual reserves:

```text
k = virtual_sats × virtual_tokens
```

| Parameter | Value |
| --- | --- |
| Total supply | 1 000 000 000 tokens (6 decimals) |
| Sold on the curve | 800 000 000 |
| Liquidity reserve | 200 000 000 |
| Initial virtual BTC | 0.30 BTC |
| Initial virtual tokens | 1 073 000 000 |
| Graduation reserve | ≈ 0.879 BTC of real sats |
| Minimum trade | 546 sats (dust limit) |

## Fees

| Recipient | Default |
| --- | --- |
| Protocol treasury | 0.50 % |
| Creator | 0.50 % |
| Maximum total | 5.00 % |

Fees round **up** and outputs round **down**, so splitting an order never
beats a single order (`split_buys_never_beat_single_buy` test).

## Example

```text
$ bitcode quote --buy 2500000
tokens out         81,783,520.569
sats to pair       2475247
fee (sats)         24754
graduates          false
```

When the last curve token is sold, the pair **graduates**: trading on the
curve stops and the real BTC reserve plus the 200 M liquidity reserve are
intended to seed an AMM pool (see [roadmap](../docs/roadmap.md)).
