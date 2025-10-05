#!/bin/bash

set -e

echo "🚀 Deploying All Programs to Solana Network"

# Check if network is provided
if [ -z "$1" ]; then
    echo "❌ Please provide network (devnet/testnet/mainnet-beta)"
    exit 1
fi

NETWORK=$1
echo "📍 Deploying to network: $NETWORK"

# Set Solana config to target network
solana config set --url https://api.$NETWORK.solana.com

# Check if wallet keypair exists
if [ ! -f "$HOME/.config/solana/id.json" ]; then
    echo "❌ Wallet keypair not found at $HOME/.config/solana/id.json"
    exit 1
fi

# Function to deploy a program
deploy_program() {
    local program_dir=$1
    local program_name=$2
    
    echo "📦 Building $program_name..."
    cd $program_dir
    
    # Build the program
    anchor build
    
    # Get program keypair
    local program_keypair=$(solana-keygen pubkey target/deploy/$program_name-keypair.json)
    
    echo "🔑 Program ID: $program_keypair"
    
    # Deploy the program
    echo "🚀 Deploying $program_name..."
    solana program deploy target/deploy/$program_name.so --program-id $program_keypair
    
    echo "✅ $program_name deployed successfully!"
    cd ../..
}

# Deploy all programs
deploy_program "programs/mineable-token" "mineable_token"
deploy_program "programs/flash-loan-integration" "flash_loan_integration"
deploy_program "programs/raydium-integration" "raydium_integration"

echo "🎉 All programs deployed successfully!"
echo "📋 Program IDs:"
echo "   Mineable Token: $(solana-keygen pubkey programs/mineable-token/target/deploy/mineable_token-keypair.json)"
echo "   Flash Loan: $(solana-keygen pubkey programs/flash-loan-integration/target/deploy/flash_loan_integration-keypair.json)"
echo "   Raydium: $(solana-keygen pubkey programs/raydium-integration/target/deploy/raydium_integration-keypair.json)"

# Create .env file with program IDs
cat > .env << EOF
NEXT_PUBLIC_MINEABLE_TOKEN_PROGRAM_ID=$(solana-keygen pubkey programs/mineable-token/target/deploy/mineable_token-keypair.json)
NEXT_PUBLIC_FLASH_LOAN_PROGRAM_ID=$(solana-keygen pubkey programs/flash-loan-integration/target/deploy/flash_loan_integration-keypair.json)
NEXT_PUBLIC_RAYDIUM_PROGRAM_ID=$(solana-keygen pubkey programs/raydium-integration/target/deploy/raydium_integration-keypair.json)
EOF

echo "📝 Environment file created: .env"