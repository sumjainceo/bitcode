//! BTC-quoted virtual-reserve bonding curve.
//!
//! A Bitcode curve prices a freshly minted SPL token against wrapped bitcoin
//! (denominated in satoshis). It follows the constant-product invariant over
//! **virtual** reserves:
//!
//! ```text
//!     k = virtual_sats * virtual_tokens
//! ```
//!
//! Virtual reserves let the curve start with a non-zero price without anyone
//! seeding real BTC. Real reserves track what the curve actually holds:
//!
//! * `real_sats`   – wrapped BTC paid in by buyers (net of fees)
//! * `real_tokens` – tokens still available for sale on the curve
//!
//! When `real_tokens` reaches zero the curve **graduates**: trading halts and
//! the accumulated sats plus the liquidity reserve migrate to an AMM pool.
//!
//! All rounding favours the curve, which makes the invariant
//! `virtual_sats * virtual_tokens >= k` hold after every trade.

use crate::fees::{FeeSchedule, FeeSplit};
use crate::{Error, Result};

/// Number of decimals of every token launched through Bitcode.
pub const TOKEN_DECIMALS: u8 = 6;
/// Base units per whole token.
pub const TOKEN_UNIT: u64 = 10u64.pow(TOKEN_DECIMALS as u32);
/// Total supply minted at launch: 1,000,000,000 tokens.
pub const TOTAL_SUPPLY: u64 = 1_000_000_000 * TOKEN_UNIT;
/// Tokens sold through the curve: 800,000,000.
pub const CURVE_SUPPLY: u64 = 800_000_000 * TOKEN_UNIT;
/// Tokens reserved for the AMM pool at graduation: 200,000,000.
pub const LIQUIDITY_RESERVE: u64 = TOTAL_SUPPLY - CURVE_SUPPLY;
/// Initial virtual BTC reserve: 0.30 BTC.
pub const INITIAL_VIRTUAL_SATS: u64 = 30_000_000;
/// Initial virtual token reserve: 1,073,000,000 tokens.
pub const INITIAL_VIRTUAL_TOKENS: u64 = 1_073_000_000 * TOKEN_UNIT;
/// Smallest trade accepted, in satoshis (dust limit).
pub const MIN_TRADE_SATS: u64 = 546;

/// State of a single bonding curve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Curve {
    /// Virtual satoshi reserve used for pricing.
    pub virtual_sats: u64,
    /// Virtual token reserve used for pricing.
    pub virtual_tokens: u64,
    /// Satoshis actually held by the curve vault.
    pub real_sats: u64,
    /// Tokens still available for sale.
    pub real_tokens: u64,
    /// `true` once every curve token has been sold.
    pub graduated: bool,
}

/// Result of a buy quote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuyQuote {
    /// Tokens delivered to the buyer.
    pub tokens_out: u64,
    /// Satoshis that enter the curve reserve.
    pub sats_to_curve: u64,
    /// Fee charged on top of `sats_to_curve`.
    pub fee: FeeSplit,
    /// Satoshis returned to the buyer when the order fills the curve.
    pub refund: u64,
    /// Whether this trade graduates the curve.
    pub graduates: bool,
}

/// Result of a sell quote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SellQuote {
    /// Satoshis delivered to the seller after fees.
    pub sats_out: u64,
    /// Satoshis leaving the curve reserve (before fees).
    pub sats_from_curve: u64,
    /// Fee withheld from the gross proceeds.
    pub fee: FeeSplit,
}

impl Default for Curve {
    fn default() -> Self {
        Self::new()
    }
}

impl Curve {
    /// Creates a curve with the canonical launch parameters.
    pub const fn new() -> Self {
        Curve {
            virtual_sats: INITIAL_VIRTUAL_SATS,
            virtual_tokens: INITIAL_VIRTUAL_TOKENS,
            real_sats: 0,
            real_tokens: CURVE_SUPPLY,
            graduated: false,
        }
    }

    /// The constant-product invariant `k`.
    pub fn k(&self) -> u128 {
        self.virtual_sats as u128 * self.virtual_tokens as u128
    }

