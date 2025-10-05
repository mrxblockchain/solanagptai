use anchor_lang::prelude::*;

/// Custom errors for the private token program
#[error_code]
pub enum PrivateTokenError {
    #[msg("Unauthorized mint attempt")]
    UnauthorizedMint,

    #[msg("Invalid vesting schedule parameters")]
    InvalidVestingSchedule,

    #[msg("Vesting is not active")]
    VestingInactive,

    #[msg("Cliff period not reached")]
    CliffNotReached,

    #[msg("Vesting period has expired")]
    VestingExpired,

    #[msg("No tokens to claim")]
    NothingToClaim,

    #[msg("Unauthorized emergency action")]
    UnauthorizedAction,

    #[msg("Maximum supply exceeded")]
    MaxSupplyExceeded,

    #[msg("Invalid mint amount")]
    InvalidMintAmount,

    #[msg("Transfer restriction active")]
    TransferRestricted,

    #[msg("Account frozen")]
    AccountFrozen,

    #[msg("Invalid authority")]
    InvalidAuthority,

    #[msg("Emergency mode active")]
    EmergencyModeActive,

    #[msg("Insufficient balance")]
    InsufficientBalance,

    #[msg("Invalid recipient")]
    InvalidRecipient,

    #[msg("Vesting schedule already exists")]
    VestingScheduleExists,

    #[msg("Maximum vesting schedules reached")]
    MaxVestingSchedulesReached,

    #[msg("Invalid time parameters")]
    InvalidTimeParameters,

    #[msg("Arithmetic overflow")]
    ArithmeticOverflow,

    #[msg("Invalid distribution type")]
    InvalidDistributionType,

    #[msg("Unauthorized distribution")]
    UnauthorizedDistribution,
}
