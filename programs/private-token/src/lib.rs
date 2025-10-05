use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, TokenAccount, Token};
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_2022::{self as token_2022, Token2022};
use anchor_spl::token_2022::extension::transfer_fee::TransferFeeConfig;
use anchor_spl::token_2022::extension::metadata_pointer::MetadataPointer;
use anchor_spl::token_2022::extension::permanent_delegate::PermanentDelegate;
use std::mem::size_of;

pub mod state;
pub mod error;
pub mod utils;

pub use state::*;
pub use error::*;
pub use utils::*;

declare_id!("YourPrivateTokenProgramIDHere");

#[program]
pub mod private_token {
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
        let permanent_delegate = &mut ctx.accounts.permanent_delegate;

        // Initialize transfer fee extension
        transfer_fee_config.transfer_fee_basis_points = transfer_fee_basis_points;
        transfer_fee_config.maximum_fee = maximum_fee;

        // Initialize metadata pointer extension
        metadata_pointer.metadata_address = ctx.accounts.metadata_account.key();
        metadata_pointer.authority = Some(*ctx.accounts.authority.key);

        // Initialize permanent delegate (for emergency control)
        permanent_delegate.delegate = *ctx.accounts.authority.key;

        // Set mint authority to private authority (only owner can mint)
        mint.mint_authority = COption::Some(*ctx.accounts.authority.key);
        mint.freeze_authority = COption::Some(*ctx.accounts.authority.key);

