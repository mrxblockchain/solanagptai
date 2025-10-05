use anchor_lang::prelude::*;
use std::ops::{Add, Mul, Div, Sub};

pub fn calculate_reward(
    base_amount: u64,
    difficulty: u64,
    staked_amount: u64,
    duration: i64,
    reward_rate: u64,
) -> Result<u64> {
    // Calculate base reward adjusted by difficulty
    let difficulty_adjusted = if difficulty == 0 {
        base_amount
    } else {
        base_amount.mul(1_000_000).div(difficulty)
    };

    // Apply staking multiplier
    let staking_multiplier = if staked_amount == 0 {
        1_000_000 // Base multiplier
    } else {
        1_000_000 + (staked_amount.div(1_000_000_000)).mul(100_000) // 10% bonus per 1B tokens
    };

    // Apply duration multiplier
    let duration_multiplier = duration as u64 * reward_rate;

    // Calculate final reward
    let final_reward = difficulty_adjusted
        .mul(staking_multiplier)
        .mul(duration_multiplier)
        .div(1_000_000_000_000_000);

    Ok(final_reward)
}

pub fn safe_add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or(MiningError::MathOverflow)
}

pub fn safe_sub(a: u64, b: u64) -> Result<u64> {
    a.checked_sub(b).ok_or(MiningError::MathOverflow)
}

pub fn safe_mul(a: u64, b: u64) -> Result<u64> {
    a.checked_mul(b).ok_or(MiningError::MathOverflow)
}

pub fn safe_div(a: u64, b: u64) -> Result<u64> {
    if b == 0 {
        return Err(MiningError::MathOverflow);
    }
    Ok(a / b)
}

pub fn current_timestamp() -> Result<i64> {
    Ok(Clock::get()?.unix_timestamp)
}

pub fn validate_amount(amount: u64) -> Result<()> {
    if amount == 0 {
        return Err(MiningError::InvalidTokenAmount.into());
    }
    Ok(())
}