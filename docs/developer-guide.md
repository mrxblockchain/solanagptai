# Developer Guide

## Architecture Overview

### Smart Contracts
- **Mineable Token**: Custom SPL token with mining and staking capabilities
- **Flash Loan Integration**: Multi-protocol flash loan execution
- **Raydium Integration**: DEX operations and liquidity management

### Frontend Architecture
- **Next.js 14**: React framework with App Router
- **TypeScript**: Type-safe development
- **Tailwind CSS**: Utility-first styling
- **Custom Hooks**: Reusable state management

## Development Setup

### Prerequisites
- Node.js 18+
- Rust 1.70+
- Solana CLI 1.18+
- Anchor CLI 0.30+

### Local Development
1. Clone repository
2. Install dependencies: `npm install`
3. Start local validator: `solana-test-validator`
4. Deploy programs: `anchor deploy`
5. Start frontend: `npm run dev`

## Testing

### Unit Tests
```bash
# Smart contract tests
anchor test

# Frontend tests
npm test