#!/bin/bash
# scripts/docker-setup.sh

echo "🚀 Setting up Solana Personal DeFi with Docker"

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
mkdir -p config/networks

# Generate environment files
echo "📝 Generating environment files..."

cat > config/environments/development.env << EOF
# Development Environment
NODE_ENV=development
NEXT_PUBLIC_NETWORK=devnet
NEXT_PUBLIC_RPC_URL=http://solana-validator:8899
NEXT_PUBLIC_MINEABLE_TOKEN_PROGRAM_ID=devnet_program_id
NEXT_PUBLIC_FLASH_LOAN_PROGRAM_ID=devnet_program_id
NEXT_PUBLIC_RAYDIUM_PROGRAM_ID=devnet_program_id

# Database (if using PostgreSQL)
DATABASE_URL=postgresql://defi_user:defi_password@postgres:5432/solana_defi

# Redis (if using)
REDIS_URL=redis://redis:6379
EOF

cat > config/environments/production.env << EOF
# Production Environment
NODE_ENV=production
NEXT_PUBLIC_NETWORK=mainnet-beta
NEXT_PUBLIC_RPC_URL=https://api.mainnet-beta.solana.com
NEXT_PUBLIC_MINEABLE_TOKEN_PROGRAM_ID=mainnet_program_id
NEXT_PUBLIC_FLASH_LOAN_PROGRAM_ID=mainnet_program_id
NEXT_PUBLIC_RAYDIUM_PROGRAM_ID=mainnet_program_id

# Database
DATABASE_URL=postgresql://defi_user:defi_password@postgres:5432/solana_defi

# Redis
REDIS_URL=redis://redis:6379
EOF

# Build and start services
echo "🏗️ Building and starting services..."
docker-compose up --build -d

# Wait for services to be ready
echo "⏳ Waiting for services to be ready..."
sleep 10

# Install dependencies and build smart contracts
echo "📦 Installing dependencies..."
docker-compose exec app npm install
docker-compose exec app anchor build

# Show status
echo "✅ Setup complete!"
echo ""
echo "🌐 Application is available at: http://localhost:3000"
echo "🔗 Solana RPC: http://localhost:8899"
echo "📊 Redis: http://localhost:6379"
echo "🗄 PostgreSQL: localhost:5432"
echo ""
echo "📋 Useful commands:"
echo "  View logs: docker-compose logs -f"
echo "  Stop services: docker-compose down"
echo "  Restart services: docker-compose restart"
echo "  Access container: docker-compose exec app bash"