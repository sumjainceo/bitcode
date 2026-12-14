//! Basis-point fee schedule.
//!
//! Every trade on a Bitcode curve pays a fee in satoshis. The fee is split
//! between the protocol treasury and the token creator. Rounding always
//! favours the curve (fees round **up**), so a sequence of trades can never
//! extract more value than a single trade of the same total size.

use crate::{Error, Result};

/// Denominator for basis points.
pub const BPS_DENOMINATOR: u64 = 10_000;

/// Fee schedule applied to every trade.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeeSchedule {
    /// Fee charged to the protocol treasury, in basis points.
    pub protocol_bps: u16,
    /// Fee paid to the token creator, in basis points.
    pub creator_bps: u16,
}

/// A fee broken down into its recipients.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FeeSplit {
    /// Satoshis paid to the protocol treasury.
    pub protocol: u64,
    /// Satoshis paid to the creator.
    pub creator: u64,
}

impl FeeSplit {
    /// Total fee in satoshis.
    pub fn total(&self) -> u64 {
        self.protocol + self.creator
    }
}

impl FeeSchedule {
    /// Default Bitcode schedule: 0.50% protocol + 0.50% creator.
    pub const DEFAULT: FeeSchedule = FeeSchedule { protocol_bps: 50, creator_bps: 50 };

    /// Maximum combined fee accepted by the program (5%).
    pub const MAX_TOTAL_BPS: u16 = 500;

    /// Validates the schedule.
    pub fn validate(&self) -> Result<()> {
        let total = self.protocol_bps as u32 + self.creator_bps as u32;
        if total > Self::MAX_TOTAL_BPS as u32 {
            return Err(Error::InvalidFee);
        }
        Ok(())
    }

    /// Total fee rate in basis points.
    pub fn total_bps(&self) -> u16 {
        self.protocol_bps + self.creator_bps
    }

    /// Computes the fee for `amount` satoshis, rounding each component up.
    pub fn split(&self, amount: u64) -> Result<FeeSplit> {
        self.validate()?;
        Ok(FeeSplit {
            protocol: mul_bps_ceil(amount, self.protocol_bps)?,
            creator: mul_bps_ceil(amount, self.creator_bps)?,
        })
    }
}

/// `ceil(amount * bps / 10_000)` without overflow.
pub fn mul_bps_ceil(amount: u64, bps: u16) -> Result<u64> {
    let num = (amount as u128).checked_mul(bps as u128).ok_or(Error::Overflow)?;
    let q = num.div_ceil(BPS_DENOMINATOR as u128);
    u64::try_from(q).map_err(|_| Error::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_schedule_is_one_percent() {
        let s = FeeSchedule::DEFAULT.split(1_000_000).unwrap();
        assert_eq!(s.protocol, 5_000);
        assert_eq!(s.creator, 5_000);
        assert_eq!(s.total(), 10_000);
    }

    #[test]
    fn fees_round_up() {
        let s = FeeSchedule::DEFAULT.split(1).unwrap();
        assert_eq!(s, FeeSplit { protocol: 1, creator: 1 });
        assert_eq!(FeeSchedule::DEFAULT.split(0).unwrap().total(), 0);
    }

    #[test]
    fn rejects_excessive_fee() {
        let s = FeeSchedule { protocol_bps: 300, creator_bps: 201 };
        assert_eq!(s.validate(), Err(Error::InvalidFee));
    }

    #[test]
    fn no_overflow_at_u64_max() {
        assert!(mul_bps_ceil(u64::MAX, 500).is_ok());
    }
}
