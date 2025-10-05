use anchor_lang::prelude::*;
use anchor_spl::token::{self, TokenAccount, Token};
use anchor_spl::associated_token::AssociatedToken;
use std::mem::size_of;

declare_id!("5ZV5KpVh2L1Vv2dGZ5Vf2mXvX1Wv2dGZ5Vf2mXvX1Wv2");

#[program]
pub mod raydium_integration {
    use super::*;

    pub fn initialize_raydium_manager(
        ctx: Context<InitializeRaydiumManager>,
        fee_tier: u8,
        slippage_tolerance: u64,
    ) -> Result<()> {
        let manager = &mut ctx.accounts.manager;
        manager.authority = *ctx.accounts.authority.key;
        manager.fee_tier = fee_tier;
        manager.slippage_tolerance = slippage_tolerance;
        manager.total_swaps = 0;
        manager.total_volume = 0;
        manager.total_fees_paid = 0;
        manager.created_at = Clock::get()?.unix_timestamp;

        msg!("Raydium manager initialized");
        Ok(())
    }

    pub fn execute_swap<'info>(
        ctx: Context<'_, '_, '_, 'info, ExecuteSwap<'info>>,
        amount_in: u64,
        minimum_amount_out: u64,
        use_v3: bool,
    ) -> Result<()> {
        let manager = &mut ctx.accounts.manager;
        let clock = Clock::get()?;
        let current_time = clock.unix_timestamp;

        // Calculate fee
        let fee_amount = amount_in
            .checked_mul(30) // 0.3% fee
            .unwrap()
            / 10000;

        // Execute swap via Raydium CPI
        if use_v3 {
            // Use Raydium V3 (Concentrated Liquidity)
            let raydium_v3_cpi_accounts = RaydiumV3Swap {
                pool_state: ctx.accounts.pool_state.clone(),
                input_vault: ctx.accounts.input_vault.clone(),
                output_vault: ctx.accounts.output_vault.clone(),
                user_input_account: ctx.accounts.user_input_account.clone(),
                user_output_account: ctx.accounts.user_output_account.clone(),
                user_authority: ctx.accounts.user_authority.clone(),
                token_program: ctx.accounts.token_program.clone(),
                system_program: ctx.accounts.system_program.clone(),
            };
            let raydium_v3_cpi_ctx = CpiContext::new(ctx.accounts.raydium_program.clone(), raydium_v3_cpi_accounts);
            raydium_swap::cpi::swap_v3(raydium_v3_cpi_ctx, amount_in, minimum_amount_out)?;
        } else {
            // Use Raydium V2 (Constant Product)
            let raydium_v2_cpi_accounts = RaydiumV2Swap {
                amm_info: ctx.accounts.amm_info.clone(),
                input_vault: ctx.accounts.input_vault.clone(),
                output_vault: ctx.accounts.output_vault.clone(),
                user_input_account: ctx.accounts.user_input_account.clone(),
                user_output_account: ctx.accounts.user_output_account.clone(),
                user_authority: ctx.accounts.user_authority.clone(),
                token_program: ctx.accounts.token_program.clone(),
                system_program: ctx.accounts.system_program.clone(),
            };
            let raydium_v2_cpi_ctx = CpiContext::new(ctx.accounts.raydium_program.clone(), raydium_v2_cpi_accounts);
            raydium_swap::cpi::swap_v2(raydium_v2_cpi_ctx, amount_in, minimum_amount_out)?;
        }

        // Update manager statistics
        manager.total_swaps = manager.total_swaps.checked_add(1).unwrap();
        manager.total_volume = manager.total_volume.checked_add(amount_in).unwrap();
        manager.total_fees_paid = manager.total_fees_paid.checked_add(fee_amount).unwrap();

        emit!(SwapExecuted {
            user: *ctx.accounts.user_authority.key,
            amount_in,
            fee_amount,
            use_v3,
            timestamp: current_time,
        });

        msg!("Executed swap: {} in, fee: {}", amount_in, fee_amount);
        Ok(())
    }

    pub fn add_liquidity<'info>(
        ctx: Context<'_, '_, '_, 'info, AddLiquidity<'info>>,
        amount_a: u64,
        amount_b: u64,
        minimum_lp_tokens: u64,
    ) -> Result<()> {
        let manager = &mut ctx.accounts.manager;
        let clock = Clock::get()?;
        let current_time = clock.unix_timestamp;

        // Add liquidity via Raydium CPI
        let raydium_liquidity_accounts = RaydiumAddLiquidity {
            amm_info: ctx.accounts.amm_info.clone(),
            lp_mint: ctx.accounts.lp_mint.clone(),
            user_a_account: ctx.accounts.user_a_account.clone(),
            user_b_account: ctx.accounts.user_b_account.clone(),
            user_lp_account: ctx.accounts.user_lp_account.clone(),
            user_authority: ctx.accounts.user_authority.clone(),
            token_program: ctx.accounts.token_program.clone(),
            system_program: ctx.accounts.system_program.clone(),
        };
        let raydium_liquidity_ctx = CpiContext::new(ctx.accounts.raydium_program.clone(), raydium_liquidity_accounts);
        raydium_swap::cpi::add_liquidity(raydium_liquidity_ctx, amount_a, amount_b, minimum_lp_tokens)?;

        // Update manager statistics
        manager.total_liquidity_operations = manager.total_liquidity_operations.checked_add(1).unwrap();
        manager.total_liquidity_added_a = manager.total_liquidity_added_a.checked_add(amount_a).unwrap();
        manager.total_liquidity_added_b = manager.total_liquidity_added_b.checked_add(amount_b).unwrap();

        emit!(LiquidityAdded {
            user: *ctx.accounts.user_authority.key,
            amount_a,
            amount_b,
            timestamp: current_time,
        });

        msg!("Added liquidity: {} A, {} B", amount_a, amount_b);
        Ok(())
    }

    pub fn remove_liquidity<'info>(
        ctx: Context<'_, '_, '_, 'info, RemoveLiquidity<'info>>,
        lp_amount: u64,
        minimum_a: u64,
        minimum_b: u64,
    ) -> Result<()> {
        let manager = &mut ctx.accounts.manager;
        let clock = Clock::get()?;
        let current_time = clock.unix_timestamp;

        // Remove liquidity via Raydium CPI
        let raydium_remove_accounts = RaydiumRemoveLiquidity {
            amm_info: ctx.accounts.amm_info.clone(),
            lp_mint: ctx.accounts.lp_mint.clone(),
            user_a_account: ctx.accounts.user_a_account.clone(),
            user_b_account: ctx.accounts.user_b_account.clone(),
            user_lp_account: ctx.accounts.user_lp_account.clone(),
            user_authority: ctx.accounts.user_authority.clone(),
            token_program: ctx.accounts.token_program.clone(),
            system_program: ctx.accounts.system_program.clone(),
        };
        let raydium_remove_ctx = CpiContext::new(ctx.accounts.raydium_program.clone(), raydium_remove_accounts);
        raydium_swap::cpi::remove_liquidity(raydium_remove_ctx, lp_amount, minimum_a, minimum_b)?;

        // Update manager statistics
        manager.total_liquidity_operations = manager.total_liquidity_operations.checked_add(1).unwrap();

        emit!(LiquidityRemoved {
            user: *ctx.accounts.user_authority.key,
            lp_amount,
            timestamp: current_time,
        });

        msg!("Removed liquidity: {} LP tokens", lp_amount);
        Ok(())
    }

    pub fn create_concentrated_position<'info>(
        ctx: Context<'_, '_, '_, 'info, CreateConcentratedPosition<'info>>,
        lower_tick: i32,
        upper_tick: i32,
        amount_a: u64,
        amount_b: u64,
    ) -> Result<()> {
        let manager = &mut ctx.accounts.manager;
        let clock = Clock::get()?;
        let current_time = clock.unix_timestamp;

        // Create concentrated liquidity position via Raydium V3
        let raydium_v3_position_accounts = RaydiumV3CreatePosition {
            pool_state: ctx.accounts.pool_state.clone(),
            position_nft: ctx.accounts.position_nft.clone(),
            user_a_account: ctx.accounts.user_a_account.clone(),
            user_b_account: ctx.accounts.user_b_account.clone(),
            user_authority: ctx.accounts.user_authority.clone(),
            token_program: ctx.accounts.token_program.clone(),
            system_program: ctx.accounts.system_program.clone(),
            associated_token_program: ctx.accounts.associated_token_program.clone(),
        };
        let raydium_v3_position_ctx = CpiContext::new(ctx.accounts.raydium_program.clone(), raydium_v3_position_accounts);
        raydium_swap::cpi::create_position(raydium_v3_position_ctx, lower_tick, upper_tick, amount_a, amount_b)?;

        emit!(ConcentratedPositionCreated {
            user: *ctx.accounts.user_authority.key,
            lower_tick,
            upper_tick,
            amount_a,
            amount_b,
            timestamp: current_time,
        });

        msg!("Created concentrated position: ticks {}-{}, amounts: {} A, {} B", lower_tick, upper_tick, amount_a, amount_b);
        Ok(())
    }

    pub fn update_manager_config(
        ctx: Context<UpdateManagerConfig>,
        new_fee_tier: u8,
        new_slippage_tolerance: u64,
    ) -> Result<()> {
        let manager = &mut ctx.accounts.manager;
        manager.fee_tier = new_fee_tier;
        manager.slippage_tolerance = new_slippage_tolerance;
        manager.last_updated = Clock::get()?.unix_timestamp;

        emit!(ManagerConfigUpdated {
            new_fee_tier,
            new_slippage_tolerance,
            updated_at: manager.last_updated,
        });

        msg!("Manager config updated: fee_tier={}, slippage={}", new_fee_tier, new_slippage_tolerance);
        Ok(())
    }
}

