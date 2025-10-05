use anchor_lang::prelude::*;
use anchor_spl::token::{self, TokenAccount, Token};
use anchor_spl::associated_token::AssociatedToken;
use std::mem::size_of;

pub mod error;
pub mod vault;
pub mod strategies;

pub use error::*;
pub use vault::*;
pub use strategies::*;

declare_id!("YourFlashLoanVaultProgramIDHere");

#[program]
pub mod flash_loan_vault {
    use super::*;

    pub fn initialize_vault(
        ctx: Context<InitializeVault>,
        fee_percentage: u64,
        max_loan_amount: u64,
        cooldown_period: i64,
    ) -> Result<()> {
            let vault = &mut ctx.accounts.vault;
            vault.authority = *ctx.accounts.authority.key;
            vault.fee_percentage = fee_percentage;
            vault.max_loan_amount = max_loan_amount;
            vault.cooldown_period = cooldown_period;
            vault.total_loans_executed = 0;
            vault.total_fees_collected = 0;
            vault.is_active = true;
            vault.created_at = Clock::get()?.unix_timestamp;

            msg!("Flash loan vault initialized by {}", ctx.accounts.authority.key);
            Ok(())
        }

    pub fn execute_flash_loan<'info>(
        ctx: Context<'_, '_, '_, 'info, ExecuteFlashLoan<'info>>,
        loan_amount: u64,
        strategy_data: Vec<u8>,
    ) -> Result<()> {
            let vault = &ctx.accounts.vault;
            let clock = Clock::get()?;
            let current_time = clock.unix_timestamp;

            // Verify authority
            require!(
                vault.authority == *ctx.accounts.user.key,
                FlashLoanError::UnauthorizedUser
            );

            // Check vault is active
            require!(vault.is_active, FlashLoanError::VaultInactive);

            // Check loan amount
            require!(
                loan_amount <= vault.max_loan_amount,
                FlashLoanError::LoanAmountTooLarge
            );

            // Check cooldown
            if let Some(last_loan_time) = ctx.accounts.user_stats.last_loan_time {
                require!(
                    current_time - last_loan_time >= vault.cooldown_period,
                    FlashLoanError::CooldownActive
                );
            }

            // Calculate fee
            let fee_amount = (loan_amount * vault.fee_percentage) / 10000;

            // Execute flash loan via external protocol (Solend/Marginfi)
            // This would be implemented with actual CPI calls
            let flash_loan_result = execute_external_flash_loan(
                ctx.accounts.external_program,
                ctx.accounts.lending_market,
                ctx.accounts.reserve,
                ctx.accounts.user_token_account,
                loan_amount,
                strategy_data,
            )?;

            // Update vault statistics
            vault.total_loans_executed += 1;
            vault.total_fees_collected += fee_amount;

            // Update user statistics
            let user_stats = &mut ctx.accounts.user_stats;
            user_stats.last_loan_time = Some(current_time);
            user_stats.total_loans_taken += 1;
            user_stats.total_fees_paid += fee_amount;

            emit!(FlashLoanExecuted {
                user: *ctx.accounts.user.key,
                amount: loan_amount,
                fee: fee_amount,
                strategy_hash: hash(&strategy_data),
                timestamp: current_time,
            });

            msg!("Flash loan executed: {} MRX with {} fee", loan_amount, fee_amount);
            Ok(())
        }

    pub fn update_vault_config(
        ctx: Context<UpdateVaultConfig>,
        new_fee_percentage: u64,
        new_max_loan_amount: u64,
        new_cooldown_period: i64,
    ) -> Result<()> {
            let vault = &mut ctx.accounts.vault;
            require!(
                vault.authority == *ctx.accounts.authority.key,
                FlashLoanError::UnauthorizedUser
            );

            vault.fee_percentage = new_fee_percentage;
            vault.max_loan_amount = new_max_loan_amount;
            vault.cooldown_period = new_cooldown_period;
            vault.last_updated = Clock::get()?.unix_timestamp;

            emit!(VaultConfigUpdated {
                new_fee_percentage,
                new_max_loan_amount,
                new_cooldown_period,
                updated_at: vault.last_updated,
            });

            msg!("Vault config updated by {}", ctx.accounts.authority.key);
            Ok(())
        }
}

// Helper function to execute external flash loan
fn execute_external_flash_loan(
    external_program: &AccountInfo,
    lending_market: &AccountInfo,
    reserve: &AccountInfo,
    user_token_account: &Account<TokenAccount>,
    amount: u64,
    strategy_data: Vec<u8>,
) -> Result<()> {
    // This would implement actual CPI calls to Solend or Marginfi
    // For now, we'll simulate a successful flash loan
    msg!("Executing external flash loan for {} tokens", amount);
    Ok(())
}

// Account contexts
#[derive(Accounts)]
pub struct InitializeVault<'info> {
    #[account(init, payer = authority, space = 8 + size_of::<FlashLoanVault>())]
    pub vault: Account<'info, FlashLoanVault>,
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct ExecuteFlashLoan<'info> {
    #[account(mut)]
    pub vault: Account<'info, FlashLoanVault>,
    pub user: Signer<'info>,
    #[account(mut)]
    pub user_stats: Account<'info, UserStats>,
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,
    pub lending_market: AccountInfo<'info>,
    pub reserve: AccountInfo<'info>,
    pub external_program: AccountInfo<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateVaultConfig<'info> {
    #[account(mut)]
    pub vault: Account<'info, FlashLoanVault>,
    pub authority: Signer<'info>,
}

// Events
#[event]
pub struct FlashLoanExecuted {
    pub user: Pubkey,
    pub amount: u64,
    pub fee: u64,
    pub strategy_hash: [u8; 32],
    pub timestamp: i64,
}

#[event]
pub struct VaultConfigUpdated {
    pub new_fee_percentage: u64,
    pub new_max_loan_amount: u64,
    pub new_cooldown_period: i64,
    pub updated_at: i64,
}
