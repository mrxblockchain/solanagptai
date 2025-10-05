export interface WalletState {
  connected: boolean;
  publicKey: string | null;
}

export interface MiningStats {
  totalMined: number;
  miningCount: number;
  lastMined: Date | null;
  cooldownRemaining: number;
  difficulty: number;
}

export interface FlashLoanStats {
  totalLoans: number;
  totalVolume: number;
  successRate: number;
  averageProfit: number;
}

export interface Asset {
  id: string;
  symbol: string;
  name: string;
  balance: number;
  value: number;
  price: number;
  change24h: number;
  color: string;
}

export interface Transaction {
  id: string;
  type: 'mining' | 'flash_loan' | 'swap' | 'stake' | 'unstake';
  amount: string;
  value: number;
  timestamp: Date;
  status: 'completed' | 'pending' | 'failed';
  details: string;
}