// Account contexts
#[derive(Accounts)]
pub struct InitializeRaydiumManager<'info> {
    #[account(init, payer = authority, space = 8 + size_of::<RaydiumManager>())]
    pub manager: Account<'info, RaydiumManager>,
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct ExecuteSwap<'info> {
    #[account(mut)]
    pub manager: Account<'info, RaydiumManager>,
    pub user_authority: Signer<'info>,
    #[account(mut)]
    pub user_input_account: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_output_account: Account<'info, TokenAccount>,
    pub input_vault: AccountInfo<'info>,
    pub output_vault: AccountInfo<'info>,
    pub amm_info: AccountInfo<'info>,
    pub pool_state: AccountInfo<'info>,
    pub raydium_program: ProgramInfo<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AddLiquidity<'info> {
    #[account(mut)]
    pub manager: Account<'info, RaydiumManager>,
    pub user_authority: Signer<'info>,
    #[account(mut)]
    pub user_a_account: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_b_account: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_lp_account: Account<'info, TokenAccount>,
    pub lp_mint: AccountInfo<'info>,
    pub amm_info: AccountInfo<'info>,
    pub raydium_program: ProgramInfo<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RemoveLiquidity<'info> {
    #[account(mut)]
    pub manager: Account<'info, RaydiumManager>,
    pub user_authority: Signer<'info>,
    #[account(mut)]
    pub user_a_account: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_b_account: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_lp_account: Account<'info, TokenAccount>,
    pub lp_mint: AccountInfo<'info>,
    pub amm_info: AccountInfo<'info>,
    pub raydium_program: ProgramInfo<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreateConcentratedPosition<'info> {
    #[account(mut)]
    pub manager: Account<'info, RaydiumManager>,
    pub user_authority: Signer<'info>,
    #[account(mut)]
    pub user_a_account: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_b_account: Account<'info, TokenAccount>,
    pub position_nft: AccountInfo<'info>,
    pub pool_state: AccountInfo<'info>,
    pub raydium_program: ProgramInfo<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

