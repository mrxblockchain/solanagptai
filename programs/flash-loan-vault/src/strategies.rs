use anchor_lang::prelude::*;
use crate::error::FlashLoanError;

/// Strategy types for flash loans
#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum StrategyType {
    Arbitrage,
    Liquidation,
    YieldFarming,
    CollateralSwap,
    DebtRefinancing,
    Custom,
}

/// Strategy configuration
#[account]
pub struct StrategyConfig {
    pub strategy_type: StrategyType,
    pub is_enabled: bool,
    pub max_slippage: u64, // In basis points
    pub min_profit_threshold: u64, // Minimum profit in lamports
    pub max_gas_usage: u64, // Maximum compute units
    pub supported_protocols: Vec<Pubkey>, // Supported DEX/protocol IDs
    pub risk_level: RiskLevel,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Arbitrage strategy data
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct ArbitrageStrategy {
    pub token_in: Pubkey,
    pub token_out: Pubkey,
    pub amount_in: u64,
    pub min_amount_out: u64,
    pub dex_a: Pubkey, // First DEX
    pub dex_b: Pubkey, // Second DEX
    pub route: Vec<u8>, // Encoded swap route
}

/// Liquidation strategy data
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct LiquidationStrategy {
    pub borrower: Pubkey,
    pub collateral_token: Pubkey,
    pub debt_token: Pubkey,
    pub liquidation_amount: u64,
    pub min_collateral_out: u64,
    pub protocol: Pubkey, // Lending protocol
}

/// Yield farming strategy data
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct YieldFarmingStrategy {
    pub farm_protocol: Pubkey,
    pub pool_id: [u8; 32],
    pub token_a: Pubkey,
    pub token_b: Pubkey,
    pub amount_a: u64,
    pub amount_b: u64,
    pub reward_token: Pubkey,
    pub min_reward_amount: u64,
}

/// Strategy execution result
#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct StrategyResult {
    pub success: bool,
    pub profit_loss: i64, // Positive for profit, negative for loss
    pub gas_used: u64,
    pub execution_time: i64,
    pub error_code: Option<u32>,
    pub output_data: Vec<u8>,
}

/// Risk levels for strategies
#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Extreme,
}

/// Strategy execution context
pub struct StrategyContext<'info> {
    pub vault: &Account<'info, crate::vault::FlashLoanVault>,
    pub user: &Signer<'info>,
    pub token_program: &Program<'info, Token>,
    pub system_program: &Program<'info, System>,
    pub remaining_accounts: &'info [AccountInfo<'info>],
    pub strategy_data: Vec<u8>,
    pub loan_amount: u64,
}

impl StrategyConfig {
    pub const LEN: usize = 8 + // discriminator
        1 + // strategy_type
        1 + // is_enabled
        8 + // max_slippage
        8 + // min_profit_threshold
        8 + // max_gas_usage
        4 + (32 * 5) + // supported_protocols (max 5)
        1 + // risk_level
        8 + // created_at
        8; // updated_at

    pub fn is_risk_acceptable(&self, user_risk_tolerance: RiskLevel) -> bool {
        match (self.risk_level.clone(), user_risk_tolerance) {
            (RiskLevel::Low, _) => true,
            (RiskLevel::Medium, RiskLevel::Low) => false,
            (RiskLevel::Medium, _) => true,
            (RiskLevel::High, RiskLevel::Low | RiskLevel::Medium) => false,
            (RiskLevel::High, _) => true,
            (RiskLevel::Extreme, RiskLevel::Extreme) => true,
            (RiskLevel::Extreme, _) => false,
        }
    }
}

impl ArbitrageStrategy {
    pub fn validate(&self) -> Result<()> {
        require!(self.amount_in > 0, FlashLoanError::InvalidStrategyData);
        require!(self.min_amount_out > 0, FlashLoanError::InvalidStrategyData);
        require!(self.dex_a != Pubkey::default(), FlashLoanError::InvalidStrategyData);
        require!(self.dex_b != Pubkey::default(), FlashLoanError::InvalidStrategyData);
        require!(self.dex_a != self.dex_b, FlashLoanError::InvalidStrategyData);

        Ok(())
    }

    pub fn estimate_profit(&self, current_price_a: u64, current_price_b: u64) -> Result<u64> {
        // Simple arbitrage profit calculation
        // In practice, this would be more complex with actual DEX pricing
        let amount_out_a = (self.amount_in as u128 * current_price_a as u128) / 1_000_000;
        let final_amount = (amount_out_a * current_price_b as u128) / 1_000_000;

        let profit = final_amount.saturating_sub(self.amount_in as u128);
        Ok(profit as u64)
    }
}

impl LiquidationStrategy {
    pub fn validate(&self) -> Result<()> {
        require!(self.liquidation_amount > 0, FlashLoanError::InvalidStrategyData);
        require!(self.min_collateral_out > 0, FlashLoanError::InvalidStrategyData);
        require!(self.protocol != Pubkey::default(), FlashLoanError::InvalidStrategyData);
        require!(self.borrower != Pubkey::default(), FlashLoanError::InvalidStrategyData);

        Ok(())
    }

    pub fn calculate_liquidation_bonus(&self, collateral_value: u64, debt_value: u64) -> Result<u64> {
        // Calculate liquidation bonus (typically 5-10% of collateral value)
        if debt_value >= collateral_value {
            let bonus_percentage = 800; // 8% bonus
            let bonus = (collateral_value as u128 * bonus_percentage as u128) / 10000;
            Ok(bonus as u64)
        } else {
            Ok(0)
        }
    }
}

