#!/bin/bash
# scripts/docker-dev.sh

echo "🚀 Starting Solana Personal DeFi Development Environment"

# Function to cleanup on exit
cleanup() {
    echo "🛑 Stopping services..."
    docker-compose down
    exit 0
}

# Set up signal handlers
trap cleanup SIGINT SIGTERM

# Start services in development mode
echo "🏗️ Building and starting development services..."
docker-compose -f docker-compose.dev.yml up --build -d

# Wait for services to be ready
echo "⏳ Waiting for services to be ready..."
sleep 5

# Show logs
echo "📋 Showing logs (Press Ctrl+C to stop)..."
docker-compose -f docker-compose.dev.yml logs -f

# Keep script running
while true; do
    sleep 1
done