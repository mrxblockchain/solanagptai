use anchor_lang::prelude::*;
use std::ops::{Add, Mul, Div, Sub};

pub fn calculate_fee(amount: u64, fee_rate: u64) -> Result<u64> {
    amount
        .checked_mul(fee_rate)
        .and_then(|result| result.checked_div(10000))
        .ok_or(FlashLoanError::MathOverflow)
}

pub fn safe_add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or(FlashLoanError::MathOverflow)
}

pub fn safe_sub(a: u64, b: u64) -> Result<u64> {
    a.checked_sub(b).ok_or(FlashLoanError::MathOverflow)
}

pub fn safe_mul(a: u64, b: u64) -> Result<u64> {
    a.checked_mul(b).ok_or(FlashLoanError::MathOverflow)
}

pub fn safe_div(a: u64, b: u64) -> Result<u64> {
    if b == 0 {
        return Err(FlashLoanError::DivisionByZero);
    }
    Ok(a / b)
}

pub fn calculate_slippage_amount(amount: u64, slippage_bps: u64) -> Result<u64> {
    amount
        .checked_mul(slippage_bps)
        .and_then(|result| result.checked_div(10000))
        .ok_or(FlashLoanError::MathOverflow)
}

pub fn validate_amount(amount: u64) -> Result<()> {
    if amount == 0 {
        return Err(FlashLoanError::InvalidAmount.into());
    }
    Ok(())
}

pub fn current_timestamp() -> Result<i64> {
    Ok(Clock::get()?.unix_timestamp)
}

pub fn calculate_percentage(value: u64, total: u64) -> Result<u64> {
    if total == 0 {
        return Ok(0);
    }
    safe_mul(value, 100)?.checked_div(total)
        .ok_or(FlashLoanError::MathOverflow)
}

pub fn parse_u64_from_bytes(data: &[u8]) -> Result<u64> {
    if data.len() < 8 {
        return Err(FlashLoanError::InvalidData.into());
    }
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&data[..8]);
    Ok(u64::from_le_bytes(bytes))
}

pub fn to_bytes_u64(value: u64) -> [u8; 8] {
    value.to_le_bytes()
}

pub fn calculate_apy(reward: u64, principal: u64, periods: u64) -> Result<u64> {
    if principal == 0 {
        return Ok(0);
    }
    let rate_per_period = safe_div(reward * 10000, principal)?;
    let apy = safe_mul(rate_per_period, periods)?.checked_div(100)?;
    Ok(apy)
}