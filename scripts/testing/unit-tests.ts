#!/usr/bin/env ts-node

import { exec } from 'child_process';
import { promisify } from 'util';

const execAsync = promisify(exec);

async function runUnitTests() {
    console.log('🧪 Running Unit Tests...');

    const testSuites = [
        { name: 'Mineable Token', command: 'anchor test --skip-local-validator' },
        { name: 'Flash Loan Integration', command: 'cd programs/flash-loan-integration && cargo test' },
        { name: 'Raydium Integration', command: 'cd programs/raydium-integration && cargo test' },
        { name: 'Frontend Utils', command: 'cd app && npm test' },
    ];

    for (const suite of testSuites) {
        console.log(`\n📋 Running ${suite.name} tests...`);
        
        try {
            const { stdout, stderr } = await execAsync(suite.command);
            console.log(stdout);
            if (stderr) {
                console.error(stderr);
            }
            console.log(`✅ ${suite.name} tests passed!`);
        } catch (error) {
            console.error(`❌ ${suite.name} tests failed:`, error);
            process.exit(1);
        }
    }

    console.log('\n🎉 All unit tests passed!');
}

runUnitTests().catch(console.error);