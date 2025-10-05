use anchor_lang::prelude::*;
use anchor_spl::token::{self, TokenAccount, Token};
use anchor_spl::associated_token::AssociatedToken;
use std::mem::size_of;

declare_id!("YourLiquidityManagerProgramIDHere");

#[program]
pub mod liquidity_manager {
    use super::*;

    pub fn create_pool(
        ctx: Context<CreatePool>,
        token_a_mint: Pubkey,
        token_b_mint: Pubkey,
        fee_rate: u64,
    ) -> Result<()> {
            let pool = &mut ctx.accounts.pool;
            pool.authority = *ctx.accounts.authority.key;
            pool.token_a_mint = token_a_mint;
            pool.token_b_mint = token_b_mint;
            pool.fee_rate = fee_rate;
            pool.total_liquidity = 0;
            pool.total_volume = 0;
            pool.is_active = true;
            pool.created_at = Clock::get()?.unix_timestamp;

            emit!(PoolCreated {
                authority: *ctx.accounts.authority.key,
                token_a_mint,
                token_b_mint,
                fee_rate,
                timestamp: pool.created_at,
            });

            msg!("Liquidity pool created by {}", ctx.accounts.authority.key);
            Ok(())
        }

    pub fn add_liquidity(
        ctx: Context<AddLiquidity>,
        amount_a: u64,
        amount_b: u64,
        minimum_lp_tokens: u64,
    ) -> Result<()> {
            let pool = &mut ctx.accounts.pool;
            let user_position = &mut ctx.accounts.user_position;

            // Calculate LP tokens to mint
            let lp_tokens_to_mint = calculate_lp_tokens(
                amount_a,
                amount_b,
                pool.total_liquidity,
                pool.total_supply,
            )?;

            require!(
                lp_tokens_to_mint >= minimum_lp_tokens,
                LiquidityError::InsufficientLPTokens
            );

            // Transfer tokens from user to pool
            let cpi_accounts_a = token::Transfer {
                from: ctx.accounts.user_token_a.to_account_info(),
                to: ctx.accounts.pool_token_a.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            };
            let cpi_program = ctx.accounts.token_program.to_account_info();
            let cpi_ctx_a = CpiContext::new(cpi_program, cpi_accounts_a);
            token::transfer(cpi_ctx_a, amount_a)?;

            let cpi_accounts_b = token::Transfer {
                from: ctx.accounts.user_token_b.to_account_info(),
                to: ctx.accounts.pool_token_b.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            };
            let cpi_ctx_b = CpiContext::new(cpi_program, cpi_accounts_b);
            token::transfer(cpi_ctx_b, amount_b)?;

            // Mint LP tokens to user
            let mint_cpi_accounts = token::MintTo {
                mint: ctx.accounts.lp_mint.to_account_info(),
                to: ctx.accounts.user_lp_tokens.to_account_info(),
                authority: ctx.accounts.pool_authority.to_account_info(),
            };
            let mint_cpi_ctx = CpiContext::new(cpi_program, mint_cpi_accounts);
            token::mint_to(mint_cpi_ctx, lp_tokens_to_mint)?;

            // Update pool statistics
            pool.total_liquidity += amount_a + amount_b;
            pool.total_volume += amount_a + amount_b;

            // Update user position
            user_position.owner = *ctx.accounts.user.key;
            user_position.pool = ctx.accounts.pool.key();
            user_position.lp_tokens += lp_tokens_to_mint;
            user_position.token_a_amount += amount_a;
            user_position.token_b_amount += amount_b;
            user_position.updated_at = Clock::get()?.unix_timestamp;

            emit!(LiquidityAdded {
                user: *ctx.accounts.user.key,
                pool: ctx.accounts.pool.key(),
                amount_a,
                amount_b,
                lp_tokens: lp_tokens_to_mint,
                timestamp: user_position.updated_at,
            });

            msg!("Added liquidity: {} A, {} B", amount_a, amount_b);
            Ok(())
        }

    pub fn remove_liquidity(
        ctx: Context<RemoveLiquidity>,
        lp_tokens: u64,
        minimum_a: u64,
        minimum_b: u64,
    ) -> Result<()> {
            let pool = &ctx.accounts.pool;
            let user_position = &mut ctx.accounts.user_position;

            require!(
                user_position.lp_tokens >= lp_tokens,
                LiquidityError::InsufficientLPTokens
            );

            // Calculate token amounts to return
            let (amount_a, amount_b) = calculate_token_amounts(
                lp_tokens,
                pool.total_supply,
                pool.token_a_reserves,
                pool.token_b_reserves,
            )?;

            require!(
                amount_a >= minimum_a,
                LiquidityError::InsufficientTokenA
            );
            require!(
                amount_b >= minimum_b,
                LiquidityError::InsufficientTokenB
            );

            // Burn LP tokens
            let burn_cpi_accounts = token::Burn {
                mint: ctx.accounts.lp_mint.to_account_info(),
                from: ctx.accounts.user_lp_tokens.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            };
            let burn_cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), burn_cpi_accounts);
            token::burn(burn_cpi_ctx, lp_tokens)?;

            // Transfer tokens back to user
            let transfer_a_accounts = token::Transfer {
                from: ctx.accounts.pool_token_a.to_account_info(),
                to: ctx.accounts.user_token_a.to_account_info(),
                authority: ctx.accounts.pool_authority.to_account_info(),
            };
            let transfer_a_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), transfer_a_accounts);
            token::transfer(transfer_a_ctx, amount_a)?;

            let transfer_b_accounts = token::Transfer {
                from: ctx.accounts.pool_token_b.to_account_info(),
                to: ctx.accounts.user_token_b.to_account_info(),
                authority: ctx.accounts.pool_authority.to_account_info(),
            };
            let transfer_b_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), transfer_b_accounts);
            token::transfer(transfer_b_ctx, amount_b)?;

            // Update pool statistics
            pool.total_liquidity -= amount_a + amount_b;

            // Update user position
            user_position.lp_tokens -= lp_tokens;
            user_position.token_a_amount -= amount_a;
            user_position.token_b_amount -= amount_b;
            user_position.updated_at = Clock::get()?.unix_timestamp;

            emit!(LiquidityRemoved {
                user: *ctx.accounts.user.key,
                pool: ctx.accounts.pool.key(),
                lp_tokens,
                amount_a,
                amount_b,
                timestamp: user_position.updated_at,
            });

            msg!("Removed liquidity: {} A, {} B", amount_a, amount_b);
            Ok(())
        }
}