#[derive(Accounts)]
pub struct UpdateManagerConfig<'info> {
    #[account(mut, seeds = [b"raydium_manager"], bump)]
    pub manager: Account<'info, RaydiumManager>,
    pub authority: Signer<'info>,
}

// Account structures
#[account]
pub struct RaydiumManager {
    pub authority: Pubkey,
    pub fee_tier: u8,
    pub slippage_tolerance: u64,
    pub total_swaps: u64,
    pub total_volume: u64,
    pub total_fees_paid: u64,
    pub total_liquidity_operations: u64,
    pub total_liquidity_added_a: u64,
    pub total_liquidity_added_b: u64,
    pub created_at: i64,
    pub last_updated: i64,
}

// CPI Account structures (simplified for example)
#[derive(Accounts)]
pub struct RaydiumV2Swap<'info> {
    pub amm_info: AccountInfo<'info>,
    pub input_vault: AccountInfo<'info>,
    pub output_vault: AccountInfo<'info>,
    pub user_input_account: Account<'info, TokenAccount>,
    pub user_output_account: Account<'info, TokenAccount>,
    pub user_authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RaydiumV3Swap<'info> {
    pub pool_state: AccountInfo<'info>,
    pub input_vault: AccountInfo<'info>,
    pub output_vault: AccountInfo<'info>,
    pub user_input_account: Account<'info, TokenAccount>,
    pub user_output_account: Account<'info, TokenAccount>,
    pub user_authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RaydiumAddLiquidity<'info> {
    pub amm_info: AccountInfo<'info>,
    pub lp_mint: AccountInfo<'info>,
    pub user_a_account: Account<'info, TokenAccount>,
    pub user_b_account: Account<'info, TokenAccount>,
    pub user_lp_account: Account<'info, TokenAccount>,
    pub user_authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RaydiumRemoveLiquidity<'info> {
    pub amm_info: AccountInfo<'info>,
    pub lp_mint: AccountInfo<'info>,
    pub user_a_account: Account<'info, TokenAccount>,
    pub user_b_account: Account<'info, TokenAccount>,
    pub user_lp_account: Account<'info, TokenAccount>,
    pub user_authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RaydiumV3CreatePosition<'info> {
    pub pool_state: AccountInfo<'info>,
    pub position_nft: AccountInfo<'info>,
    pub user_a_account: Account<'info, TokenAccount>,
    pub user_b_account: Account<'info, TokenAccount>,
    pub user_authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

