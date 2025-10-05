use anchor_lang::prelude::*;
use crate::error::FlashLoanError;

/// Flash loan vault account structure
#[account]
pub struct FlashLoanVault {
    pub authority: Pubkey,
    pub fee_percentage: u64, // Fee in basis points (e.g., 50 = 0.5%)
    pub max_loan_amount: u64,
    pub cooldown_period: i64, // Seconds between loans
    pub total_loans_executed: u64,
    pub total_fees_collected: u64,
    pub total_volume: u64,
    pub is_active: bool,
    pub emergency_mode: bool,
    pub supported_tokens: Vec<Pubkey>, // List of supported token mints
    pub created_at: i64,
    pub last_updated: i64,
    pub version: u8,
}

/// User statistics for flash loan usage
#[account]
pub struct UserStats {
    pub owner: Pubkey,
    pub total_loans_taken: u64,
    pub total_fees_paid: u64,
    pub total_volume_borrowed: u64,
    pub successful_loans: u64,
    pub failed_loans: u64,
    pub last_loan_time: Option<i64>,
    pub reputation_score: u64, // Based on successful repayments
    pub is_blacklisted: bool,
    pub created_at: i64,
    pub last_updated: i64,
}

/// Vault configuration for different loan types
#[account]
pub struct VaultConfig {
    pub vault: Pubkey,
    pub loan_type: LoanType,
    pub min_loan_amount: u64,
    pub max_loan_duration: i64, // Maximum time for loan repayment
    pub liquidation_threshold: u64, // Percentage threshold for liquidation
    pub interest_rate: u64, // Additional interest rate
    pub is_enabled: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Loan request structure
#[account]
pub struct LoanRequest {
    pub borrower: Pubkey,
    pub vault: Pubkey,
    pub token_mint: Pubkey,
    pub amount_requested: u64,
    pub amount_borrowed: u64,
    pub fee_amount: u64,
    pub strategy_hash: [u8; 32],
    pub status: LoanStatus,
    pub created_at: i64,
    pub executed_at: Option<i64>,
    pub repaid_at: Option<i64>,
    pub liquidated_at: Option<i64>,
}

/// Vault treasury for fee collection
#[account]
pub struct VaultTreasury {
    pub vault: Pubkey,
    pub total_fees: u64,
    pub pending_withdrawals: u64,
    pub last_distribution: i64,
    pub distribution_schedule: DistributionSchedule,
}

/// Emergency fund for vault protection
#[account]
pub struct EmergencyFund {
    pub vault: Pubkey,
    pub balance: u64,
    pub threshold: u64, // Minimum balance to maintain
    pub last_rescue: Option<i64>,
    pub is_active: bool,
}

/// Loan types supported by the vault
#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum LoanType {
    Standard,
    Arbitrage,
    Liquidation,
    YieldFarming,
    Custom,
}

/// Status of a loan request
#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum LoanStatus {
    Pending,
    Executed,
    Repaid,
    Failed,
    Liquidated,
    Expired,
}

/// Distribution schedule for treasury fees
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct DistributionSchedule {
    pub interval_seconds: i64,
    pub next_distribution: i64,
    pub distribution_amount: u64,
    pub recipients: Vec<Pubkey>,
    pub percentages: Vec<u8>, // Percentage for each recipient
}

impl FlashLoanVault {
    pub const LEN: usize = 8 + // discriminator
        32 + // authority
        8 + // fee_percentage
        8 + // max_loan_amount
        8 + // cooldown_period
        8 + // total_loans_executed
        8 + // total_fees_collected
        8 + // total_volume
        1 + // is_active
        1 + // emergency_mode
        4 + (32 * 10) + // supported_tokens (max 10 tokens)
        8 + // created_at
        8 + // last_updated
        1; // version

    pub fn is_supported_token(&self, token_mint: &Pubkey) -> bool {
        self.supported_tokens.contains(token_mint)
    }

    pub fn calculate_fee(&self, amount: u64) -> Result<u64> {
        if self.fee_percentage == 0 {
            return Ok(0);
        }

        let fee = amount
            .checked_mul(self.fee_percentage)
            .ok_or(FlashLoanError::ArithmeticOverflow)?
            .checked_div(10000)
            .ok_or(FlashLoanError::InvalidFeeCalculation)?;

        Ok(fee)
    }

    pub fn can_execute_loan(&self, amount: u64, token_mint: &Pubkey) -> Result<()> {
        require!(self.is_active, FlashLoanError::VaultInactive);
        require!(!self.emergency_mode, FlashLoanError::EmergencyModeActive);
        require!(amount <= self.max_loan_amount, FlashLoanError::LoanAmountTooLarge);
        require!(self.is_supported_token(token_mint), FlashLoanError::InvalidTokenMint);

        Ok(())
    }
}

impl UserStats {
    pub const LEN: usize = 8 + // discriminator
        32 + // owner
        8 + // total_loans_taken
        8 + // total_fees_paid
        8 + // total_volume_borrowed
        8 + // successful_loans
        8 + // failed_loans
        9 + // last_loan_time (Option<i64>)
        8 + // reputation_score
        1 + // is_blacklisted
        8 + // created_at
        8; // last_updated

    pub fn update_reputation(&mut self) {
        if self.total_loans_taken > 0 {
            let success_rate = (self.successful_loans as u128 * 100) / self.total_loans_taken as u128;
            self.reputation_score = success_rate as u64;
        }
    }

    pub fn can_take_loan(&self, cooldown_period: i64) -> Result<()> {
        require!(!self.is_blacklisted, FlashLoanError::AccountFrozen);

        if let Some(last_loan) = self.last_loan_time {
            let current_time = Clock::get()?.unix_timestamp;
            require!(
                current_time - last_loan >= cooldown_period,
                FlashLoanError::CooldownActive
            );
        }

        Ok(())
    }
}

impl LoanRequest {
    pub const LEN: usize = 8 + // discriminator
        32 + // borrower
        32 + // vault
        32 + // token_mint
        8 + // amount_requested
        8 + // amount_borrowed
        8 + // fee_amount
        32 + // strategy_hash
        1 + // status
        8 + // created_at
        9 + // executed_at (Option<i64>)
        9 + // repaid_at (Option<i64>)
        9; // liquidated_at (Option<i64>)

    pub fn is_expired(&self, max_duration: i64) -> bool {
        if let Some(executed_at) = self.executed_at {
            let current_time = Clock::get().unwrap().unix_timestamp;
            current_time - executed_at > max_duration
        } else {
            false
        }
    }

    pub fn mark_executed(&mut self, amount: u64, fee: u64) {
        self.amount_borrowed = amount;
        self.fee_amount = fee;
        self.status = LoanStatus::Executed;
        self.executed_at = Some(Clock::get().unwrap().unix_timestamp);
    }

    pub fn mark_repaid(&mut self) {
        self.status = LoanStatus::Repaid;
        self.repaid_at = Some(Clock::get().unwrap().unix_timestamp);
    }
}
