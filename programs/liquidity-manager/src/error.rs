use anchor_lang::prelude::*;

/// Custom errors for the liquidity manager program
#[error_code]
pub enum LiquidityError {
    #[msg("Insufficient LP tokens")]
    InsufficientLPTokens,

    #[msg("Insufficient token A")]
    InsufficientTokenA,

    #[msg("Insufficient token B")]
    InsufficientTokenB,

    #[msg("Pool not found")]
    PoolNotFound,

    #[msg("Position not found")]
    PositionNotFound,

    #[msg("Unauthorized user")]
    UnauthorizedUser,

    #[msg("Pool is inactive")]
    PoolInactive,

    #[msg("Invalid fee rate")]
    InvalidFeeRate,

    #[msg("Invalid token mint")]
    InvalidTokenMint,

    #[msg("Arithmetic overflow")]
    ArithmeticOverflow,

    #[msg("Invalid liquidity amount")]
    InvalidLiquidityAmount,

    #[msg("Liquidity addition failed")]
    LiquidityAdditionFailed,

    #[msg("Liquidity removal failed")]
    LiquidityRemovalFailed,

    #[msg("Pool already exists")]
    PoolAlreadyExists,
}
