import React, { useState, useEffect } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { PublicKey } from '@solana/web3.js';

interface TokenBalance {
  mint: string;
  symbol: string;
  balance: number;
  value: number;
}

interface LiquidityPosition {
  pool: string;
  tokenA: string;
  tokenB: string;
  lpAmount: number;
  value: number;
  apy: number;
}

const RaydiumPanel: React.FC = () => {
  const { connection } = useConnection();
  const { publicKey } = useWallet();
  const [tokenBalances, setTokenBalances] = useState<TokenBalance[]>([]);
  const [liquidityPositions, setLiquidityPositions] = useState<LiquidityPosition[]>([]);
  const [swapFrom, setSwapFrom] = useState('SOL');
  const [swapTo, setSwapTo] = useState('USDC');
  const [swapAmount, setSwapAmount] = useState('');
  const [isSwapping, setIsSwapping] = useState(false);
  const [activeTab, setActiveTab] = useState('swap');

  const tokens = [
    { mint: 'So11111111111111111111111111111111111111112', symbol: 'SOL', decimals: 9 },
    { mint: 'EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v', symbol: 'USDC', decimals: 6 },
    { mint: 'Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB', symbol: 'USDT', decimals: 6 },
    { mint: '7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU', symbol: 'RAY', decimals: 6 },
  ];

  useEffect(() => {
    if (publicKey) {
      fetchTokenBalances();
      fetchLiquidityPositions();
    }
  }, [publicKey]);

  const fetchTokenBalances = async () => {
    // Mock data - replace with actual token balance fetching
    setTokenBalances([
      { mint: 'So11111111111111111111111111111111111111112', symbol: 'SOL', balance: 10.5, value: 1575 },
      { mint: 'EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v', symbol: 'USDC', balance: 2500, value: 2500 },
      { mint: 'Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB', symbol: 'USDT', balance: 1000, value: 1000 },
    ]);
  };

  const fetchLiquidityPositions = async () => {
    // Mock data - replace with actual liquidity position fetching
    setLiquidityPositions([
      { pool: 'SOL/USDC', tokenA: 'SOL', tokenB: 'USDC', lpAmount: 12.5, value: 3750, apy: 15.2 },
      { pool: 'RAY/USDC', tokenA: 'RAY', tokenB: 'USDC', lpAmount: 500, value: 1250, apy: 25.8 },
    ]);
  };

  const handleSwap = async () => {
    if (!publicKey || !swapAmount) return;
    
    setIsSwapping(true);
    try {
      const amount = parseFloat(swapAmount);
      
      // Replace with actual Raydium SDK integration
      console.log(`Swapping ${amount} ${swapFrom} to ${swapTo}`);
      
      // Simulate swap
      await new Promise(resolve => setTimeout(resolve, 2000));
      
      alert(`Swap completed! Received ${(amount * 0.95).toFixed(2)} ${swapTo}`);
      setSwapAmount('');
    } catch (error) {
      console.error('Swap failed:', error);
      alert('Swap failed. Please try again.');
    } finally {
      setIsSwapping(false);
    }
  };

  const handleMaxAmount = () => {
    const token = tokenBalances.find(t => t.symbol === swapFrom);
    if (token) {
      setSwapAmount(token.balance.toString());
    }
  };

  return (
    <div className="space-y-6">
      {/* Portfolio Overview */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <p className="text-gray-400 text-sm">Total Value</p>
          <p className="text-2xl font-bold text-blue-400">$5,075</p>
        </div>
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <p className="text-gray-400 text-sm">Liquidity Positions</p>
          <p className="text-2xl font-bold text-green-400">$5,000</p>
        </div>
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <p className="text-gray-400 text-sm">Average APY</p>
          <p className="text-2xl font-bold text-yellow-400">20.5%</p>
        </div>
      </div>

      {/* Tabs */}
      <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg border border-gray-700">
        <div className="flex border-b border-gray-700">
          {[
            { id: 'swap', name: 'Swap' },
            { id: 'liquidity', name: 'Liquidity' },
            { id: 'positions', name: 'My Positions' },
          ].map((tab) => (
            <button
              key={tab.id}
              onClick={() => setActiveTab(tab.id)}
              className={`px-6 py-3 font-medium transition-colors ${
                activeTab === tab.id
                  ? 'text-purple-400 border-b-2 border-purple-400'
                  : 'text-gray-400 hover:text-white'
              }`}
            >
              {tab.name}
            </button>
          ))}
        </div>

        <div className="p-6">
          {activeTab === 'swap' && (
            <div className="max-w-md mx-auto space-y-4">
              <div className="text-center">
                <h3 className="text-xl font-semibold mb-2">Swap Tokens</h3>
                <p className="text-gray-400">Trade tokens instantly with low fees</p>
              </div>

              {/* From Token */}
              <div className="bg-gray-900/50 rounded-lg p-4">
                <div className="flex items-center justify-between mb-2">
                  <label className="text-sm text-gray-400">From</label>
                  <button
                    onClick={handleMaxAmount}
                    className="text-xs text-purple-400 hover:text-purple-300"
                  >
                    MAX
                  </button>
                </div>
                <div className="flex items-center space-x-3">
                  <select
                    value={swapFrom}
                    onChange={(e) => setSwapFrom(e.target.value)}
                    className="bg-gray-800 border border-gray-700 rounded px-3 py-2 text-sm"
                  >
                    {tokens.map((token) => (
                      <option key={token.mint} value={token.symbol}>
                        {token.symbol}
                      </option>
                    ))}
                  </select>
                  <input
                    type="number"
                    value={swapAmount}
                    onChange={(e) => setSwapAmount(e.target.value)}
                    placeholder="0.0"
                    className="flex-1 bg-transparent border-0 text-right text-xl focus:outline-none"
                  />
                </div>
              </div>

              {/* Swap Icon */}
              <div className="flex justify-center">
                <button className="p-2 bg-gray-700 rounded-full hover:bg-gray-600 transition-colors">
                  ↓
                </button>
              </div>

              {/* To Token */}
              <div className="bg-gray-900/50 rounded-lg p-4">
                <label className="text-sm text-gray-400">To</label>
                <div className="flex items-center space-x-3 mt-2">
                  <select
                    value={swapTo}
                    onChange={(e) => setSwapTo(e.target.value)}
                    className="bg-gray-800 border border-gray-700 rounded px-3 py-2 text-sm"
                  >
                    {tokens.map((token) => (
                      <option key={token.mint} value={token.symbol}>
                        {token.symbol}
                      </option>
                    ))}
                  </select>
                  <div className="flex-1 text-right text-xl text-gray-400">
                    {swapAmount ? (parseFloat(swapAmount) * 0.95).toFixed(2) : '0.0'}
                  </div>
                </div>
              </div>

              {/* Swap Info */}
              <div className="text-xs text-gray-400 space-y-1">
                <div className="flex justify-between">
                  <span>Exchange Rate</span>
                  <span>1 {swapFrom} = 0.95 {swapTo}</span>
                </div>
                <div className="flex justify-between">
                  <span>Price Impact</span>
                  <span className="text-yellow-400">&lt;0.1%</span>
                </div>
                <div className="flex justify-between">
                  <span>Fee</span>
                  <span>0.3%</span>
                </div>
              </div>

              <button
                onClick={handleSwap}
                disabled={isSwapping || !swapAmount}
                className={`w-full py-3 rounded-lg font-semibold transition-colors ${
                  isSwapping
                    ? 'bg-gray-600 cursor-not-allowed'
                    : 'bg-gradient-to-r from-purple-600 to-pink-600 hover:from-purple-700 hover:to-pink-700'
                }`}
              >
                {isSwapping ? 'Swapping...' : 'Swap'}
              </button>
            </div>
          )}

          {activeTab === 'liquidity' && (
            <div className="space-y-6">
              <div className="text-center">
                <h3 className="text-xl font-semibold mb-2">Add Liquidity</h3>
                <p className="text-gray-400">Provide liquidity to earn trading fees and LP tokens</p>
              </div>

              <div className="max-w-md mx-auto space-y-4">
                <div>
                  <label className="block text-sm font-medium mb-2">Token A</label>
                  <div className="flex items-center space-x-3">
                    <select className="bg-gray-900 border border-gray-700 rounded px-3 py-2 text-sm flex-1">
                      {tokens.map((token) => (
                        <option key={token.mint} value={token.symbol}>
                          {token.symbol}
                        </option>
                      ))}
                    </select>
                    <input
                      type="number"
                      placeholder="0.0"
                      className="flex-1 bg-gray-900 border border-gray-700 rounded px-3 py-2 text-right"
                    />
                  </div>
                </div>

                <div>
                  <label className="block text-sm font-medium mb-2">Token B</label>
                  <div className="flex items-center space-x-3">
                    <select className="bg-gray-900 border border-gray-700 rounded px-3 py-2 text-sm flex-1">
                      {tokens.map((token) => (
                        <option key={token.mint} value={token.symbol}>
                          {token.symbol}
                        </option>
                      ))}
                    </select>
                    <input
                      type="number"
                      placeholder="0.0"
                      className="flex-1 bg-gray-900 border border-gray-700 rounded px-3 py-2 text-right"
                    />
                  </div>
                </div>

                <button className="w-full bg-purple-600 hover:bg-purple-700 py-3 rounded-lg font-semibold transition-colors">
                  Add Liquidity
                </button>
              </div>
            </div>
          )}

          {activeTab === 'positions' && (
            <div className="space-y-4">
              <h3 className="text-lg font-semibold">Your Liquidity Positions</h3>
              {liquidityPositions.length === 0 ? (
                <div className="text-center py-8 text-gray-400">
                  No liquidity positions found
                </div>
              ) : (
                <div className="space-y-3">
                  {liquidityPositions.map((position, index) => (
                    <div key={index} className="bg-gray-900/50 rounded-lg p-4">
                      <div className="flex items-center justify-between mb-3">
                        <h4 className="font-semibold">{position.pool}</h4>
                        <span className="text-sm text-green-400">{position.apy}% APY</span>
                      </div>
                      <div className="flex justify-between text-sm">
                        <div>
                          <p className="text-gray-400">LP Tokens</p>
                          <p className="font-medium">{position.lpAmount}</p>
                        </div>
                        <div className="text-right">
                          <p className="text-gray-400">Value</p>
                          <p className="font-medium">${position.value.toLocaleString()}</p>
                        </div>
                      </div>
                      <div className="flex space-x-2 mt-3">
                        <button className="flex-1 bg-gray-700 hover:bg-gray-600 py-2 rounded text-sm transition-colors">
                          Add
                        </button>
                        <button className="flex-1 bg-gray-700 hover:bg-gray-600 py-2 rounded text-sm transition-colors">
                          Remove
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}
        </div>
      </div>
    </div>
  );
};

export default RaydiumPanel;