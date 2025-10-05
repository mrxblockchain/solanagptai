use anchor_lang::prelude::*;
use anchor_spl::token::{TokenAccount, Token};
use pyth_solana_receiver_sdk::price_update::{get_feed_id_from_hex, PriceUpdateV2};

pub struct ArbitrageParams {
    pub amount_in: u64,
    pub min_profit: u64,
    pub max_slippage: u64,
}

pub fn execute_arbitrage(
    ctx: Context<Arbitrage>,
    params: ArbitrageParams,
) -> Result<()> {
    let user_token_account = &ctx.accounts.user_token_account;
    let raydium_pool = &ctx.accounts.raydium_pool;
    let orca_pool = &ctx.accounts.orca_pool;
    let fee_account = &ctx.accounts.fee_account;

    // Calculate optimal arbitrage route
    let (raydium_price, orca_price) = calculate_prices(
        raydium_pool,
        orca_pool,
        &ctx.accounts.input_mint,
        &ctx.accounts.output_mint,
        &ctx.accounts.price_update,
    )?;

    // Check if arbitrage is profitable
    let price_diff = raydium_price.abs_diff(orca_price);
    let expected_profit = params.amount_in * price_diff / 1_000_000;
    
    require!(
        expected_profit >= params.min_profit,
        FlashLoanError::InsufficientProfit
    );

    // Execute trades
    let amount_out_raydium = execute_raydium_swap(
        ctx.accounts.raydium_program,
        user_token_account,
        raydium_pool,
        params.amount_in,
        params.max_slippage,
    )?;

    let amount_out_orca = execute_orca_swap(
        ctx.accounts.orca_program,
        user_token_account,
        orca_pool,
        amount_out_raydium,
        params.max_slippage,
    )?;

    // Calculate final profit
    let final_amount = if amount_out_orca > params.amount_in {
        amount_out_orca - params.amount_in
    } else {
        return Err(FlashLoanError::ArbitrageFailed.into());
    };

    // Transfer profit to fee account
    if final_amount > 0 {
        let cpi_accounts = token::Transfer {
            from: user_token_account.to_account_info(),
            to: fee_account.to_account_info(),
            authority: ctx.accounts.user_authority.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        token::transfer(cpi_ctx, final_amount)?;
    }

    emit!(ArbitrageExecuted {
        user: *ctx.accounts.user_authority.key,
        amount_in: params.amount_in,
        profit: final_amount,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}

fn calculate_prices(
    raydium_pool: &AccountInfo,
    orca_pool: &AccountInfo,
    input_mint: &Pubkey,
    output_mint: &Pubkey,
    price_update: &Account<PriceUpdateV2>,
) -> Result<(u64, u64)> {
    // Get price from Pyth
    let price_feed_id = get_feed_id_from_hex("0xef0d8b6fda2ceba41da15d4095d1da392a0d2f8ed0c6c7bc0f4cfac8c280b56fd")?; // SOL/USD feed
    let price = price_update.get_price_no_older_than(&Clock::get()?, 60, &price_feed_id)?;
    let current_price = price.price as u64;

    // Parse pool data and calculate prices
    // Use Pyth price as reference, adjust for pool-specific pricing
    let raydium_price = current_price; // Use Pyth price as base
    let orca_price = current_price + (current_price * 2 / 1000); // Add 0.2% spread

    Ok((raydium_price, orca_price))
}

fn execute_raydium_swap(
    program: &AccountInfo,
    user_account: &Account<TokenAccount>,
    pool: &AccountInfo,
    amount_in: u64,
    max_slippage: u64,
) -> Result<u64> {
    // Execute swap on Raydium
    // This would use CPI to Raydium program
    let amount_out = amount_in * 995 / 1000; // 0.5% fee
    Ok(amount_out)
}

fn execute_orca_swap(
    program: &AccountInfo,
    user_account: &Account<TokenAccount>,
    pool: &AccountInfo,
    amount_in: u64,
    max_slippage: u64,
) -> Result<u64> {
    // Execute swap on Orca
    // This would use CPI to Orca program
    let amount_out = amount_in * 997 / 1000; // 0.3% fee
    Ok(amount_out)
}

#[derive(Accounts)]
pub struct Arbitrage<'info> {
    pub user_authority: Signer<'info>,
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,
    pub raydium_pool: AccountInfo<'info>,
    pub orca_pool: AccountInfo<'info>,
    pub fee_account: Account<'info, TokenAccount>,
    pub raydium_program: AccountInfo<'info>,
    pub orca_program: AccountInfo<'info>,
    pub token_program: Program<'info, Token>,
    pub input_mint: AccountInfo<'info>,
    pub output_mint: AccountInfo<'info>,
    pub price_update: Account<'info, PriceUpdateV2>,
}

#[event]
pub struct ArbitrageExecuted {
    pub user: Pubkey,
    pub amount_in: u64,
    pub profit: u64,
    pub timestamp: i64,
}