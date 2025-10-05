#!/bin/bash
# scripts/monitor.sh

echo "📊 Monitoring Solana Personal DeFi Services"

# Function to check service health
check_service() {
    local service_name=$1
    local url=$2
    
    if curl -s --head --fail "$url" > /dev/null 2>&1; then
        echo "✅ $service_name: Healthy"
        return 0
    else
        echo "❌ $service_name: Unhealthy"
        return 1
    fi
}

# Check all services
echo "🔍 Checking service health..."

# Frontend
check_service "Frontend" "http://localhost:3000"

# Solana RPC
check_service "Solana RPC" "http://localhost:8899"

# Redis
check_service "Redis" "http://localhost:6379/ping"

# PostgreSQL
check_service "PostgreSQL" "postgresql://defi_user:defi_password@localhost:5432/solana_defi"

# Show resource usage
echo ""
echo "💻 Resource Usage:"
echo "CPU: $(docker stats --no-stream --format "table {{.Container}}\t{{.CPUPerc}}\t{{.MemUsage}}" | tail -n +2)"
echo "Memory: $(docker stats --no-stream --format "table {{.Container}}\t{{.MemUsage}}" | tail -n +2)"

# Show logs for errors
echo ""
echo "📋 Recent Errors:"
docker-compose logs --tail=10 | grep -i "error\|failed" | tail -n 5