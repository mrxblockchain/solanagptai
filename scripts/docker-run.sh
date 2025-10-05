#!/bin/bash
# scripts/docker-run.sh

# Parse command line arguments
NETWORK=${1:-devnet}
COMMAND=${2:-dev}

echo "🚀 Running Solana Personal DeFi on $NETWORK with command: $COMMAND"

# Set environment file
ENV_FILE="config/environments/${NETWORK}.env"

if [ ! -f "$ENV_FILE" ]; then
    echo "❌ Environment file not found: $ENV_FILE"
    exit 1
fi

# Run based on command
case $COMMAND in
    "dev")
        echo "🛠️ Starting development environment..."
        docker-compose --env-file $ENV_FILE -f docker-compose.dev.yml up --build
        ;;
    "build")
        echo "🏗️ Building for production..."
        docker-compose --env-file $ENV_FILE build
        ;;
    "start")
        echo "🚀 Starting production services..."
        docker-compose --env-file $ENV_FILE up -d
        ;;
    "stop")
        echo "🛑 Stopping services..."
        docker-compose --env-file $ENV_FILE down
        ;;
    "logs")
        echo "📋 Showing logs..."
        docker-compose --env-file $ENV_FILE logs -f
        ;;
    "test")
        echo "🧪 Running tests..."
        docker-compose --env-file $ENV_FILE exec app npm test
        ;;
    "deploy")
        echo "🚀 Deploying smart contracts..."
        docker-compose --env-file $ENV_FILE exec app anchor deploy --provider.cluster $NETWORK
        ;;
    *)
        echo "❌ Unknown command: $COMMAND"
        echo "Available commands: dev, build, start, stop, logs, test, deploy"
        exit 1
        ;;
esac