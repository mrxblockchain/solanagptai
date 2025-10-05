#!/usr/bin/env ts-node

import { Connection, PublicKey, Keypair } from '@solana/web3.js';
import { Wallet } from '@project-serum/anchor';
import { getRaydiumPools, executeRaydiumTrade } from '../utils/raydium';
import { sleep } from '../utils/helpers';

interface TradingConfig {
    max_trade_size: number;
    min_profit_threshold: number; // Percentage
    max_slippage: number; // Percentage
    trading_pairs: string[];
    cooldown_period: number; // Minutes
}

class RaydiumTrader {
    private connection: Connection;
    private wallet: Wallet;
    private config: TradingConfig;
    private isRunning: boolean = false;
    private lastTradeTime: { [pair: string]: number } = {};

    constructor(rpcUrl: string, keypairPath: string, config: TradingConfig) {
        this.connection = new Connection(rpcUrl, 'confirmed');
        const keypair = Keypair.fromSecretKey(
            Uint8Array.from(JSON.parse(require('fs').readFileSync(keypairPath)))
        );
        this.wallet = new Wallet(keypair);
        this.config = config;
    }

    async start() {
        console.log('🚀 Starting Raydium Trader...');
        this.isRunning = true;

        while (this.isRunning) {
            try {
                await this.scanAndTrade();
                await sleep(60000); // Check every minute
            } catch (error) {
                console.error('❌ Error in trading loop:', error);
                await sleep(5 * 60 * 1000); // Wait 5 minutes on error
            }
        }
    }

    stop() {
        console.log('🛑 Stopping Raydium Trader...');
        this.isRunning = false;
    }

    private async scanAndTrade() {
        console.log('🔍 Scanning for trading opportunities...');

        const pools = await getRaydiumPools(this.connection);
        
        for (const pair of this.config.trading_pairs) {
            const [tokenA, tokenB] = pair.split('/');
            const pool = pools.find(p => 
                (p.tokenA.symbol === tokenA && p.tokenB.symbol === tokenB) ||
                (p.tokenA.symbol === tokenB && p.tokenB.symbol === tokenA)
            );

            if (!pool) {
                console.log(`⚠️ Pool not found for pair: ${pair}`);
                continue;
            }

            await this.checkAndExecuteTrade(pool, pair);
        }
    }

    private async checkAndExecuteTrade(pool: any, pair: string) {
        // Check cooldown
        const lastTrade = this.lastTradeTime[pair] || 0;
        const timeSinceLastTrade = Date.now() - lastTrade;
        
        if (timeSinceLastTrade < this.config.cooldown_period * 60 * 1000) {
            return; // Still in cooldown
        }

        // Analyze pool for opportunities
        const opportunity = await this.analyzePool(pool);
        
        if (opportunity.profitPercentage >= this.config.min_profit_threshold) {
            console.log(`🎯 Trading opportunity found for ${pair}: ${opportunity.profitPercentage.toFixed(2)}% profit`);
            
            try {
                await this.executeTrade(pool, opportunity);
                this.lastTradeTime[pair] = Date.now();
            } catch (error) {
                console.error(`❌ Trade execution failed for ${pair}:`, error);
            }
        }
    }

    private async analyzePool(pool: any) {
        // Analyze pool for arbitrage or other opportunities
        // This is simplified - actual implementation would analyze price action, volume, etc.
        
        const mockOpportunity = {
            direction: 'buy', // or 'sell'
            amount: this.config.max_trade_size * 0.5, // Trade 50% of max size
            expectedPrice: 1.0,
            profitPercentage: 0.5, // 0.5% profit
        };

        return mockOpportunity;
    }

    private async executeTrade(pool: any, opportunity: any) {
        const result = await executeRaydiumTrade(
            this.connection,
            this.wallet,
            pool,
            opportunity.direction === 'buy' ? pool.tokenA : pool.tokenB,
            opportunity.direction === 'buy' ? pool.tokenB : pool.tokenA,
            opportunity.amount,
            this.config.max_slippage
        );

        console.log(`✅ Trade executed: ${opportunity.direction} ${opportunity.amount} tokens`);
        console.log(`Transaction: ${result.signature}`);
    }
}

// Default configuration
const defaultConfig: TradingConfig = {
    max_trade_size: 1000, // SOL
    min_profit_threshold: 0.5, // 0.5%
    max_slippage: 1, // 1%
    trading_pairs: ['SOL/USDC', 'RAY/USDC', 'MINE/USDC'],
    cooldown_period: 5, // 5 minutes
};

// Usage
const trader = new RaydiumTrader(
    'https://api.mainnet-beta.solana.com',
    '/path/to/your/keypair.json',
    defaultConfig
);

// Handle graceful shutdown
process.on('SIGINT', () => {
    trader.stop();
    process.exit(0);
});

process.on('SIGTERM', () => {
    trader.stop();
    process.exit(0);
});

trader.start().catch(console.error);