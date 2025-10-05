import { useState, useEffect, useCallback } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { Connection, PublicKey, Transaction } from '@solana/web3.js';

export const useSolana = () => {
  const { connection } = useConnection();
  const { publicKey, sendTransaction, connected } = useWallet();
  const [balance, setBalance] = useState(0);
  const [isConnecting, setIsConnecting] = useState(false);

  const fetchBalance = useCallback(async () => {
    if (!publicKey) return;
    
    try {
      const balance = await connection.getBalance(publicKey);
      setBalance(balance / 1e9);
    } catch (error) {
      console.error('Error fetching balance:', error);
    }
  }, [publicKey, connection]);

  const executeTransaction = useCallback(async (transaction: Transaction) => {
    if (!publicKey || !connected) {
      throw new Error('Wallet not connected');
    }

    try {
      const signature = await sendTransaction(transaction, connection);
      await connection.confirmTransaction(signature, 'confirmed');
      return signature;
    } catch (error) {
      console.error('Transaction failed:', error);
      throw error;
    }
  }, [publicKey, connected, sendTransaction, connection]);

  useEffect(() => {
    if (connected && publicKey) {
      fetchBalance();
      const interval = setInterval(fetchBalance, 30000); // Update every 30 seconds
      return () => clearInterval(interval);
    }
  }, [connected, publicKey, fetchBalance]);

  return {
    balance,
    publicKey,
    connected,
    isConnecting,
    executeTransaction,
    fetchBalance,
  };
};