        msg!("MRX mint initialized with private minting authority");
        Ok(())
    }

    pub fn private_mint(
        ctx: Context<PrivateMint>,
        amount: u64,
        recipient: Pubkey,
    ) -> Result<()> {
        // Verify that only private authority can mint
        require!(
            ctx.accounts.authority.key() == &ctx.accounts.mint.mint_authority.unwrap(),
            PrivateTokenError::UnauthorizedMint
        );

        // Create recipient's associated token account if it doesn't exist
        let recipient_ata = ctx.accounts.recipient_ata.to_account_info();
        if recipient_ata.amount == 0 {
            let cpi_accounts = token::CreateAssociatedTokenAccount {
                payer: ctx.accounts.authority.to_account_info(),
                associated_token: recipient_ata.to_account_info(),
                authority: ctx.accounts.authority.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                system_program: ctx.accounts.system_program.to_account_info(),
                token_program: ctx.accounts.token_program.to_account_info(),
                associated_token_program: ctx.accounts.associated_token_program.to_account_info(),
            };
            let cpi_ctx = CpiContext::new(ctx.accounts.associated_token_program.to_account_info(), cpi_accounts);
            token::create_associated_token_account(cpi_ctx)?;
        }

        // Mint tokens to recipient
        let cpi_accounts = token::MintTo {
            mint: ctx.accounts.mint.to_account_info(),
            to: recipient_ata.to_account_info(),
            authority: ctx.accounts.authority.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        token::mint_to(cpi_ctx, amount)?;

        emit!(PrivateMintEvent {
            authority: *ctx.accounts.authority.key,
            recipient,
            amount,
            timestamp: Clock::get()?.unix_timestamp,
        });

        msg!("Privately minted {} MRX tokens to {}", amount, recipient);
        Ok(())
    }

    pub fn create_vesting_schedule(
        ctx: Context<CreateVestingSchedule>,
        total_amount: u64,
        start_time: i64,
        end_time: i64,
        cliff_time: i64,
    ) -> Result<()> {
        require!(
            start_time < end_time,
            PrivateTokenError::InvalidVestingSchedule
        );
        require!(
            cliff_time <= end_time,
            PrivateTokenError::InvalidVestingSchedule
        );

        let vesting_schedule = &mut ctx.accounts.vesting_schedule;
        vesting_schedule.beneficiary = *ctx.accounts.beneficiary.key;
        vesting_schedule.authority = *ctx.accounts.authority.key;
        vesting_schedule.total_amount = total_amount;
        vesting_schedule.claimed_amount = 0;
        vesting_schedule.start_time = start_time;
        vesting_schedule.end_time = end_time;
        vesting_schedule.cliff_time = cliff_time;
        vesting_schedule.created_at = Clock::get()?.unix_timestamp;
        vesting_schedule.is_active = true;

        emit!(VestingScheduleCreated {
            beneficiary: *ctx.accounts.beneficiary.key,
            total_amount,
            start_time,
            end_time,
            cliff_time,
        });

        msg!("Vesting schedule created for {}", ctx.accounts.beneficiary.key);
        Ok(())
    }

    pub fn claim_vested_tokens(ctx: Context<ClaimVestedTokens>) -> Result<()> {
        let vesting_schedule = &mut ctx.accounts.vesting_schedule;
        let clock = Clock::get()?;
        let current_time = clock.unix_timestamp;

        require!(vesting_schedule.is_active, PrivateTokenError::VestingInactive);
        require!(current_time >= vesting_schedule.cliff_time, PrivateTokenError::CliffNotReached);
        require!(current_time <= vesting_schedule.end_time, PrivateTokenError::VestingExpired);

        let time_elapsed = current_time - vesting_schedule.start_time;
        let total_duration = vesting_schedule.end_time - vesting_schedule.start_time;
        let vested_amount = (vesting_schedule.total_amount as u128 * time_elapsed as u128 / total_duration as u128) as u64;
        let claimable_amount = vested_amount - vesting_schedule.claimed_amount;

        require!(claimable_amount > 0, PrivateTokenError::NothingToClaim);

        // Mint tokens to beneficiary
        let cpi_accounts = token::MintTo {
            mint: ctx.accounts.mint.to_account_info(),
            to: ctx.accounts.beneficiary_ata.to_account_info(),
            authority: ctx.accounts.authority.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        token::mint_to(cpi_ctx, claimable_amount)?;

        vesting_schedule.claimed_amount += claimable_amount;

        emit!(TokensClaimed {
            beneficiary: *ctx.accounts.beneficiary.key,
            amount: claimable_amount,
            timestamp: current_time,
        });

        msg!("Claimed {} vested MRX tokens", claimable_amount);
        Ok(())
    }

    pub fn emergency_freeze(ctx: Context<EmergencyFreeze>) -> Result<()> {
        let mint = &mut ctx.accounts.mint;
        mint.freeze_authority = COption::Some(*ctx.accounts.authority.key);

        emit!(EmergencyFreeze {
            authority: *ctx.accounts.authority.key,
            timestamp: Clock::get()?.unix_timestamp,
        });

        msg!("Emergency freeze activated by {}", ctx.accounts.authority.key);
        Ok(())
    }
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
    #[account(mut)]
    pub permanent_delegate: Account<'info, PermanentDelegate>,
    pub authority: Signer<'info>,
    pub metadata_account: AccountInfo<'info>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct PrivateMint<'info> {
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    pub authority: Signer<'info>,
    #[account(mut)]
    pub recipient_ata: Account<'info, TokenAccount>,
    pub recipient: SystemAccount<'info>,
    pub token_program: Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreateVestingSchedule<'info> {
    #[account(init, payer = authority, space = 8 + size_of::<VestingSchedule>())]
    pub vesting_schedule: Account<'info, VestingSchedule>,
    pub authority: Signer<'info>,
    pub beneficiary: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct ClaimVestedTokens<'info> {
    #[account(mut)]
    pub vesting_schedule: Account<'info, VestingSchedule>,
    pub authority: Signer<'info>,
    pub beneficiary: Signer<'info>,
    #[account(mut)]
    pub beneficiary_ata: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct EmergencyFreeze<'info> {
    pub authority: Signer<'info>,
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    pub permanent_delegate: Account<'info, PermanentDelegate>,
}

// Events
#[event]
pub struct PrivateMintEvent {
    pub authority: Pubkey,
    pub recipient: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct VestingScheduleCreated {
    pub beneficiary: Pubkey,
    pub total_amount: u64,
    pub start_time: i64,
    pub end_time: i64,
    pub cliff_time: i64,
}

#[event]
pub struct TokensClaimed {
    pub beneficiary: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct EmergencyFreeze {
    pub authority: Pubkey,
    pub timestamp: i64,
}
