use anchor_lang::prelude::*;

/// Custom errors for the flash loan vault program
#[error_code]
pub enum FlashLoanError {
    #[msg("Unauthorized user")]
    UnauthorizedUser,

    #[msg("Vault is inactive")]
    VaultInactive,

    #[msg("Loan amount too large")]
    LoanAmountTooLarge,

    #[msg("Cooldown period active")]
    CooldownActive,

    #[msg("Flash loan execution failed")]
    FlashLoanFailed,

    #[msg("Invalid vault configuration")]
    InvalidVaultConfig,

    #[msg("Insufficient vault balance")]
    InsufficientVaultBalance,

    #[msg("Strategy execution failed")]
    StrategyExecutionFailed,

    #[msg("Invalid strategy data")]
    InvalidStrategyData,

    #[msg("Loan repayment failed")]
    LoanRepaymentFailed,

    #[msg("Emergency mode active")]
    EmergencyModeActive,

    #[msg("Invalid fee calculation")]
    InvalidFeeCalculation,

    #[msg("Vault already initialized")]
    VaultAlreadyInitialized,

    #[msg("Invalid authority")]
    InvalidAuthority,

    #[msg("Arithmetic overflow")]
    ArithmeticOverflow,

    #[msg("Invalid loan parameters")]
    InvalidLoanParameters,

    #[msg("External protocol error")]
    ExternalProtocolError,

    #[msg("Insufficient collateral")]
    InsufficientCollateral,

    #[msg("Liquidation threshold reached")]
    LiquidationThresholdReached,

    #[msg("Invalid token mint")]
    InvalidTokenMint,

    #[msg("Account frozen")]
    AccountFrozen,
}
