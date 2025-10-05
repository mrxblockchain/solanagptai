use anchor_lang::prelude::*;

/// Vesting schedule account for token vesting functionality
#[account]
pub struct VestingSchedule {
    pub beneficiary: Pubkey,
    pub authority: Pubkey,
    pub total_amount: u64,
    pub claimed_amount: u64,
    pub start_time: i64,
    pub end_time: i64,
    pub cliff_time: i64,
    pub created_at: i64,
    pub is_active: bool,
}

/// Global configuration for private token program
#[account]
pub struct PrivateTokenConfig {
    pub authority: Pubkey,
    pub mint: Pubkey,
    pub total_supply: u64,
    pub max_vesting_schedules: u64,
    pub emergency_mode: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Minting authority record for tracking authorized minters
#[account]
pub struct MintingAuthority {
    pub authority: Pubkey,
    pub is_active: bool,
    pub max_mint_amount: u64,
    pub total_minted: u64,
    pub created_at: i64,
    pub last_mint_time: Option<i64>,
}

/// Transfer restriction record for compliance
#[account]
pub struct TransferRestriction {
    pub from_account: Pubkey,
    pub to_account: Pubkey,
    pub restriction_type: RestrictionType,
    pub expires_at: Option<i64>,
    pub created_at: i64,
}

/// Types of transfer restrictions
#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum RestrictionType {
    /// Complete transfer block
    Blocked,
    /// Limited transfer amount
    Limited { max_amount: u64 },
    /// Time-locked transfer
    TimeLocked { unlock_time: i64 },
}

/// Token distribution record for tracking allocations
#[account]
pub struct TokenDistribution {
    pub recipient: Pubkey,
    pub amount: u64,
    pub distribution_type: DistributionType,
    pub distributed_at: i64,
    pub transaction_hash: [u8; 32],
}

/// Types of token distributions
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub enum DistributionType {
    PrivateMint,
    VestingClaim,
    Airdrop,
    Reward,
    Staking,
}
