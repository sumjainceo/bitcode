//! # bitcode-core
//!
//! Reference implementation of the **Bitcode encryption scheme**: SPL tokens on
//! Solana whose balances are encrypted to Bitcoin keys, whose issuance is
//! signed by a Bitcoin wallet, and whose launch records are anchored to the
//! Bitcoin blockchain. Every token is paired with BTC liquidity.
//!
//! | Module        | Purpose                                                       |
//! |---------------|---------------------------------------------------------------|
//! | [`elgamal`]   | **BCE**: exponential ElGamal on secp256k1 (Bitcoin's curve)    |
//! | [`curve`]     | BTC-pair pricing: virtual-reserve curve quoted in satoshis     |
//! | [`fees`]      | Basis-point fee schedule and split between protocol / creator  |
//! | [`merkle`]    | Domain-separated SHA-256 Merkle tree over launch manifests     |
//! | [`anchor`]    | 41-byte `OP_RETURN` payload that commits a Merkle root to BTC  |
//! | [`btcsig`]    | BIP-137 "Bitcoin Signed Message" digests for launch approval   |
//! | [`manifest`]  | Canonical byte encoding of a Bitcode token issuance            |
//!
//! Everything in this crate is `no_std` friendly when the `std` feature is
//! disabled, so the same code can be compiled into the Solana program.

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

extern crate alloc;

pub mod anchor;
pub mod btcsig;
pub mod curve;
pub mod elgamal;
pub mod fees;
pub mod manifest;
pub mod merkle;

/// One bitcoin expressed in satoshis.
pub const SATS_PER_BTC: u64 = 100_000_000;

/// Errors returned by Bitcode primitives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// An arithmetic operation overflowed `u128`/`u64`.
    Overflow,
    /// The input amount is zero or below the minimum trade size.
    AmountTooSmall,
    /// The curve does not hold enough real reserves to fill the order.
    InsufficientLiquidity,
    /// The output is below the caller's slippage limit.
    SlippageExceeded,
    /// The curve has graduated and no longer accepts trades.
    CurveGraduated,
    /// A byte payload has the wrong length, magic or version.
    InvalidPayload,
    /// A fee configuration exceeds 100%.
    InvalidFee,
    /// A Merkle proof does not reproduce the expected root.
    InvalidProof,
    /// A signature header byte is outside the BIP-137 range.
    InvalidSignature,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let msg = match self {
            Error::Overflow => "arithmetic overflow",
            Error::AmountTooSmall => "amount below minimum trade size",
            Error::InsufficientLiquidity => "insufficient curve liquidity",
            Error::SlippageExceeded => "output below slippage limit",
            Error::CurveGraduated => "curve has graduated",
            Error::InvalidPayload => "invalid payload",
            Error::InvalidFee => "invalid fee configuration",
            Error::InvalidProof => "invalid merkle proof",
            Error::InvalidSignature => "invalid signature encoding",
        };
        f.write_str(msg)
    }
}

#[cfg(feature = "std")]
impl std::error::Error for Error {}

/// Convenience result alias.
pub type Result<T> = core::result::Result<T, Error>;
