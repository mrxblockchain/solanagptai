import React, { useState, useEffect } from 'react';
import { useConnection, useWallet } from '@solana/wallet-adapter-react';
import { PublicKey, LAMPORTS_PER_SOL } from '@solana/web3.js';
import { PieChart, Pie, Cell, BarChart, Bar, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer } from 'recharts';

interface Asset {
  symbol: string;
  balance: number;
  value: number;
  change24h: number;
  color: string;
}

interface Transaction {
  id: string;
  type: string;
  amount: string;
  value: number;
  timestamp: Date;
  status: 'Completed' | 'Pending' | 'Failed';
}

const PortfolioTracker: React.FC = () => {
  const { connection } = useConnection();
  const { publicKey } = useWallet();
  const [assets, setAssets] = useState<Asset[]>([]);
  const [transactions, setTransactions] = useState<Transaction[]>([]);
  const [totalValue, setTotalValue] = useState(0);
  const [timeRange, setTimeRange] = useState('24h');

  useEffect(() => {
    if (publicKey) {
      fetchPortfolioData();
      fetchTransactions();
    }
  }, [publicKey]);

  const fetchPortfolioData = async () => {
    // Mock portfolio data - replace with actual data fetching
    const mockAssets: Asset[] = [
      { symbol: 'SOL', balance: 10.5, value: 1575, change24h: 2.5, color: '#00FFA3' },
      { symbol: 'USDC', balance: 2500, value: 2500, change24h: 0, color: '#2775CA' },
      { symbol: 'USDT', balance: 1000, value: 1000, change24h: 0, color: '#26A17B' },
      { symbol: 'RAY', balance: 500, value: 1250, change24h: -1.2, color: '#FF4C8B' },
      { symbol: 'MINE', balance: 12500, value: 625, change24h: 5.8, color: '#FFD700' },
    ];
    
    setAssets(mockAssets);
    setTotalValue(mockAssets.reduce((sum, asset) => sum + asset.value, 0));
  };

  const fetchTransactions = async () => {
    // Mock transaction data - replace with actual data fetching
    const mockTransactions: Transaction[] = [
      { id: '1', type: 'Mining', amount: '1,000 MINE', value: 50, timestamp: new Date(Date.now() - 3600000), status: 'Completed' },
      { id: '2', type: 'Flash Loan', amount: '10,000 SOL', value: 15000, timestamp: new Date(Date.now() - 7200000), status: 'Completed' },
      { id: '3', type: 'Swap', amount: 'SOL → USDC', value: 1500, timestamp: new Date(Date.now() - 10800000), status: 'Completed' },
      { id: '4', type: 'Staking', amount: '5,000 MINE', value: 250, timestamp: new Date(Date.now() - 86400000), status: 'Completed' },
      { id: '5', type: 'Flash Loan', amount: '25,000 SOL', value: 37500, timestamp: new Date(Date.now() - 172800000), status: 'Completed' },
    ];
    
    setTransactions(mockTransactions);
  };

  const formatCurrency = (value: number) => {
    return new Intl.NumberFormat('en-US', {
      style: 'currency',
      currency: 'USD',
      minimumFractionDigits: 0,
      maximumFractionDigits: 0,
    }).format(value);
  };

  const getStatusColor = (status: string) => {
    switch (status) {
      case 'Completed': return 'text-green-400';
      case 'Pending': return 'text-yellow-400';
      case 'Failed': return 'text-red-400';
      default: return 'text-gray-400';
    }
  };

  return (
    <div className="space-y-6">
      {/* Portfolio Header */}
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-2xl font-bold">Portfolio</h2>
          <p className="text-gray-400">Track your assets and performance</p>
        </div>
        <select
          value={timeRange}
          onChange={(e) => setTimeRange(e.target.value)}
          className="bg-gray-800 border border-gray-700 rounded px-3 py-1 text-sm"
        >
          <option value="24h">24h</option>
          <option value="7d">7d</option>
          <option value="30d">30d</option>
          <option value="1y">1y</option>
        </select>
      </div>

      {/* Total Value */}
      <div className="bg-gradient-to-r from-purple-600/20 to-pink-600/20 backdrop-blur-sm rounded-lg p-6 border border-purple-500/30">
        <p className="text-gray-400 text-sm">Total Portfolio Value</p>
        <p className="text-4xl font-bold">{formatCurrency(totalValue)}</p>
        <p className="text-green-400 text-sm mt-1">+12.5% (24h)</p>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        {/* Asset Distribution */}
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <h3 className="text-lg font-semibold mb-4">Asset Distribution</h3>
          <div className="h-64">
            <ResponsiveContainer width="100%" height="100%">
              <PieChart>
                <Pie
                  data={assets}
                  cx="50%"
                  cy="50%"
                  innerRadius={40}
                  outerRadius={80}
                  paddingAngle={2}
                  dataKey="value"
                >
                  {assets.map((asset, index) => (
                    <Cell key={`cell-${index}`} fill={asset.color} />
                  ))}
                </Pie>
                <Tooltip
                  contentStyle={{ backgroundColor: '#1F2937', border: 'none' }}
                  labelStyle={{ color: '#F9FAFB' }}
                  formatter={(value: number) => [formatCurrency(value), 'Value']}
                />
              </PieChart>
            </ResponsiveContainer>
          </div>
          <div className="grid grid-cols-2 gap-2 mt-4">
            {assets.map((asset, index) => (
              <div key={index} className="flex items-center justify-between text-sm">
                <div className="flex items-center space-x-2">
                  <div className={`w-3 h-3 rounded-full bg-[${asset.color}]`}></div>
                  <span>{asset.symbol}</span>
                </div>
                <span className={asset.change24h >= 0 ? 'text-green-400' : 'text-red-400'}>
                  {asset.change24h >= 0 ? '+' : ''}{asset.change24h}%
                </span>
              </div>
            ))}
          </div>
        </div>

        {/* Asset List */}
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <h3 className="text-lg font-semibold mb-4">Your Assets</h3>
          <div className="space-y-3">
            {assets.map((asset, index) => (
              <div key={index} className="flex items-center justify-between p-3 bg-gray-900/50 rounded-lg">
                <div className="flex items-center space-x-3">
                  <div className={`w-10 h-10 rounded-full flex items-center justify-center text-xs font-bold`} style={{ backgroundColor: asset.color + '20', color: asset.color }}>
                    {asset.symbol.charAt(0)}
                  </div>
                  <div>
                    <p className="font-medium">{asset.symbol}</p>
                    <p className="text-sm text-gray-400">{asset.balance.toLocaleString()}</p>
                  </div>
                </div>
                <div className="text-right">
                  <p className="font-semibold">{formatCurrency(asset.value)}</p>
                  <p className={`text-xs ${asset.change24h >= 0 ? 'text-green-400' : 'text-red-400'}`}>
                    {asset.change24h >= 0 ? '+' : ''}{asset.change24h}%
                  </p>
                </div>
              </div>
            ))}
          </div>
        </div>
      </div>

      {/* Recent Transactions */}
      <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
        <h3 className="text-lg font-semibold mb-4">Recent Transactions</h3>
        <div className="space-y-3">
          {transactions.map((tx, index) => (
            <div key={index} className="flex items-center justify-between p-3 bg-gray-900/50 rounded-lg">
              <div className="flex items-center space-x-3">
                <div className={`w-2 h-2 rounded-full ${
                  tx.status === 'Completed' ? 'bg-green-400' : 
                  tx.status === 'Pending' ? 'bg-yellow-400' : 'bg-red-400'
                }`} />
                <div>
                  <p className="font-medium">{tx.type}</p>
                  <p className="text-sm text-gray-400">{tx.amount}</p>
                </div>
              </div>
              <div className="text-right">
                <p className="font-semibold">{formatCurrency(tx.value)}</p>
                <p className={`text-xs ${getStatusColor(tx.status)}`}>
                  {tx.status} • {tx.timestamp.toLocaleTimeString()}
                </p>
              </div>
            </div>
          ))}
        </div>
      </div>

      {/* Performance Chart */}
      <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
        <h3 className="text-lg font-semibold mb-4">Performance</h3>
        <div className="h-64">
          <ResponsiveContainer width="100%" height="100%">
            <BarChart data={assets}>
              <CartesianGrid strokeDasharray="3 3" stroke="#374151" />
              <XAxis dataKey="symbol" stroke="#9CA3AF" />
              <YAxis stroke="#9CA3AF" />
              <Tooltip
                contentStyle={{ backgroundColor: '#1F2937', border: 'none' }}
                labelStyle={{ color: '#F9FAFB' }}
                formatter={(value: number) => [formatCurrency(value), 'Value']}
              />
              <Bar dataKey="value" fill="#8B5CF6" radius={[4, 4, 0, 0]} />
            </BarChart>
          </ResponsiveContainer>
        </div>
      </div>
    </div>
  );
};

export default PortfolioTracker;