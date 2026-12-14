use anchor_lang::prelude::*;

#[error_code]
pub enum BitcodeError {
    #[msg("Bitcoin signature does not match the manifest and public key")]
    InvalidBitcoinSignature,
    #[msg("Manifest fields are invalid")]
    InvalidManifest,
    #[msg("Fee configuration exceeds the protocol maximum")]
    InvalidFee,
    #[msg("Trade amount is below the minimum")]
    AmountTooSmall,
    #[msg("Not enough liquidity in the BTC pair")]
    InsufficientLiquidity,
    #[msg("Output below slippage limit")]
    SlippageExceeded,
    #[msg("The BTC pair has graduated")]
    PairGraduated,
    #[msg("Ciphertext bytes are not valid secp256k1 points")]
    InvalidCiphertext,
    #[msg("Transfer proof was rejected")]
    InvalidTransferProof,
    #[msg("Anchor epoch must be strictly increasing")]
    EpochOutOfOrder,
    #[msg("Arithmetic overflow")]
    Overflow,
    #[msg("Signer is not authorized for this action")]
    Unauthorized,
}

impl From<bitcode_core::Error> for BitcodeError {
    fn from(e: bitcode_core::Error) -> Self {
        use bitcode_core::Error as E;
        match e {
            E::Overflow => BitcodeError::Overflow,
            E::AmountTooSmall => BitcodeError::AmountTooSmall,
            E::InsufficientLiquidity => BitcodeError::InsufficientLiquidity,
            E::SlippageExceeded => BitcodeError::SlippageExceeded,
            E::CurveGraduated => BitcodeError::PairGraduated,
            E::InvalidFee => BitcodeError::InvalidFee,
            E::InvalidSignature => BitcodeError::InvalidBitcoinSignature,
            E::InvalidPayload | E::InvalidProof => BitcodeError::InvalidManifest,
        }
    }
}