// Helper functions
fn calculate_lp_tokens(
    amount_a: u64,
    amount_b: u64,
    pool_liquidity: u64,
    pool_supply: u64,
) -> Result<u64> {
    // Simplified LP token calculation
    if pool_liquidity == 0 {
        return Ok((amount_a * amount_b).sqrt());
    }
    let share_of_pool = (amount_a + amount_b) as u128 * pool_supply as u128 / pool_liquidity as u128;
    Ok(share_of_pool as u64)
}

fn calculate_token_amounts(
    lp_tokens: u64,
    pool_supply: u64,
    reserve_a: u64,
    reserve_b: u64,
) -> Result<(u64, u64)> {
    let amount_a = (lp_tokens as u128 * reserve_a as u128 / pool_supply as u128) as u64;
    let amount_b = (lp_tokens as u128 * reserve_b as u128 / pool_supply as u128) as u64;
    Ok((amount_a, amount_b))
}

// Account contexts
#[derive(Accounts)]
pub struct CreatePool<'info> {
    #[account(init, payer = authority, space = 8 + size_of::<LiquidityPool>())]
    pub pool: Account<'info, LiquidityPool>,
    pub authority: Signer<'info>,
    pub token_a_mint: AccountInfo<'info>,
    pub token_b_mint: AccountInfo<'info>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct AddLiquidity<'info> {
    #[account(mut)]
    pub pool: Account<'info, LiquidityPool>,
    #[account(mut)]
    pub user_position: Account<'info, UserPosition>,
    pub user: Signer<'info>,
    #[account(mut)]
    pub user_token_a: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_token_b: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_lp_tokens: Account<'info, TokenAccount>,
    #[account(mut)]
    pub pool_token_a: Account<'info, TokenAccount>,
    #[account(mut)]
    pub pool_token_b: Account<'info, TokenAccount>,
    pub lp_mint: Account<'info, Mint>,
    pub pool_authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RemoveLiquidity<'info> {
    #[account(mut)]
    pub pool: Account<'info, LiquidityPool>,
    #[account(mut)]
    pub user_position: Account<'info, UserPosition>,
    pub user: Signer<'info>,
    #[account(mut)]
    pub user_token_a: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_token_b: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_lp_tokens: Account<'info, TokenAccount>,
    #[account(mut)]
    pub pool_token_a: Account<'info, TokenAccount>,
    #[account(mut)]
    pub pool_token_b: Account<'info, TokenAccount>,
    pub lp_mint: Account<'info, Mint>,
    pub pool_authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

// Account structures
#[account]
pub struct LiquidityPool {
    pub authority: Pubkey,
    pub token_a_mint: Pubkey,
    pub token_b_mint: Pubkey,
    pub token_a_reserves: u64,
    pub token_b_reserves: u64,
    pub total_supply: u64,
    pub total_liquidity: u64,
    pub total_volume: u64,
    pub fee_rate: u64,
    pub is_active: bool,
    pub created_at: i64,
}

#[account]
pub struct UserPosition {
    pub owner: Pubkey,
    pub pool: Pubkey,
    pub lp_tokens: u64,
    pub token_a_amount: u64,
    pub token_b_amount: u64,
    pub updated_at: i64,
}

// Events
#[event]
pub struct PoolCreated {
    pub authority: Pubkey,
    pub token_a_mint: Pubkey,
    pub token_b_mint: Pubkey,
    pub fee_rate: u64,
    pub timestamp: i64,
}

#[event]
pub struct LiquidityAdded {
    pub user: Pubkey,
    pub pool: Pubkey,
    pub amount_a: u64,
    pub amount_b: u64,
    pub lp_tokens: u64,
    pub timestamp: i64,
}

#[event]
pub struct LiquidityRemoved {
    pub user: Pubkey,
    pub pool: Pubkey,
    pub lp_tokens: u64,
    pub amount_a: u64,
    pub amount_b: u64,
    pub timestamp: i64,
}

// Errors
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
}