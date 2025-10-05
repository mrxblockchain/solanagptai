import React, { useState, useEffect } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { PublicKey } from '@solana/web3.js';

interface FlashLoanStats {
  totalLoans: number;
  totalVolume: number;
  successRate: number;
  averageProfit: number;
}

interface Strategy {
  id: string;
  name: string;
  description: string;
  risk: 'Low' | 'Medium' | 'High';
  expectedReturn: string;
  minAmount: number;
  maxAmount: number;
}

const FlashLoanPanel: React.FC = () => {
  const { connection } = useConnection();
  const { publicKey } = useWallet();
  const [flashLoanStats, setFlashLoanStats] = useState<FlashLoanStats>({
    totalLoans: 0,
    totalVolume: 0,
    successRate: 0,
    averageProfit: 0,
  });
  const [selectedStrategy, setSelectedStrategy] = useState('');
  const [loanAmount, setLoanAmount] = useState('');
  const [isExecuting, setIsExecuting] = useState(false);
  const [activeTab, setActiveTab] = useState('execute');

  const strategies: Strategy[] = [
    {
      id: 'arbitrage',
      name: 'DEX Arbitrage',
      description: 'Exploit price differences between different DEXs',
      risk: 'Low',
      expectedReturn: '0.5-2%',
      minAmount: 1000,
      maxAmount: 100000,
    },
    {
      id: 'liquidation',
      name: 'Liquidation',
      description: 'Liquidate undercollateralized positions for profit',
      risk: 'Medium',
      expectedReturn: '2-5%',
      minAmount: 5000,
      maxAmount: 500000,
    },
    {
      id: 'yield-farming',
      name: 'Yield Farming',
      description: 'Use flash loans for high-yield farming strategies',
      risk: 'High',
      expectedReturn: '5-15%',
      minAmount: 10000,
      maxAmount: 1000000,
    },
  ];

  useEffect(() => {
    if (publicKey) {
      fetchFlashLoanStats();
    }
  }, [publicKey]);

  const fetchFlashLoanStats = async () => {
    // Mock data - replace with actual data fetching
    setFlashLoanStats({
      totalLoans: 23,
      totalVolume: 450000,
      successRate: 98.5,
      averageProfit: 1250,
    });
  };

  const handleExecuteFlashLoan = async () => {
    if (!publicKey || !selectedStrategy || !loanAmount) return;
    
    setIsExecuting(true);
    try {
      const strategy = strategies.find(s => s.id === selectedStrategy);
      const amount = parseFloat(loanAmount);
      
      if (!strategy || amount < strategy.minAmount || amount > strategy.maxAmount) {
        throw new Error('Invalid loan amount for selected strategy');
      }
      
      // Replace with actual program interaction
      console.log(`Executing ${strategy.name} with ${amount} SOL`);
      
      // Simulate execution
      await new Promise(resolve => setTimeout(resolve, 3000));
      
      alert(`Flash loan executed successfully! Estimated profit: ${(amount * 0.01).toFixed(2)} SOL`);
      setLoanAmount('');
      setSelectedStrategy('');
    } catch (error) {
      console.error('Flash loan execution failed:', error);
      alert('Flash loan execution failed. Please try again.');
    } finally {
      setIsExecuting(false);
    }
  };

  const getRiskColor = (risk: string) => {
    switch (risk) {
      case 'Low': return 'text-green-400 bg-green-400/10';
      case 'Medium': return 'text-yellow-400 bg-yellow-400/10';
      case 'High': return 'text-red-400 bg-red-400/10';
      default: return 'text-gray-400 bg-gray-400/10';
    }
  };

  return (
    <div className="space-y-6">
      {/* Flash Loan Stats */}
      <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <p className="text-gray-400 text-sm">Total Loans</p>
          <p className="text-2xl font-bold text-blue-400">{flashLoanStats.totalLoans}</p>
        </div>
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <p className="text-gray-400 text-sm">Total Volume</p>
          <p className="text-2xl font-bold text-green-400">{flashLoanStats.totalVolume.toLocaleString()} SOL</p>
        </div>
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <p className="text-gray-400 text-sm">Success Rate</p>
          <p className="text-2xl font-bold text-yellow-400">{flashLoanStats.successRate}%</p>
        </div>
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <p className="text-gray-400 text-sm">Avg Profit</p>
          <p className="text-2xl font-bold text-purple-400">{flashLoanStats.averageProfit} SOL</p>
        </div>
      </div>

      {/* Tabs */}
      <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg border border-gray-700">
        <div className="flex border-b border-gray-700">
          {[
            { id: 'execute', name: 'Execute Flash Loan' },
            { id: 'history', name: 'Loan History' },
            { id: 'settings', name: 'Settings' },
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
          {activeTab === 'execute' && (
            <div className="space-y-6">
              <div className="text-center">
                <h3 className="text-xl font-semibold mb-2">Execute Flash Loan</h3>
                <p className="text-gray-400">
                  Select a strategy and amount to execute a flash loan. No collateral required!
                </p>
              </div>

              {/* Strategy Selection */}
              <div>
                <label className="block text-sm font-medium mb-3">Select Strategy</label>
                <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
                  {strategies.map((strategy) => (
                    <div
                      key={strategy.id}
                      onClick={() => setSelectedStrategy(strategy.id)}
                      className={`p-4 rounded-lg border cursor-pointer transition-all ${
                        selectedStrategy === strategy.id
                          ? 'border-purple-500 bg-purple-500/10'
                          : 'border-gray-700 hover:border-gray-600'
                      }`}
                    >
                      <div className="flex items-center justify-between mb-2">
                        <h4 className="font-semibold">{strategy.name}</h4>
                        <span className={`text-xs px-2 py-1 rounded-full ${getRiskColor(strategy.risk)}`}>
                          {strategy.risk}
                        </span>
                      </div>
                      <p className="text-sm text-gray-400 mb-3">{strategy.description}</p>
                      <div className="flex justify-between text-xs">
                        <span>Return: {strategy.expectedReturn}</span>
                        <span>{strategy.minAmount}-{strategy.maxAmount} SOL</span>
                      </div>
                    </div>
                  ))}
                </div>
              </div>

              {/* Loan Amount */}
              <div>
                <label className="block text-sm font-medium mb-2">Loan Amount (SOL)</label>
                <input
                  type="number"
                  value={loanAmount}
                  onChange={(e) => setLoanAmount(e.target.value)}
                  placeholder="Enter loan amount"
                  className="w-full bg-gray-900 border border-gray-700 rounded-lg px-4 py-3 focus:outline-none focus:border-purple-500"
                />
                {selectedStrategy && (
                  <p className="text-xs text-gray-400 mt-2">
                    Min: {strategies.find(s => s.id === selectedStrategy)?.minAmount} SOL, 
                    Max: {strategies.find(s => s.id === selectedStrategy)?.maxAmount} SOL
                  </p>
                )}
              </div>

              <button
                onClick={handleExecuteFlashLoan}
                disabled={isExecuting || !selectedStrategy || !loanAmount}
                className={`w-full py-3 rounded-lg font-semibold transition-colors ${
                  isExecuting
                    ? 'bg-gray-600 cursor-not-allowed'
                    : 'bg-gradient-to-r from-purple-600 to-pink-600 hover:from-purple-700 hover:to-pink-700'
                }`}
              >
                {isExecuting ? 'Executing...' : 'Execute Flash Loan'}
              </button>
            </div>
          )}

          {activeTab === 'history' && (
            <div className="space-y-4">
              <h3 className="text-lg font-semibold">Recent Flash Loans</h3>
              <div className="space-y-3">
                {[
                  { strategy: 'DEX Arbitrage', amount: '10,000 SOL', profit: '+125 SOL', status: 'Success', time: '2 hours ago' },
                  { strategy: 'Liquidation', amount: '25,000 SOL', profit: '+1,250 SOL', status: 'Success', time: '1 day ago' },
                  { strategy: 'Yield Farming', amount: '50,000 SOL', profit: '+3,750 SOL', status: 'Success', time: '3 days ago' },
                  { strategy: 'DEX Arbitrage', amount: '5,000 SOL', profit: '-25 SOL', status: 'Failed', time: '5 days ago' },
                ].map((loan, index) => (
                  <div key={index} className="flex items-center justify-between p-4 bg-gray-900/50 rounded-lg">
                    <div className="flex items-center space-x-4">
                      <div className={`w-2 h-2 rounded-full ${
                        loan.status === 'Success' ? 'bg-green-400' : 'bg-red-400'
                      }`} />
                      <div>
                        <p className="font-medium">{loan.strategy}</p>
                        <p className="text-sm text-gray-400">{loan.amount}</p>
                      </div>
                    </div>
                    <div className="text-right">
                      <p className={`font-semibold ${
                        loan.profit.startsWith('+') ? 'text-green-400' : 'text-red-400'
                      }`}>
                        {loan.profit}
                      </p>
                      <p className="text-xs text-gray-400">{loan.time}</p>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          )}

          {activeTab === 'settings' && (
            <div className="space-y-6">
              <h3 className="text-lg font-semibold">Flash Loan Settings</h3>
              <div className="space-y-4">
                <div>
                  <label className="block text-sm font-medium mb-2">Max Loan Amount (SOL)</label>
                  <input
                    type="number"
                    defaultValue="1000000"
                    className="w-full bg-gray-900 border border-gray-700 rounded-lg px-4 py-3 focus:outline-none focus:border-purple-500"
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium mb-2">Fee Percentage (%)</label>
                  <input
                    type="number"
                    defaultValue="0.1"
                    step="0.01"
                    className="w-full bg-gray-900 border border-gray-700 rounded-lg px-4 py-3 focus:outline-none focus:border-purple-500"
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium mb-2">Slippage Tolerance (%)</label>
                  <input
                    type="number"
                    defaultValue="0.5"
                    step="0.1"
                    className="w-full bg-gray-900 border border-gray-700 rounded-lg px-4 py-3 focus:outline-none focus:border-purple-500"
                  />
                </div>
                <button className="w-full bg-purple-600 hover:bg-purple-700 py-3 rounded-lg font-semibold transition-colors">
                  Save Settings
                </button>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};

export default FlashLoanPanel;