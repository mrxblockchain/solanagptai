use anchor_lang::prelude::*;
use anchor_spl::token::{self, TokenAccount, Token};

pub struct SwapParams {
    pub amount_in: u64,
    pub minimum_amount_out: u64,
    pub fee_rate: u64,
}

pub fn execute_swap_v2(
    ctx: Context<SwapV2>,
    params: SwapParams,
) -> Result<()> {
    let amm_info = &ctx.accounts.amm_info;
    let input_vault = &ctx.accounts.input_vault;
    let output_vault = &ctx.accounts.output_vault;
    let user_input_account = &ctx.accounts.user_input_account;
    let user_output_account = &ctx.accounts.user_output_account;

    // Calculate fee
    let fee_amount = params.amount_in
        .checked_mul(params.fee_rate)
        .unwrap()
        .checked_div(10000)
        .unwrap();

    let amount_in_after_fee = params.amount_in.checked_sub(fee_amount).unwrap();

    // Calculate amount out using constant product formula
    let product = input_vault.amount.checked_mul(output_vault.amount).unwrap();
    let new_input_amount = input_vault.amount.checked_add(amount_in_after_fee).unwrap();
    let new_output_amount = product.checked_div(new_input_amount).unwrap();
    let amount_out = output_vault.amount.checked_sub(new_output_amount).unwrap();

    // Validate minimum amount out
    require!(amount_out >= params.minimum_amount_out, RaydiumError::InsufficientOutputAmount);

    // Transfer tokens from user to input vault
    let cpi_accounts = token::Transfer {
        from: user_input_account.to_account_info(),
        to: input_vault.to_account_info(),
        authority: ctx.accounts.user_authority.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    token::transfer(cpi_ctx, params.amount_in)?;

    // Transfer tokens from output vault to user
    let transfer_out_accounts = token::Transfer {
        from: output_vault.to_account_info(),
        to: user_output_account.to_account_info(),
        authority: ctx.accounts.amm_authority.to_account_info(),
    };
    let transfer_out_ctx = CpiContext::new(cpi_program, transfer_out_accounts);
    token::transfer(transfer_out_ctx, amount_out)?;

    // Transfer fee to fee account
    if fee_amount > 0 {
        let fee_accounts = token::Transfer {
            from: input_vault.to_account_info(),
            to: ctx.accounts.fee_account.to_account_info(),
            authority: ctx.accounts.amm_authority.to_account_info(),
        };
        let fee_ctx = CpiContext::new(cpi_program, fee_accounts);
        token::transfer(fee_ctx, fee_amount)?;
    }

    Ok(())
}

#[derive(Accounts)]
pub struct SwapV2<'info> {
    pub amm_info: AccountInfo<'info>,
    pub amm_authority: AccountInfo<'info>,
    pub input_vault: Account<'info, TokenAccount>,
    pub output_vault: Account<'info, TokenAccount>,
    pub user_input_account: Account<'info, TokenAccount>,
    pub user_output_account: Account<'info, TokenAccount>,
    pub user_authority: Signer<'info>,
    pub fee_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}