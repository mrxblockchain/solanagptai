#!/bin/bash
# scripts/backup.sh

BACKUP_DIR="./backups"
DATE=$(date +%Y%m%d_%H%M%S)

echo "💾 Creating backup..."

# Create backup directory
mkdir -p $BACKUP_DIR

# Backup database
echo "🗄 Backing up PostgreSQL..."
docker-compose exec postgres pg_dump -U defi_user solana_defi > $BACKUP_DIR/postgres_backup_$DATE.sql

# Backup Redis
echo "🔴 Backing up Redis..."
docker-compose exec redis redis-cli --rdb $BACKUP_DIR/redis_backup_$DATE.rdb

# Backup configuration files
echo "⚙️ Backing up configuration..."
cp -r config $BACKUP_DIR/config_backup_$DATE
cp -r scripts $BACKUP_DIR/scripts_backup_$DATE

# Backup smart contracts
echo "📦 Backing up smart contracts..."
cp -r target/deploy $BACKUP_DIR/contracts_backup_$DATE

# Compress backup
echo "🗜️ Compressing backup..."
tar -czf $BACKUP_DIR/backup_$DATE.tar.gz \
    $BACKUP_DIR/postgres_backup_$DATE.sql \
    $BACKUP_DIR/redis_backup_$DATE.rdb \
    $BACKUP_DIR/config_backup_$DATE \
    $BACKUP_DIR/scripts_backup_$DATE \
    $BACKUP_DIR/contracts_backup_$DATE

# Clean up temporary files
rm -rf $BACKUP_DIR/postgres_backup_$DATE.sql \
       $BACKUP_DIR/redis_backup_$DATE.rdb \
       $BACKUP_DIR/config_backup_$DATE \
       $BACKUP_DIR/scripts_backup_$DATE \
       $BACKUP_DIR/contracts_backup_$DATE

echo "✅ Backup created: $BACKUP_DIR/backup_$DATE.tar.gz"