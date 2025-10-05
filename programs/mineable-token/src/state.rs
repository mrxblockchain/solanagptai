use anchor_lang::prelude::*;

#[account]
pub struct MinerStats {
    pub last_mined_timestamp: i64,
    pub total_mined: u64,
    pub mining_count: u64,
    pub bump: u8,
}

impl MinerStats {
    pub const LEN: usize = 8 + 8 + 8 + 1;
}

#[account]
pub struct StakePool {
    pub authority: Pubkey,
    pub reward_rate: u64,
    pub min_stake_duration: i64,
    pub max_stake_duration: i64,
    pub total_staked: u64,
    pub total_rewards_paid: u64,
    pub created_at: i64,
    pub bump: u8,
}

impl StakePool {
    pub const LEN: usize = 32 + 8 + 8 + 8 + 8 + 8 + 8 + 1;
}

#[account]
pub struct StakePosition {
    pub owner: Pubkey,
    pub amount: u64,
    pub staked_at: i64,
    pub unlock_at: i64,
    pub reward_debt: u64,
    pub claimed_rewards: u64,
    pub bump: u8,
}

impl StakePosition {
    pub const LEN: usize = 32 + 8 + 8 + 8 + 8 + 8 + 1;
}

#[account]
pub struct GlobalConfig {
    pub mining_difficulty: u64,
    pub last_updated: i64,
    pub bump: u8,
}

impl GlobalConfig {
    pub const LEN: usize = 8 + 8 + 1;
}