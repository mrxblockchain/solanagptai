use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, TokenAccount, Token};
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_2022::spl_token_2022::extension::transfer_fee::TransferFeeConfig;
use anchor_spl::token_2022::spl_token_2022::extension::metadata_pointer::MetadataPointer;
use anchor_spl::token_2022::Token2022;
use std::mem::size_of;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod mineable_token {
    use super::*;

    pub fn initialize_mint(
        ctx: Context<InitializeMint>,
        decimals: u8,
        transfer_fee_basis_points: u16,
        maximum_fee: u64,
    ) -> Result<()> {
        let mint = &mut ctx.accounts.mint;
        let transfer_fee_config = &mut ctx.accounts.transfer_fee_config;
        let metadata_pointer = &mut ctx.accounts.metadata_pointer;

        // Initialize transfer fee extension
        transfer_fee_config.transfer_fee_basis_points = transfer_fee_basis_points;
        transfer_fee_config.maximum_fee = maximum_fee;

        // Initialize metadata pointer extension
        metadata_pointer.metadata_address = ctx.accounts.metadata_account.key();
        metadata_pointer.authority = Some(*ctx.accounts.authority.key);

        // Set mint authority
        mint.mint_authority = COption::Some(*ctx.accounts.authority.key);
        mint.freeze_authority = COption::None;

        msg!("Mint initialized with transfer fee and metadata extensions");
        Ok(())
    }

    pub fn mine_tokens(ctx: Context<MineTokens>, amount: u64) -> Result<()> {
        let clock = Clock::get()?;
        let current_time = clock.unix_timestamp;

        // Check mining cooldown (24 hours)
        require!(
            current_time - ctx.accounts.miner_stats.last_mined_timestamp > 86400,
            MiningError::MiningCooldownNotElapsed
        );

        // Calculate mining difficulty and rewards
        let difficulty = calculate_mining_difficulty(ctx.accounts.miner_stats.total_mined);
        let actual_reward = calculate_mining_reward(amount, difficulty);

        // Mint tokens to miner
        let cpi_accounts = token::MintTo {
            mint: ctx.accounts.mint.to_account_info(),
            to: ctx.accounts.miner_token_account.to_account_info(),
            authority: ctx.accounts.mint_authority.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        token::mint_to(cpi_ctx, actual_reward)?;

        // Update miner statistics
        let miner_stats = &mut ctx.accounts.miner_stats;
        miner_stats.last_mined_timestamp = current_time;
        miner_stats.total_mined = miner_stats.total_mined.checked_add(actual_reward).unwrap();
        miner_stats.mining_count = miner_stats.mining_count.checked_add(1).unwrap();

        emit!(MinedEvent {
            miner: *ctx.accounts.miner.key,
            amount: actual_reward,
            timestamp: current_time,
            difficulty,
        });

        msg!("Mined {} tokens for miner {}", actual_reward, ctx.accounts.miner.key);
        Ok(())
    }

    pub fn create_stake_pool(
        ctx: Context<CreateStakePool>,
        reward_rate: u64,
        min_stake_duration: i64,
        max_stake_duration: i64,
    ) -> Result<()> {
        let stake_pool = &mut ctx.accounts.stake_pool;
        stake_pool.authority = *ctx.accounts.authority.key;
        stake_pool.reward_rate = reward_rate;
        stake_pool.min_stake_duration = min_stake_duration;
        stake_pool.max_stake_duration = max_stake_duration;
        stake_pool.total_staked = 0;
        stake_pool.total_rewards_paid = 0;
        stake_pool.created_at = Clock::get()?.unix_timestamp;

        msg!("Stake pool created with reward rate: {}", reward_rate);
        Ok(())
    }

    pub fn stake_tokens(ctx: Context<StakeTokens>, amount: u64, duration: i64) -> Result<()> {
        let stake_pool = &mut ctx.accounts.stake_pool;
        let clock = Clock::get()?;
        let current_time = clock.unix_timestamp;

        // Validate stake duration
        require!(
            duration >= stake_pool.min_stake_duration,
            MiningError::StakeDurationTooShort
        );
        require!(
            duration <= stake_pool.max_stake_duration,
            MiningError::StakeDurationTooLong
        );

        // Transfer tokens to stake pool
        let cpi_accounts = token::Transfer {
            from: ctx.accounts.user_token_account.to_account_info(),
            to: ctx.accounts.pool_token_account.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        token::transfer(cpi_ctx, amount)?;

        // Create stake position
        let stake_position = &mut ctx.accounts.stake_position;
        stake_position.owner = *ctx.accounts.user.key;
        stake_position.amount = amount;
        stake_position.staked_at = current_time;
        stake_position.unlock_at = current_time + duration;
        stake_position.reward_debt = 0;
        stake_position.claimed_rewards = 0;

        // Update pool statistics
        stake_pool.total_staked = stake_pool.total_staked.checked_add(amount).unwrap();

        emit!(StakedEvent {
            user: *ctx.accounts.user.key,
            amount,
            duration,
            unlock_at: stake_position.unlock_at,
        });

        msg!("Staked {} tokens for {} seconds", amount, duration);
        Ok(())
    }

    pub fn unstake_tokens(ctx: Context<UnstakeTokens>) -> Result<()> {
        let stake_position = &mut ctx.accounts.stake_position;
        let stake_pool = &mut ctx.accounts.stake_pool;
        let clock = Clock::get()?;
        let current_time = clock.unix_timestamp;

        // Check if stake is unlocked
        require!(
            current_time >= stake_position.unlock_at,
            MiningError::StakeStillLocked
        );

        // Calculate pending rewards
        let pending_rewards = calculate_pending_rewards(
            stake_position.amount,
            stake_position.staked_at,
            current_time,
            stake_pool.reward_rate,
            stake_position.reward_debt,
        );

        // Update pool statistics
        stake_pool.total_staked = stake_pool.total_staked.checked_sub(stake_position.amount).unwrap();
        stake_pool.total_rewards_paid = stake_pool.total_rewards_paid.checked_add(pending_rewards).unwrap();

        // Transfer staked tokens back to user
        let cpi_accounts = token::Transfer {
            from: ctx.accounts.pool_token_account.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.pool_authority.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        token::transfer(cpi_ctx, stake_position.amount)?;

        // Mint rewards to user
        if pending_rewards > 0 {
            let reward_cpi_accounts = token::MintTo {
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.user_token_account.to_account_info(),
                authority: ctx.accounts.mint_authority.to_account_info(),
            };
            let reward_cpi_program = ctx.accounts.token_program.to_account_info();
            let reward_cpi_ctx = CpiContext::new(reward_cpi_program, reward_cpi_accounts);
            token::mint_to(reward_cpi_ctx, pending_rewards)?;
        }

        emit!(UnstakedEvent {
            user: *ctx.accounts.user.key,
            amount: stake_position.amount,
            rewards: pending_rewards,
        });

        msg!("Unstaked {} tokens with {} rewards", stake_position.amount, pending_rewards);
        Ok(())
    }

    pub fn claim_rewards(ctx: Context<ClaimRewards>) -> Result<()> {
        let stake_position = &mut ctx.accounts.stake_position;
        let stake_pool = &ctx.accounts.stake_pool;
        let clock = Clock::get()?;
        let current_time = clock.unix_timestamp;

        // Calculate pending rewards
        let pending_rewards = calculate_pending_rewards(
            stake_position.amount,
            stake_position.staked_at,
            current_time,
            stake_pool.reward_rate,
            stake_position.reward_debt,
        );

        require!(pending_rewards > 0, MiningError::NoRewardsToClaim);

        // Update reward debt
        stake_position.reward_debt = stake_position.reward_debt.checked_add(pending_rewards).unwrap();
        stake_position.claimed_rewards = stake_position.claimed_rewards.checked_add(pending_rewards).unwrap();

        // Mint rewards to user
        let cpi_accounts = token::MintTo {
            mint: ctx.accounts.mint.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.mint_authority.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        token::mint_to(cpi_ctx, pending_rewards)?;

        emit!(RewardsClaimedEvent {
            user: *ctx.accounts.user.key,
            amount: pending_rewards,
        });

        msg!("Claimed {} rewards", pending_rewards);
        Ok(())
    }

    pub fn update_mining_difficulty(ctx: Context<UpdateMiningDifficulty>, new_difficulty: u64) -> Result<()> {
        let global_config = &mut ctx.accounts.global_config;
        global_config.mining_difficulty = new_difficulty;
        global_config.last_updated = Clock::get()?.unix_timestamp;

        emit!(MiningDifficultyUpdated {
            new_difficulty,
            updated_at: global_config.last_updated,
        });

        msg!("Mining difficulty updated to {}", new_difficulty);
        Ok(())
    }
}

// Helper functions
fn calculate_mining_difficulty(total_mined: u64) -> u64 {
    // Dynamic difficulty adjustment based on total supply
    let base_difficulty = 1_000_000;
    let difficulty_multiplier = total_mined / 1_000_000_000; // Increase difficulty every 1B tokens
    base_difficulty.saturating_mul(difficulty_multiplier.saturating_add(1))
}

fn calculate_mining_reward(base_amount: u64, difficulty: u64) -> u64 {
    // Reward inversely proportional to difficulty
    if difficulty == 0 {
        return base_amount;
    }
    base_amount.saturating_mul(1_000_000).saturating_div(difficulty)
}

fn calculate_pending_rewards(
    staked_amount: u64,
    staked_at: i64,
    current_time: i64,
    reward_rate: u64,
    reward_debt: u64,
) -> u64 {
    let staked_duration = current_time.saturating_sub(staked_at) as u64;
    let total_rewards = staked_amount
        .saturating_mul(staked_duration)
        .saturating_mul(reward_rate)
        / 1_000_000; // Normalize by seconds
    total_rewards.saturating_sub(reward_debt)
}

// Account contexts
#[derive(Accounts)]
pub struct InitializeMint<'info> {
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    #[account(mut)]
    pub transfer_fee_config: Account<'info, TransferFeeConfig>,
    #[account(mut)]
    pub metadata_pointer: Account<'info, MetadataPointer>,
    pub authority: Signer<'info>,
    pub metadata_account: AccountInfo<'info>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct MineTokens<'info> {
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    #[account(mut)]
    pub miner_token_account: Account<'info, TokenAccount>,
    pub mint_authority: Signer<'info>,
    #[account(mut, seeds = [b"miner", miner.key.as_ref()], bump)]
    pub miner_stats: Account<'info, MinerStats>,
    pub miner: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct CreateStakePool<'info> {
    #[account(init, payer = authority, space = 8 + size_of::<StakePool>())]
    pub stake_pool: Account<'info, StakePool>,
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct StakeTokens<'info> {
    #[account(mut)]
    pub stake_pool: Account<'info, StakePool>,
    #[account(init, payer = user, space = 8 + size_of::<StakePosition>(), seeds = [b"stake", user.key.as_ref(), stake_pool.key().as_ref()], bump)]
    pub stake_position: Account<'info, StakePosition>,
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,
    #[account(mut)]
    pub pool_token_account: Account<'info, TokenAccount>,
    pub user: Signer<'info>,
    pub pool_authority: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct UnstakeTokens<'info> {
    #[account(mut)]
    pub stake_pool: Account<'info, StakePool>,
    #[account(mut, close = user, seeds = [b"stake", user.key.as_ref(), stake_pool.key().as_ref()], bump)]
    pub stake_position: Account<'info, StakePosition>,
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,
    #[account(mut)]
    pub pool_token_account: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    pub mint_authority: Signer<'info>,
    pub user: Signer<'info>,
    pub pool_authority: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct ClaimRewards<'info> {
    #[account(mut)]
    pub stake_pool: Account<'info, StakePool>,
    #[account(mut)]
    pub stake_position: Account<'info, StakePosition>,
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    pub mint_authority: Signer<'info>,
    pub user: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct UpdateMiningDifficulty<'info> {
    #[account(mut, seeds = [b"global_config"], bump)]
    pub global_config: Account<'info, GlobalConfig>,
    pub authority: Signer<'info>,
}

// Account structures
#[account]
pub struct MinerStats {
    pub last_mined_timestamp: i64,
    pub total_mined: u64,
    pub mining_count: u64,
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
}

#[account]
pub struct StakePosition {
    pub owner: Pubkey,
    pub amount: u64,
    pub staked_at: i64,
    pub unlock_at: i64,
    pub reward_debt: u64,
    pub claimed_rewards: u64,
}

#[account]
pub struct GlobalConfig {
    pub mining_difficulty: u64,
    pub last_updated: i64,
}

// Events
#[event]
pub struct MinedEvent {
    pub miner: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
    pub difficulty: u64,
}

#[event]
pub struct StakedEvent {
    pub user: Pubkey,
    pub amount: u64,
    pub duration: i64,
    pub unlock_at: i64,
}

#[event]
pub struct UnstakedEvent {
    pub user: Pubkey,
    pub amount: u64,
    pub rewards: u64,
}

#[event]
pub struct RewardsClaimedEvent {
    pub user: Pubkey,
    pub amount: u64,
}

#[event]
pub struct MiningDifficultyUpdated {
    pub new_difficulty: u64,
    pub updated_at: i64,
}

// Errors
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
}