    /// Spot price in satoshis per whole token, scaled by `1e9` for precision.
    pub fn spot_price_nanosats(&self) -> u128 {
        (self.virtual_sats as u128 * TOKEN_UNIT as u128 * 1_000_000_000) / self.virtual_tokens as u128
    }

    /// Fully diluted market cap in satoshis at the current spot price.
    pub fn market_cap_sats(&self) -> u128 {
        self.virtual_sats as u128 * TOTAL_SUPPLY as u128 / self.virtual_tokens as u128
    }

    /// Progress towards graduation in basis points (0..=10_000).
    pub fn progress_bps(&self) -> u16 {
        let sold = CURVE_SUPPLY - self.real_tokens;
        ((sold as u128 * 10_000) / CURVE_SUPPLY as u128) as u16
    }

    /// Quotes a buy of `gross_sats` (fee inclusive).
    pub fn quote_buy(&self, gross_sats: u64, fees: &FeeSchedule) -> Result<BuyQuote> {
        if self.graduated {
            return Err(Error::CurveGraduated);
        }
        if gross_sats < MIN_TRADE_SATS {
            return Err(Error::AmountTooSmall);
        }
        // Fee is carved out of the gross input: net = gross * 10_000 / (10_000 + bps).
        let total_bps = fees.total_bps() as u128;
        let mut net = ((gross_sats as u128 * 10_000) / (10_000 + total_bps)) as u64;

        let k = self.k();
        let mut new_vs = self.virtual_sats.checked_add(net).ok_or(Error::Overflow)?;
        let mut new_vt = div_ceil(k, new_vs as u128)?;
        let mut tokens_out = self.virtual_tokens - new_vt;
        let mut graduates = false;

        if tokens_out >= self.real_tokens {
            // Clamp to the remaining supply and recompute the exact sats needed.
            tokens_out = self.real_tokens;
            new_vt = self.virtual_tokens - tokens_out;
            new_vs = div_ceil(k, new_vt as u128)?;
            net = new_vs - self.virtual_sats;
            graduates = true;
        }
        if tokens_out == 0 {
            return Err(Error::AmountTooSmall);
        }
        let fee = fees.split(net)?;
        let spent = net.checked_add(fee.total()).ok_or(Error::Overflow)?;
        let refund = gross_sats.saturating_sub(spent);
        Ok(BuyQuote { tokens_out, sats_to_curve: net, fee, refund, graduates })
    }

    /// Quotes a sell of `tokens_in` base units.
    pub fn quote_sell(&self, tokens_in: u64, fees: &FeeSchedule) -> Result<SellQuote> {
        if self.graduated {
            return Err(Error::CurveGraduated);
        }
        if tokens_in == 0 {
            return Err(Error::AmountTooSmall);
        }
        let new_vt = self.virtual_tokens.checked_add(tokens_in).ok_or(Error::Overflow)?;
        let new_vs = div_ceil(self.k(), new_vt as u128)?;
        let gross = self.virtual_sats - new_vs;
        if gross > self.real_sats {
            return Err(Error::InsufficientLiquidity);
        }
        let fee = fees.split(gross)?;
        let sats_out = gross.checked_sub(fee.total()).ok_or(Error::AmountTooSmall)?;
        if sats_out < MIN_TRADE_SATS {
            return Err(Error::AmountTooSmall);
        }
        Ok(SellQuote { sats_out, sats_from_curve: gross, fee })
    }

    /// Applies a buy, enforcing `min_tokens_out` slippage protection.
    pub fn buy(&mut self, gross_sats: u64, min_tokens_out: u64, fees: &FeeSchedule) -> Result<BuyQuote> {
        let q = self.quote_buy(gross_sats, fees)?;
        if q.tokens_out < min_tokens_out {
            return Err(Error::SlippageExceeded);
        }
        self.virtual_sats += q.sats_to_curve;
        self.virtual_tokens -= q.tokens_out;
        self.real_sats += q.sats_to_curve;
        self.real_tokens -= q.tokens_out;
        self.graduated = q.graduates;
        Ok(q)
    }

