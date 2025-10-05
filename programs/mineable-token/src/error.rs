use anchor_lang::error_code;

#[error_code]
pub enum MiningError {
    #[msg("Mining cooldown period has not elapsed")]
    MiningCooldownNotElapsed,
    #[msg("Stake duration is too short")]
    StakeDurationTooShort,
    #[msg("Stake duration is too long")]
    StakeDurationTooLong,
    #[msg("Stake is still locked")]
    StakeStillLocked,
    #[msg("No rewards to claim")]
    NoRewardsToClaim,
    #[msg("Unauthorized access")]
    Unauthorized,
    #[msg("Insufficient funds")]
    InsufficientFunds,
    #[msg("Invalid token amount")]
    InvalidTokenAmount,
    #[msg("Pool not found")]
    PoolNotFound,
    #[msg("Position not found")]
    PositionNotFound,
    #[msg("Math overflow")]
    MathOverflow,
}