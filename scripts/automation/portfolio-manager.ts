#!/usr/bin/env ts-node

import { Connection, PublicKey, Keypair } from '@solana/web3.js';
import { Program, AnchorProvider, Wallet } from '@project-serum/anchor';
import { getPortfolioData, executeRebalance } from '../utils/portfolio';
import { sleep } from '../utils/helpers';

interface PortfolioConfig {
    rebalance_threshold: number; // Percentage
    min_rebalance_interval: number; // Minutes
    target_allocations: {
        [key: string]: number; // Token symbol to target percentage
    };
}

class PortfolioManager {
    private connection: Connection;
    private wallet: Wallet;
    private provider: AnchorProvider;
    private config: PortfolioConfig;
    private isRunning: boolean = false;

    constructor(rpcUrl: string, keypairPath: string, config: PortfolioConfig) {
        this.connection = new Connection(rpcUrl, 'confirmed');
        const keypair = Keypair.fromSecretKey(
            Uint8Array.from(JSON.parse(require('fs').readFileSync(keypairPath)))
        );
        this.wallet = new Wallet(keypair);
        this.provider = new AnchorProvider(this.connection, this.wallet, {});
        this.config = config;
    }

    async start() {
        console.log('🚀 Starting Portfolio Manager...');
        this.isRunning = true;

        while (this.isRunning) {
            try {
                await this.checkAndRebalance();
                await sleep(this.config.min_rebalance_interval * 60 * 1000);
            } catch (error) {
                console.error('❌ Error in portfolio management:', error);
                await sleep(5 * 60 * 1000); // Wait 5 minutes on error
            }
        }
    }

    stop() {
        console.log('🛑 Stopping Portfolio Manager...');
        this.isRunning = false;
    }

    private async checkAndRebalance() {
        console.log('🔍 Checking portfolio balance...');

        const portfolio = await getPortfolioData(this.connection, this.wallet.publicKey);
        const needsRebalance = this.needsRebalancing(portfolio);

        if (needsRebalance) {
            console.log('⚖️ Portfolio needs rebalancing...');
            await this.executeRebalance(portfolio);
        } else {
            console.log('✅ Portfolio is balanced');
        }
    }

    private needsRebalancing(portfolio: any): boolean {
        // Check if any asset deviates from target allocation by more than threshold
        for (const [symbol, currentAllocation] of Object.entries(portfolio.allocations)) {
            const targetAllocation = this.config.target_allocations[symbol] || 0;
            const deviation = Math.abs(currentAllocation - targetAllocation);
            
            if (deviation > this.config.rebalance_threshold) {
                return true;
            }
        }
        return false;
    }

    private async executeRebalance(portfolio: any) {
        try {
            const result = await executeRebalance(
                this.connection,
                this.wallet,
                portfolio,
                this.config.target_allocations
            );
            
            console.log('✅ Portfolio rebalanced successfully');
            console.log('Trades executed:', result.trades);
        } catch (error) {
            console.error('❌ Rebalancing failed:', error);
        }
    }
}

// Default configuration
const defaultConfig: PortfolioConfig = {
    rebalance_threshold: 5, // 5%
    min_rebalance_interval: 60, // 1 hour
    target_allocations: {
        'SOL': 40,
        'USDC': 30,
        'MINE': 20,
        'RAY': 10,
    },
};

// Usage
const manager = new PortfolioManager(
    'https://api.mainnet-beta.solana.com',
    '/path/to/your/keypair.json',
    defaultConfig
);

// Handle graceful shutdown
process.on('SIGINT', () => {
    manager.stop();
    process.exit(0);
});

process.on('SIGTERM', () => {
    manager.stop();
    process.exit(0);
});

manager.start().catch(console.error);