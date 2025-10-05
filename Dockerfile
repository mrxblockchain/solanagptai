# Multi-stage build for production
FROM node:18-alpine AS frontend-builder

# Install dependencies for frontend
WORKDIR /app/frontend
COPY app/package*.json ./
RUN npm ci --only=production

# Copy frontend source and build
COPY app/ ./
RUN npm run build

# Rust stage for building smart contracts
FROM rust:1.70-slim AS contract-builder

# Install system dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Install Solana CLI
RUN sh -c "$(curl -sSfL https://release.solana.com/stable/install)" && \
    mv /root/.local/share/solana/install/active_release/bin/solana /usr/local/bin && \
    mv /root/.local/share/solana/install/active_release/bin/solana-keygen /usr/local/bin

# Install Anchor CLI
RUN cargo install --git https://github.com/coral-xyz/anchor --tag v0.30.1 anchor-cli --locked

# Copy contract source and build
WORKDIR /app
COPY programs/ ./programs
COPY Anchor.toml ./
COPY Cargo.toml ./

# Build all programs
RUN anchor build

# Production stage
FROM node:18-alpine AS production

# Install system dependencies
RUN apk add --no-cache \
    bash \
    curl \
    && rm -rf /var/cache/apk/*

# Install Solana CLI for runtime
RUN sh -c "$(curl -sSfL https://release.solana.com/stable/install)" && \
    mv /root/.local/share/solana/install/active_release/bin/solana /usr/local/bin && \
    mv /root/.local/share/solana/install/active_release/bin/solana-keygen /usr/local/bin

# Create app directory
WORKDIR /app

# Copy built artifacts
COPY --from=contract-builder /app/target/deploy ./target/deploy
COPY --from=frontend-builder /app/frontend/.next/standalone ./
COPY --from=frontend-builder /app/frontend/.next/static ./.next/static
COPY --from=frontend-builder /app/frontend/public ./public

# Copy scripts and config
COPY scripts/ ./scripts
COPY config/ ./config

# Create non-root user
RUN addgroup -g 1001 -S nodejs && \
    adduser -S nextjs -u 1001

# Set permissions
RUN chown -R nextjs:nodejs /app
USER nextjs

EXPOSE 3000

ENV NODE_ENV=production
ENV PORT=3000
ENV HOSTNAME="0.0.0.0"

CMD ["node", "server.js"]