use anchor_lang::prelude::*;
use anchor_spl::token::{TokenAccount, Token};
use pyth_solana_receiver_sdk::price_update::{get_feed_id_from_hex, PriceUpdateV2};

pub struct LiquidationParams {
    pub target_position: Pubkey,
    pub min_collateral_ratio: u64,
}

pub fn execute_liquidation(
    ctx: Context<Liquidation>,
    params: LiquidationParams,
) -> Result<()> {
    let lending_market = &ctx.accounts.lending_market;
    let target_obligation = &ctx.accounts.target_obligation;
    let liquidator_token_account = &ctx.accounts.liquidator_token_account;
    let fee_account = &ctx.accounts.fee_account;

    // Check if position is undercollateralized
    let collateral_ratio = calculate_collateral_ratio(target_obligation, &ctx.accounts.price_update)?;
    
    require!(
        collateral_ratio < params.min_collateral_ratio,
        FlashLoanError::PositionHealthy
    );

    // Calculate liquidation amount
    let liquidation_amount = calculate_liquidation_amount(target_obligation, &ctx.accounts.price_update)?;
    
    // Execute liquidation
    let collateral_seized = execute_liquidation_call(
        ctx.accounts.lending_program,
        lending_market,
        target_obligation,
        liquidator_token_account,
        liquidation_amount,
    )?;

    // Calculate liquidation bonus
    let liquidation_bonus = collateral_seized * 105 / 100; // 5% bonus
    let fee_amount = liquidation_bonus * 100 / 1000; // 10% fee

    // Transfer fees
    let cpi_accounts = token::Transfer {
        from: liquidator_token_account.to_account_info(),
        to: fee_account.to_account_info(),
        authority: ctx.accounts.liquidator_authority.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    token::transfer(cpi_ctx, fee_amount)?;

    emit!(LiquidationExecuted {
        liquidator: *ctx.accounts.liquidator_authority.key,
        target_position: params.target_position,
        collateral_seized,
        fee_amount,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}

fn calculate_collateral_ratio(obligation: &AccountInfo, price_update: &Account<PriceUpdateV2>) -> Result<u64> {
    // Get the current price from Pyth
    let price_feed = price_update.get_price_no_older_than(&Clock::get()?, 60)?;
    let price = price_feed.price as u64;

    // Parse obligation and calculate collateral ratio using real-time price
    // Simplified for example - in real implementation, parse obligation data
    let collateral_value = 1000 * price; // Assume 1000 units of collateral
    let debt_value = 800 * price; // Assume 800 units of debt

    let ratio = (collateral_value * 100) / debt_value;
    Ok(ratio)
}

fn calculate_liquidation_amount(obligation: &AccountInfo, price_update: &Account<PriceUpdateV2>) -> Result<u64> {
    // Get the current price from Pyth
    let price_feed = price_update.get_price_no_older_than(&Clock::get()?, 60)?;
    let price = price_feed.price as u64;

    // Calculate how much can be liquidated based on current price
    // Simplified for example - in real implementation, calculate based on liquidation threshold
    let max_liquidation = 500 * price; // Max liquidation amount based on price
    Ok(max_liquidation)
}

fn execute_liquidation_call(
    program: &AccountInfo,
    market: &AccountInfo,
    obligation: &AccountInfo,
    liquidator_account: &Account<TokenAccount>,
    amount: u64,
) -> Result<u64> {
    // Execute liquidation via CPI to lending program
    Ok(amount * 2) // Return 2x the liquidated amount as collateral
}

#[derive(Accounts)]
pub struct Liquidation<'info> {
    pub liquidator_authority: Signer<'info>,
    #[account(mut)]
    pub liquidator_token_account: Account<'info, TokenAccount>,
    pub target_obligation: AccountInfo<'info>,
    pub lending_market: AccountInfo<'info>,
    pub fee_account: Account<'info, TokenAccount>,
    pub lending_program: AccountInfo<'info>,
    pub token_program: Program<'info, Token>,
    pub price_update: Account<'info, PriceUpdateV2>,
}

#[event]
pub struct LiquidationExecuted {
    pub liquidator: Pubkey,
    pub target_position: Pubkey,
    pub collateral_seized: u64,
    pub fee_amount: u64,
    pub timestamp: i64,
}