// Events
#[event]
pub struct SwapExecuted {
    pub user: Pubkey,
    pub amount_in: u64,
    pub fee_amount: u64,
    pub use_v3: bool,
    pub timestamp: i64,
}

#[event]
pub struct LiquidityAdded {
    pub user: Pubkey,
    pub amount_a: u64,
    pub amount_b: u64,
    pub timestamp: i64,
}

#[event]
pub struct LiquidityRemoved {
    pub user: Pubkey,
    pub lp_amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct ConcentratedPositionCreated {
    pub user: Pubkey,
    pub lower_tick: i32,
    pub upper_tick: i32,
    pub amount_a: u64,
    pub amount_b: u64,
    pub timestamp: i64,
}

#[event]
pub struct ManagerConfigUpdated {
    pub new_fee_tier: u8,
    pub new_slippage_tolerance: u64,
    pub updated_at: i64,
}

// Errors
#[error_code]
pub enum RaydiumError {
    #[msg("Insufficient output amount")]
    InsufficientOutputAmount,
    #[msg("Slippage tolerance exceeded")]
    SlippageExceeded,
    #[msg("Invalid tick range")]
    InvalidTickRange,
    #[msg("Position already exists")]
    PositionAlreadyExists,
    #[msg("Insufficient liquidity")]
    InsufficientLiquidity,
    #[msg("Unauthorized access")]
    Unauthorized,
}