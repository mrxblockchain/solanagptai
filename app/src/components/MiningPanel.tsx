import React, { useState, useEffect } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { PublicKey } from '@solana/web3.js';
import { Program, AnchorProvider, BN } from '@project-serum/anchor';
import { mineableTokenIdl } from '@/idl/mineable_token';

interface MiningStats {
  totalMined: number;
  miningCount: number;
  lastMined: Date | null;
  cooldownRemaining: number;
  difficulty: number;
}

const MiningPanel: React.FC = () => {
  const { connection } = useConnection();
  const { publicKey, sendTransaction } = useWallet();
  const [miningStats, setMiningStats] = useState<MiningStats>({
    totalMined: 0,
    miningCount: 0,
    lastMined: null,
    cooldownRemaining: 0,
    difficulty: 1000000,
  });
  const [isMining, setIsMining] = useState(false);
  const [stakeAmount, setStakeAmount] = useState('');
  const [stakeDuration, setStakeDuration] = useState('30');
  const [activeTab, setActiveTab] = useState('mine');

  useEffect(() => {
    if (publicKey) {
      fetchMiningStats();
      const interval = setInterval(() => {
        updateCooldown();
      }, 1000);
      return () => clearInterval(interval);
    }
  }, [publicKey]);

  const fetchMiningStats = async () => {
    // Mock data - replace with actual program interaction
    setMiningStats({
      totalMined: 12500,
      miningCount: 45,
      lastMined: new Date(Date.now() - 3600000), // 1 hour ago
      cooldownRemaining: 0,
      difficulty: 1500000,
    });
  };

  const updateCooldown = () => {
    if (miningStats.lastMined) {
      const now = new Date();
      const timeSinceLastMine = now.getTime() - miningStats.lastMined.getTime();
      const cooldownPeriod = 24 * 60 * 60 * 1000; // 24 hours
      const remaining = Math.max(0, cooldownPeriod - timeSinceLastMine);
      setMiningStats(prev => ({ ...prev, cooldownRemaining: remaining }));
    }
  };

  const handleMine = async () => {
    if (!publicKey || isMining) return;
    
    setIsMining(true);
    try {
      // Replace with actual program interaction
      console.log('Mining tokens...');
      
      // Simulate mining delay
      await new Promise(resolve => setTimeout(resolve, 2000));
      
      setMiningStats(prev => ({
        ...prev,
        totalMined: prev.totalMined + 1000,
        miningCount: prev.miningCount + 1,
        lastMined: new Date(),
        cooldownRemaining: 24 * 60 * 60 * 1000,
      }));
    } catch (error) {
      console.error('Mining failed:', error);
    } finally {
      setIsMining(false);
    }
  };

  const handleStake = async () => {
    if (!publicKey || !stakeAmount) return;
    
    try {
      // Replace with actual program interaction
      console.log(`Staking ${stakeAmount} tokens for ${stakeDuration} days`);
      
      // Simulate staking
      await new Promise(resolve => setTimeout(resolve, 1000));
      
      alert(`Successfully staked ${stakeAmount} tokens!`);
      setStakeAmount('');
    } catch (error) {
      console.error('Staking failed:', error);
    }
  };

  const formatTime = (milliseconds: number) => {
    const hours = Math.floor(milliseconds / (1000 * 60 * 60));
    const minutes = Math.floor((milliseconds % (1000 * 60 * 60)) / (1000 * 60));
    return `${hours}h ${minutes}m`;
  };

  return (
    <div className="space-y-6">
      {/* Mining Stats */}
      <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <p className="text-gray-400 text-sm">Total Mined</p>
          <p className="text-2xl font-bold text-yellow-400">{miningStats.totalMined.toLocaleString()}</p>
        </div>
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <p className="text-gray-400 text-sm">Mining Count</p>
          <p className="text-2xl font-bold text-blue-400">{miningStats.miningCount}</p>
        </div>
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <p className="text-gray-400 text-sm">Difficulty</p>
          <p className="text-2xl font-bold text-purple-400">{miningStats.difficulty.toLocaleString()}</p>
        </div>
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <p className="text-gray-400 text-sm">Cooldown</p>
          <p className="text-2xl font-bold text-green-400">
            {miningStats.cooldownRemaining > 0 ? formatTime(miningStats.cooldownRemaining) : 'Ready'}
          </p>
        </div>
      </div>

      {/* Tabs */}
      <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg border border-gray-700">
        <div className="flex border-b border-gray-700">
          {[
            { id: 'mine', name: 'Mine Tokens' },
            { id: 'stake', name: 'Stake Tokens' },
            { id: 'rewards', name: 'Rewards' },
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
          {activeTab === 'mine' && (
            <div className="space-y-4">
              <div className="text-center">
                <h3 className="text-xl font-semibold mb-2">Mine Your Tokens</h3>
                <p className="text-gray-400">
                  Mine tokens every 24 hours. Current reward rate adjusts based on network difficulty.
                </p>
              </div>
              
              <div className="bg-gray-900/50 rounded-lg p-6">
                <div className="flex items-center justify-between mb-4">
                  <div>
                    <p className="text-sm text-gray-400">Estimated Reward</p>
                    <p className="text-2xl font-bold text-yellow-400">~1,000 tokens</p>
                  </div>
                  <div className="text-right">
                    <p className="text-sm text-gray-400">Current Difficulty</p>
                    <p className="text-lg font-semibold">{miningStats.difficulty.toLocaleString()}</p>
                  </div>
                </div>
                
                <button
                  onClick={handleMine}
                  disabled={isMining || miningStats.cooldownRemaining > 0}
                  className={`w-full py-3 rounded-lg font-semibold transition-colors ${
                    isMining
                      ? 'bg-gray-600 cursor-not-allowed'
                      : miningStats.cooldownRemaining > 0
                      ? 'bg-gray-700 cursor-not-allowed'
                      : 'bg-gradient-to-r from-yellow-600 to-orange-600 hover:from-yellow-700 hover:to-orange-700'
                  }`}
                >
                  {isMining ? 'Mining...' : 
                   miningStats.cooldownRemaining > 0 ? 
                   `Cooldown: ${formatTime(miningStats.cooldownRemaining)}` : 
                   'Mine Tokens'}
                </button>
              </div>
            </div>
          )}

          {activeTab === 'stake' && (
            <div className="space-y-4">
              <div className="text-center">
                <h3 className="text-xl font-semibold mb-2">Stake Your Tokens</h3>
                <p className="text-gray-400">
                  Stake tokens to earn rewards. Longer durations offer higher reward rates.
                </p>
              </div>
              
              <div className="space-y-4">
                <div>
                  <label className="block text-sm font-medium mb-2">Amount to Stake</label>
                  <input
                    type="number"
                    value={stakeAmount}
                    onChange={(e) => setStakeAmount(e.target.value)}
                    placeholder="Enter amount"
                    className="w-full bg-gray-900 border border-gray-700 rounded-lg px-4 py-3 focus:outline-none focus:border-purple-500"
                  />
                </div>
                
                <div>
                  <label className="block text-sm font-medium mb-2">Stake Duration (days)</label>
                  <select
                    value={stakeDuration}
                    onChange={(e) => setStakeDuration(e.target.value)}
                    className="w-full bg-gray-900 border border-gray-700 rounded-lg px-4 py-3 focus:outline-none focus:border-purple-500"
                  >
                    <option value="7">7 days (5% APY)</option>
                    <option value="30">30 days (8% APY)</option>
                    <option value="90">90 days (12% APY)</option>
                    <option value="365">365 days (20% APY)</option>
                  </select>
                </div>
                
                <button
                  onClick={handleStake}
                  className="w-full bg-gradient-to-r from-purple-600 to-pink-600 hover:from-purple-700 hover:to-pink-700 py-3 rounded-lg font-semibold transition-colors"
                >
                  Stake Tokens
                </button>
              </div>
            </div>
          )}

          {activeTab === 'rewards' && (
            <div className="space-y-4">
              <div className="text-center">
                <h3 className="text-xl font-semibold mb-2">Your Rewards</h3>
                <p className="text-gray-400">
                  Track and claim your staking rewards here.
                </p>
              </div>
              
              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                <div className="bg-gray-900/50 rounded-lg p-6">
                  <p className="text-sm text-gray-400">Pending Rewards</p>
                  <p className="text-2xl font-bold text-green-400">245.50 tokens</p>
                  <button className="mt-3 w-full bg-green-600 hover:bg-green-700 py-2 rounded-lg text-sm font-semibold transition-colors">
                    Claim Rewards
                  </button>
                </div>
                
                <div className="bg-gray-900/50 rounded-lg p-6">
                  <p className="text-sm text-gray-400">Total Claimed</p>
                  <p className="text-2xl font-bold text-blue-400">1,250.00 tokens</p>
                  <p className="text-xs text-gray-400 mt-2">Lifetime rewards</p>
                </div>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};

export default MiningPanel;