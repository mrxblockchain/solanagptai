import { useState, useEffect, useCallback } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { PublicKey, LAMPORTS_PER_SOL } from '@solana/web3.js';
import { useSolana } from './useSolana';

interface Asset {
  id: string;
  symbol: string;
  name: string;
  balance: number;
  value: number;
  price: number;
  change24h: number;
  color: string;
}

interface Transaction {
  id: string;
  type: 'mining' | 'flash_loan' | 'swap' | 'stake' | 'unstake';
  amount: string;
  value: number;
  timestamp: Date;
  status: 'completed' | 'pending' | 'failed';
  details: string;
}

export const usePortfolio = () => {
  const { connection, publicKey } = useSolana();
  const [assets, setAssets] = useState<Asset[]>([]);
  const [transactions, setTransactions] = useState<Transaction[]>([]);
  const [totalValue, setTotalValue] = useState(0);
  const [isLoading, setIsLoading] = useState(false);

  const fetchPortfolioData = useCallback(async () => {
    if (!publicKey) return;

    setIsLoading(true);
    try {
      // Mock data - replace with actual blockchain queries
      const mockAssets: Asset[] = [
        {
          id: 'sol',
          symbol: 'SOL',
          name: 'Solana',
          balance: 10.5,
          value: 1575,
          price: 150,
          change24h: 2.5,
          color: '#00D4AA',
        },
        {
          id: 'usdc',
          symbol: 'USDC',
          name: 'USD Coin',
          balance: 2500,
          value: 2500,
          price: 1,
          change24h: 0,
          color: '#2775CA',
        },
        {
          id: 'mine',
          symbol: 'MINE',
          name: 'Mineable Token',
          balance: 12500,
          value: 625,
          price: 0.05,
          change24h: 5.8,
          color: '#FFD700',
        },
      ];

      setAssets(mockAssets);
      setTotalValue(mockAssets.reduce((sum, asset) => sum + asset.value, 0));
    } catch (error) {
      console.error('Error fetching portfolio data:', error);
    } finally {
      setIsLoading(false);
    }
  }, [publicKey, connection]);

  const fetchTransactions = useCallback(async () => {
    if (!publicKey) return;

    try {
      // Mock transaction data
      const mockTransactions: Transaction[] = [
        {
          id: '1',
          type: 'mining',
          amount: '1,000 MINE',
          value: 50,
          timestamp: new Date(Date.now() - 3600000),
          status: 'completed',
          details: 'Mining reward',
        },
        {
          id: '2',
          type: 'flash_loan',
          amount: '10,000 SOL',
          value: 1500000,
          timestamp: new Date(Date.now() - 7200000),
          status: 'completed',
          details: 'Arbitrage strategy',
        },
      ];

      setTransactions(mockTransactions);
    } catch (error) {
      console.error('Error fetching transactions:', error);
    }
  }, [publicKey]);

  const refreshPortfolio = useCallback(async () => {
    await Promise.all([
      fetchPortfolioData(),
      fetchTransactions(),
    ]);
  }, [fetchPortfolioData, fetchTransactions]);

  useEffect(() => {
    if (publicKey) {
      refreshPortfolio();
      const interval = setInterval(refreshPortfolio, 30000); // Refresh every 30 seconds
      return () => clearInterval(interval);
    }
  }, [publicKey, refreshPortfolio]);

  return {
    assets,
    transactions,
    totalValue,
    isLoading,
    refreshPortfolio,
  };
};