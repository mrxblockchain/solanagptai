import React, { useState, useEffect } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { PublicKey, LAMPORTS_PER_SOL } from '@solana/web3.js';
import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer, AreaChart, Area } from 'recharts';

const Dashboard: React.FC = () => {
  const { connection } = useConnection();
  const { publicKey } = useWallet();
  const [balance, setBalance] = useState<number>(0);
  const [portfolioValue, setPortfolioValue] = useState<number>(0);
  const [miningStats, setMiningStats] = useState({
    totalMined: 0,
    miningCount: 0,
    lastMined: null as Date | null,
  });
  const [flashLoanStats, setFlashLoanStats] = useState({
    totalLoans: 0,
    totalVolume: 0,
    successRate: 0,
  });
  const [performanceData, setPerformanceData] = useState<any[]>([]);

  useEffect(() => {
    if (publicKey) {
      fetchBalance();
      fetchPortfolioData();
      fetchMiningStats();
      fetchFlashLoanStats();
      generatePerformanceData();
    }
  }, [publicKey, connection]);

  const fetchBalance = async () => {
    if (!publicKey) return;
    try {
      const balance = await connection.getBalance(publicKey);
      setBalance(balance / LAMPORTS_PER_SOL);
    } catch (error) {
      console.error('Error fetching balance:', error);
    }
  };

  const fetchPortfolioData = async () => {
    // Mock portfolio data - replace with actual portfolio fetching logic
    setPortfolioValue(balance * 150); // Mock calculation
  };

  const fetchMiningStats = async () => {
    // Mock mining stats - replace with actual data fetching
    setMiningStats({
      totalMined: 12500,
      miningCount: 45,
      lastMined: new Date(Date.now() - 3600000), // 1 hour ago
    });
  };

  const fetchFlashLoanStats = async () => {
    // Mock flash loan stats - replace with actual data fetching
    setFlashLoanStats({
      totalLoans: 23,
      totalVolume: 450000,
      successRate: 98.5,
    });
  };

  const generatePerformanceData = () => {
    const data = [];
    for (let i = 30; i >= 0; i--) {
      const date = new Date();
      date.setDate(date.getDate() - i);
      data.push({
        date: date.toLocaleDateString(),
        portfolio: Math.random() * 10000 + 5000,
        mining: Math.random() * 1000 + 200,
        flashLoan: Math.random() * 5000 + 1000,
      });
    }
    setPerformanceData(data);
  };

  const stats = [
    {
      title: 'SOL Balance',
      value: `${balance.toFixed(4)} SOL`,
      change: '+2.5%',
      icon: '💰',
      color: 'text-blue-400',
    },
    {
      title: 'Portfolio Value',
      value: `$${portfolioValue.toLocaleString()}`,
      change: '+5.2%',
      icon: '📈',
      color: 'text-green-400',
    },
    {
      title: 'Tokens Mined',
      value: miningStats.totalMined.toLocaleString(),
      change: `+${miningStats.miningCount} today`,
      icon: '⛏️',
      color: 'text-yellow-400',
    },
    {
      title: 'Flash Loans',
      value: flashLoanStats.totalLoans,
      change: `${flashLoanStats.successRate}% success`,
      icon: '⚡',
      color: 'text-purple-400',
    },
  ];

  return (
    <div className="space-y-6">
      {/* Stats Grid */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        {stats.map((stat, index) => (
          <div key={index} className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-gray-400 text-sm">{stat.title}</p>
                <p className={`text-2xl font-bold ${stat.color}`}>{stat.value}</p>
                <p className="text-xs text-green-400">{stat.change}</p>
              </div>
              <span className="text-3xl">{stat.icon}</span>
            </div>
          </div>
        ))}
      </div>

      {/* Charts */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        {/* Portfolio Performance */}
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <h3 className="text-lg font-semibold mb-4">Portfolio Performance</h3>
          <ResponsiveContainer width="100%" height={300}>
            <AreaChart data={performanceData}>
              <CartesianGrid strokeDasharray="3 3" stroke="#374151" />
              <XAxis dataKey="date" stroke="#9CA3AF" />
              <YAxis stroke="#9CA3AF" />
              <Tooltip
                contentStyle={{ backgroundColor: '#1F2937', border: 'none' }}
                labelStyle={{ color: '#F9FAFB' }}
              />
              <Area
                type="monotone"
                dataKey="portfolio"
                stroke="#8B5CF6"
                fill="url(#colorPortfolio)"
                strokeWidth={2}
              />
              <defs>
                <linearGradient id="colorPortfolio" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="5%" stopColor="#8B5CF6" stopOpacity={0.8} />
                  <stop offset="95%" stopColor="#8B5CF6" stopOpacity={0.1} />
                </linearGradient>
              </defs>
            </AreaChart>
          </ResponsiveContainer>
        </div>

        {/* Mining Activity */}
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <h3 className="text-lg font-semibold mb-4">Mining Activity</h3>
          <ResponsiveContainer width="100%" height={300}>
            <LineChart data={performanceData}>
              <CartesianGrid strokeDasharray="3 3" stroke="#374151" />
              <XAxis dataKey="date" stroke="#9CA3AF" />
              <YAxis stroke="#9CA3AF" />
              <Tooltip
                contentStyle={{ backgroundColor: '#1F2937', border: 'none' }}
                labelStyle={{ color: '#F9FAFB' }}
              />
              <Line
                type="monotone"
                dataKey="mining"
                stroke="#F59E0B"
                strokeWidth={2}
                dot={{ fill: '#F59E0B', strokeWidth: 2, r: 4 }}
              />
            </LineChart>
          </ResponsiveContainer>
        </div>
      </div>

      {/* Recent Activity */}
      <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
        <h3 className="text-lg font-semibold mb-4">Recent Activity</h3>
        <div className="space-y-3">
          {[
            { type: 'Mining', amount: '1,250 tokens', time: '2 hours ago', status: 'Completed' },
            { type: 'Flash Loan', amount: '50 SOL', time: '5 hours ago', status: 'Completed' },
            { type: 'Raydium Swap', amount: 'SOL → USDC', time: '1 day ago', status: 'Completed' },
            { type: 'Staking', amount: '5,000 tokens', time: '2 days ago', status: 'Active' },
          ].map((activity, index) => (
            <div key={index} className="flex items-center justify-between py-3 border-b border-gray-700 last:border-0">
              <div className="flex items-center space-x-3">
                <div className={`w-2 h-2 rounded-full ${
                  activity.status === 'Completed' ? 'bg-green-400' : 'bg-yellow-400'
                }`} />
                <div>
                  <p className="font-medium">{activity.type}</p>
                  <p className="text-sm text-gray-400">{activity.amount}</p>
                </div>
              </div>
              <p className="text-sm text-gray-400">{activity.time}</p>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
};

export default Dashboard;