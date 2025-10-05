#!/bin/bash

set -e

echo "🔄 Upgrading Programs on Solana Network"

# Check if network is provided
if [ -z "$1" ]; then
    echo "❌ Please provide network (devnet/testnet/mainnet-beta)"
    exit 1
fi

NETWORK=$1
echo "📍 Upgrading on network: $NETWORK"

# Set Solana config to target network
solana config set --url https://api.$NETWORK.solana.com

# Check if wallet keypair exists
if [ ! -f "$HOME/.config/solana/id.json" ]; then
    echo "❌ Wallet keypair not found at $HOME/.config/solana/id.json"
    exit 1
fi

# Function to upgrade a program
upgrade_program() {
    local program_dir=$1
    local program_name=$2
    
    echo "🔄 Upgrading $program_name..."
    cd $program_dir
    
    # Build program
    anchor build
    
    # Get program keypair
    local program_keypair=$(solana-keygen pubkey target/deploy/$program_name-keypair.json)
    
    # Upgrade program
    solana program deploy --program-id $program_keypair target/deploy/$program_name.so --upgrade-authority $(solana-keygen pubkey $HOME/.config/solana/id.json)
    
    echo "✅ $program_name upgraded successfully!"
    cd ../..
}

# Upgrade all programs
upgrade_program "programs/mineable-token" "mineable_token"
upgrade_program "programs/flash-loan-integration" "flash_loan_integration"
upgrade_program "programs/raydium-integration" "raydium_integration"

echo "🎉 All programs upgraded successfully!"