impl YieldFarmingStrategy {
    pub fn validate(&self) -> Result<()> {
        require!(self.amount_a > 0 || self.amount_b > 0, FlashLoanError::InvalidStrategyData);
        require!(self.farm_protocol != Pubkey::default(), FlashLoanError::InvalidStrategyData);
        require!(self.min_reward_amount > 0, FlashLoanError::InvalidStrategyData);

        Ok(())
    }

    pub fn estimate_apr(&self, reward_rate: u64, total_staked: u64) -> Result<u64> {
        if total_staked == 0 {
            return Ok(0);
        }

        let total_position = self.amount_a + self.amount_b;
        let share = (total_position as u128 * 100) / total_staked as u128;
        let estimated_rewards = (reward_rate as u128 * share as u128) / 100;

        Ok(estimated_rewards as u64)
    }
}

impl StrategyResult {
    pub fn new_success(profit_loss: i64, gas_used: u64) -> Self {
        Self {
            success: true,
            profit_loss,
            gas_used,
            execution_time: Clock::get().unwrap().unix_timestamp,
            error_code: None,
            output_data: vec![],
        }
    }

    pub fn new_failure(error_code: u32, gas_used: u64) -> Self {
        Self {
            success: false,
            profit_loss: 0,
            gas_used,
            execution_time: Clock::get().unwrap().unix_timestamp,
            error_code: Some(error_code),
            output_data: vec![],
        }
    }

    pub fn is_profitable(&self, min_profit: u64) -> bool {
        self.success && self.profit_loss >= min_profit as i64
    }
}

/// Execute a strategy based on its type
pub fn execute_strategy(
    context: &StrategyContext,
    strategy_type: StrategyType,
    strategy_data: Vec<u8>,
) -> Result<StrategyResult> {
    match strategy_type {
        StrategyType::Arbitrage => execute_arbitrage_strategy(context, strategy_data),
        StrategyType::Liquidation => execute_liquidation_strategy(context, strategy_data),
        StrategyType::YieldFarming => execute_yield_farming_strategy(context, strategy_data),
        StrategyType::CollateralSwap => execute_collateral_swap_strategy(context, strategy_data),
        StrategyType::DebtRefinancing => execute_debt_refinancing_strategy(context, strategy_data),
        StrategyType::Custom => execute_custom_strategy(context, strategy_data),
    }
}

/// Execute arbitrage strategy
fn execute_arbitrage_strategy(
    _context: &StrategyContext,
    strategy_data: Vec<u8>,
) -> Result<StrategyResult> {
    // Deserialize strategy data
    let strategy: ArbitrageStrategy = AnchorDeserialize::deserialize(&mut &strategy_data[..])
        .map_err(|_| FlashLoanError::InvalidStrategyData)?;

    strategy.validate()?;

    // Simulate arbitrage execution
    // In practice, this would execute swaps on DEXes
    let profit = strategy.estimate_profit(1000000, 1010000)?; // Mock prices

    if profit >= strategy.min_amount_out {
        Ok(StrategyResult::new_success(profit as i64, 50000))
    } else {
        Ok(StrategyResult::new_failure(1, 25000)) // Insufficient profit
    }
}

/// Execute liquidation strategy
fn execute_liquidation_strategy(
    _context: &StrategyContext,
    strategy_data: Vec<u8>,
) -> Result<StrategyResult> {
    let strategy: LiquidationStrategy = AnchorDeserialize::deserialize(&mut &strategy_data[..])
        .map_err(|_| FlashLoanError::InvalidStrategyData)?;

    strategy.validate()?;

    // Simulate liquidation execution
    let bonus = strategy.calculate_liquidation_bonus(1000000, 950000)?; // Mock values

    if bonus >= strategy.min_collateral_out {
        Ok(StrategyResult::new_success(bonus as i64, 75000))
    } else {
        Ok(StrategyResult::new_failure(2, 35000)) // Insufficient bonus
    }
}

/// Execute yield farming strategy
fn execute_yield_farming_strategy(
    _context: &StrategyContext,
    strategy_data: Vec<u8>,
) -> Result<StrategyResult> {
    let strategy: YieldFarmingStrategy = AnchorDeserialize::deserialize(&mut &strategy_data[..])
        .map_err(|_| FlashLoanError::InvalidStrategyData)?;

    strategy.validate()?;

    // Simulate yield farming execution
    let estimated_apr = strategy.estimate_apr(1000, 1000000)?; // Mock values

    if estimated_apr >= strategy.min_reward_amount {
        Ok(StrategyResult::new_success(estimated_apr as i64, 60000))
    } else {
        Ok(StrategyResult::new_failure(3, 30000)) // Insufficient rewards
    }
}

/// Execute collateral swap strategy
fn execute_collateral_swap_strategy(
    _context: &StrategyContext,
    _strategy_data: Vec<u8>,
) -> Result<StrategyResult> {
    // Placeholder for collateral swap strategy
    Ok(StrategyResult::new_success(50000, 55000))
}

/// Execute debt refinancing strategy
fn execute_debt_refinancing_strategy(
    _context: &StrategyContext,
    _strategy_data: Vec<u8>,
) -> Result<StrategyResult> {
    // Placeholder for debt refinancing strategy
    Ok(StrategyResult::new_success(25000, 45000))
}

/// Execute custom strategy
fn execute_custom_strategy(
    _context: &StrategyContext,
    _strategy_data: Vec<u8>,
) -> Result<StrategyResult> {
    // Placeholder for custom strategy execution
    Ok(StrategyResult::new_success(100000, 80000))
}
