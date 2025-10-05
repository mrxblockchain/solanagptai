use anchor_lang::prelude::*;
use crate::state::*;

/// Calculate vested amount based on current time and vesting schedule
pub fn calculate_vested_amount(
    vesting_schedule: &VestingSchedule,
    current_time: i64,
) -> Result<u64> {
    // If cliff not reached, no tokens vested
    if current_time < vesting_schedule.cliff_time {
        return Ok(0);
    }

    // If vesting period ended, all tokens vested
    if current_time >= vesting_schedule.end_time {
        return Ok(vesting_schedule.total_amount);
    }

    // Calculate linear vesting
    let time_elapsed = current_time - vesting_schedule.start_time;
    let total_duration = vesting_schedule.end_time - vesting_schedule.start_time;

    if total_duration == 0 {
        return Ok(vesting_schedule.total_amount);
    }

    let vested_amount = (vesting_schedule.total_amount as u128)
        .checked_mul(time_elapsed as u128)
        .ok_or(PrivateTokenError::ArithmeticOverflow)?
        .checked_div(total_duration as u128)
        .ok_or(PrivateTokenError::ArithmeticOverflow)? as u64;

    Ok(vested_amount)
}

/// Validate vesting schedule parameters
pub fn validate_vesting_schedule(
    start_time: i64,
    end_time: i64,
    cliff_time: i64,
    total_amount: u64,
) -> Result<()> {
    let current_time = Clock::get()?.unix_timestamp;

    // Basic time validations
    require!(start_time <= end_time, PrivateTokenError::InvalidTimeParameters);
    require!(cliff_time <= end_time, PrivateTokenError::InvalidTimeParameters);
    require!(start_time >= current_time, PrivateTokenError::InvalidTimeParameters);

    // Amount validation
    require!(total_amount > 0, PrivateTokenError::InvalidMintAmount);

    Ok(())
}

/// Check if transfer is allowed based on restrictions
pub fn check_transfer_restriction(
    from: &Pubkey,
    to: &Pubkey,
    amount: u64,
    restrictions: &[TransferRestriction],
) -> Result<()> {
    for restriction in restrictions {
        if restriction.from_account == *from && restriction.to_account == *to {
            match restriction.restriction_type {
                RestrictionType::Blocked => {
                    return err!(PrivateTokenError::TransferRestricted);
                }
                RestrictionType::Limited { max_amount } => {
                    if amount > max_amount {
                        return err!(PrivateTokenError::TransferRestricted);
                    }
                }
                RestrictionType::TimeLocked { unlock_time } => {
                    let current_time = Clock::get()?.unix_timestamp;
                    if current_time < unlock_time {
                        return err!(PrivateTokenError::TransferRestricted);
                    }
                }
            }
        }
    }

    Ok(())
}

/// Generate a unique seed for vesting schedule PDA
pub fn vesting_schedule_seed(beneficiary: &Pubkey, authority: &Pubkey) -> [u8; 32] {
    let mut seed = [0u8; 32];
    seed[0..32].copy_from_slice(&beneficiary.to_bytes());
    seed[16..32].copy_from_slice(&authority.to_bytes()[..16]);
    seed
}

/// Calculate transfer fee based on token configuration
pub fn calculate_transfer_fee(amount: u64, fee_basis_points: u16, max_fee: u64) -> u64 {
    let fee = (amount as u128)
        .checked_mul(fee_basis_points as u128)
        .unwrap_or(0)
        .checked_div(10000)
        .unwrap_or(0) as u64;

    fee.min(max_fee)
}

/// Validate minting authority permissions
pub fn validate_minting_authority(
    authority: &Pubkey,
    mint_authority: &COption<Pubkey>,
    config: &PrivateTokenConfig,
) -> Result<()> {
    // Check if emergency mode is active
    require!(!config.emergency_mode, PrivateTokenError::EmergencyModeActive);

    // Check if authority matches mint authority
    if let COption::Some(mint_auth) = mint_authority {
        require!(authority == mint_auth, PrivateTokenError::UnauthorizedMint);
    } else {
        return err!(PrivateTokenError::InvalidAuthority);
    }

    Ok(())
}

/// Log distribution event for tracking
pub fn log_token_distribution(
    recipient: &Pubkey,
    amount: u64,
    distribution_type: DistributionType,
    transaction_hash: [u8; 32],
) {
    msg!(
        "Token distribution: recipient={}, amount={}, type={:?}, tx={}",
        recipient,
        amount,
        distribution_type,
        bs58::encode(&transaction_hash).into_string()
    );
}

/// Validate distribution parameters
pub fn validate_distribution(
    authority: &Pubkey,
    recipient: &Pubkey,
    amount: u64,
    config: &PrivateTokenConfig,
) -> Result<()> {
    // Check authority
    require!(authority == &config.authority, PrivateTokenError::InvalidAuthority);

    // Check amount
    require!(amount > 0, PrivateTokenError::InvalidMintAmount);

    // Check recipient
    require!(recipient != &Pubkey::default(), PrivateTokenError::InvalidRecipient);

    Ok(())
}