    /// Applies a sell, enforcing `min_sats_out` slippage protection.
    pub fn sell(&mut self, tokens_in: u64, min_sats_out: u64, fees: &FeeSchedule) -> Result<SellQuote> {
        let q = self.quote_sell(tokens_in, fees)?;
        if q.sats_out < min_sats_out {
            return Err(Error::SlippageExceeded);
        }
        self.virtual_sats -= q.sats_from_curve;
        self.virtual_tokens += tokens_in;
        self.real_sats -= q.sats_from_curve;
        self.real_tokens += tokens_in;
        Ok(q)
    }
}

fn div_ceil(num: u128, den: u128) -> Result<u64> {
    if den == 0 {
        return Err(Error::Overflow);
    }
    u64::try_from(num.div_ceil(den)).map_err(|_| Error::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    const F: FeeSchedule = FeeSchedule::DEFAULT;

    #[test]
    fn launch_price_is_positive() {
        let c = Curve::new();
        // 0.3 BTC / 1.073B tokens ≈ 0.02796 sats per token.
        assert_eq!(c.spot_price_nanosats(), 27_958_993);
        assert_eq!(c.progress_bps(), 0);
    }

    #[test]
    fn buy_moves_price_up_and_preserves_k() {
        let mut c = Curve::new();
        let k0 = c.k();
        let p0 = c.spot_price_nanosats();
        let q = c.buy(1_000_000, 0, &F).unwrap(); // 0.01 BTC
        assert!(q.tokens_out > 0);
        assert!(c.spot_price_nanosats() > p0);
        assert!(c.k() >= k0, "rounding must favour the curve");
        assert_eq!(c.real_sats, q.sats_to_curve);
    }

    #[test]
    fn round_trip_never_profits() {
        let mut c = Curve::new();
        let gross = 5_000_000;
        let b = c.buy(gross, 0, &F).unwrap();
        let s = c.sell(b.tokens_out, 0, &F).unwrap();
        assert!(s.sats_out < gross);
        assert!(c.k() >= Curve::new().k());
    }

    #[test]
    fn split_buys_never_beat_single_buy() {
        let mut a = Curve::new();
        let mut b = Curve::new();
        let single = a.buy(10_000_000, 0, &F).unwrap().tokens_out;
        let mut split = 0;
        for _ in 0..10 {
            split += b.buy(1_000_000, 0, &F).unwrap().tokens_out;
        }
        assert!(split <= single);
    }

    #[test]
    fn graduation_clamps_and_refunds() {
        let mut c = Curve::new();
        let q = c.buy(10 * crate::SATS_PER_BTC, 0, &F).unwrap();
        assert!(q.graduates);
        assert_eq!(q.tokens_out, CURVE_SUPPLY);
        assert!(q.refund > 0);
        assert!(c.graduated);
        assert_eq!(c.real_tokens, 0);
        // ~0.879 BTC of real reserves at graduation.
        assert!((87_000_000..89_000_000).contains(&c.real_sats), "{}", c.real_sats);
        assert_eq!(c.buy(1_000_000, 0, &F), Err(Error::CurveGraduated));
    }

    #[test]
    fn slippage_is_enforced() {
        let mut c = Curve::new();
        let q = c.quote_buy(1_000_000, &F).unwrap();
        assert_eq!(c.buy(1_000_000, q.tokens_out + 1, &F), Err(Error::SlippageExceeded));
        assert_eq!(c, Curve::new(), "failed trade must not mutate state");
    }

    #[test]
    fn dust_is_rejected() {
        assert_eq!(Curve::new().quote_buy(545, &F), Err(Error::AmountTooSmall));
    }

    #[test]
    fn cannot_sell_more_than_reserves() {
        let mut c = Curve::new();
        c.buy(1_000_000, 0, &F).unwrap();
        assert_eq!(c.quote_sell(CURVE_SUPPLY, &F), Err(Error::InsufficientLiquidity));
    }
}
