#!/bin/bash

set -e

echo "🚀 Setting up MRX DeFi System"

# Check if Docker is installed
if ! command -v docker &> /dev/null; then
    echo "❌ Docker is not installed. Please install Docker first."
    exit 1
fi

# Check if Docker Compose is installed
if ! command -v docker-compose &> /dev/null; then
    echo "❌ Docker Compose is not installed. Please install Docker Compose first."
    exit 1
fi

# Create necessary directories
echo "📁 Creating directories..."
mkdir -p logs
mkdir -p config/environments
mkdir -p config/security
mkdir -p backups/encrypted

# Generate environment files
echo "📝 Generating environment files..."

# Development environment
cat > config/environments/development.env << EOF
# Development Environment
NODE_ENV=development
NEXT_PUBLIC_NETWORK=devnet
NEXT_PUBLIC_RPC_URL=http://solana-validator:8899
NEXT_PUBLIC_PRIVATE_TOKEN_PROGRAM_ID=devnet_program_id
NEXT_PUBLIC_FLASH_LOAN_VAULT_PROGRAM_ID=devnet_program_id
NEXT_PUBLIC_LIQUIDITY_MANAGER_PROGRAM_ID=devnet_program_id

# Security
PRIVATE_KEY_ENCRYPTION_KEY=$(openssl rand -hex 32)
MASTER_WALLET_PRIVATE_KEY=$(solana-keygen new --no-bip39-passphrase --silent)
ACCESS_CONTROL_ENABLED=true
MAX_LOGIN_ATTEMPTS=3
SESSION_TIMEOUT=3600

# Flash Loan Configuration
MAX_FLASH_LOAN_AMOUNT=10000
FLASH_LOAN_FEE_PERCENTAGE=0.1
FLASH_LOAN_COOLDOWN=300

# Mining Configuration
MINING_REWARD_BASE=1000
MINING_DIFFICULTY=1000000
MINING_COOLDOWN=86400

# Liquidity Configuration
DEFAULT_POOL_FEE=0.3
MINIMUM_LIQUIDITY=100
EOF

# Production environment
cat > config/environments/production.env << EOF
# Production Environment
NODE_ENV=production
NEXT_PUBLIC_NETWORK=mainnet-beta
NEXT_PUBLIC_RPC_URL=https://api.mainnet-beta.solana.com
NEXT_PUBLIC_PRIVATE_TOKEN_PROGRAM_ID=mainnet_program_id
NEXT_PUBLIC_FLASH_LOAN_VAULT_PROGRAM_ID=mainnet_program_id
NEXT_PUBLIC_LIQUIDITY_MANAGER_PROGRAM_ID=mainnet_program_id

# Security
PRIVATE_KEY_ENCRYPTION_KEY=$(openssl rand -hex 32)
MASTER_WALLET_PRIVATE_KEY=$(solana-keygen new --no-bip39-passphrase --silent)
ACCESS_CONTROL_ENABLED=true
MAX_LOGIN_ATTEMPTS=3
SESSION_TIMEOUT=3600
ENCRYPT_ALL_DATA=true

# Flash Loan Configuration
MAX_FLASH_LOAN_AMOUNT=1000000
FLASH_LOAN_FEE_PERCENTAGE=0.1
FLASH_LOAN_COOLDOWN=300

# Mining Configuration
MINING_REWARD_BASE=1000
MINING_DIFFICULTY=1000000
MINING_COOLDOWN=86400

# Liquidity Configuration
DEFAULT_POOL_FEE=0.3
MINIMUM_LIQUIDITY=100
EOF

# Generate security keys
echo "🔐 Generating security keys..."
mkdir -p config/security
openssl genrsa -out config/security/master-key.pem 2048
openssl rsa -in config/security/master-key.pem -pubout -out config/security/master-key.pub

# Create access control list
echo "📋 Creating access control list..."
cat > config/security/access-list.json << EOF
{
  "allowed_wallets": [],
  "banned_wallets": [],
  "admin_wallets": ["$(solana-keygen pubkey config/security/master-key.pub)"],
  "created_at": "$(date -Iseconds)"
}
EOF

# Build and start services
echo "🏗️ Building and starting services..."
docker-compose up --build -d

# Wait for services to be ready
echo "⏳ Waiting for services to be ready..."
sleep 10

# Show status
echo "✅ Setup complete!"
echo ""
echo "🌐 Application is available at: http://localhost:3000"
echo "🔗 Solana RPC: http://localhost:8899"
echo "📊 Redis: http://localhost:6379"
echo ""
echo "📋 Useful commands:"
echo "  View logs: docker-compose logs -f"
echo "  Stop services: docker-compose down"
echo "  Restart services: docker-compose restart"
echo "  Access container: docker-compose exec app bash"
echo ""
echo "🔐 Security files generated:"
echo "  Master key: config/security/master-key.pem"
echo "  Access list: config/security/access-list.json"
echo "  Environment files: config/environments/"