import React from 'react';
import { ConnectionProvider, WalletProvider } from '@solana/wallet-adapter-react';
import { WalletModalProvider, WalletMultiButton } from '@solana/wallet-adapter-react-ui';
import { PhantomWalletAdapter, SolflareWalletAdapter } from '@solana/wallet-adapter-wallets';
import { ThemeProvider } from 'next-themes';
import { Toaster } from 'react-hot-toast';

// Import components
import Dashboard from '@/pages/dashboard';
import PrivateMining from '@/pages/private-mining';
import FlashLoan from '@/pages/flash-loan';
import Liquidity from '@/pages/liquidity';
import WalletManager from '@/pages/wallet-manager';
import UserManagement from '@/pages/user-management';

// Import styles
import '@/styles/globals.css';

const wallets = [
    new PhantomWalletAdapter(),
    new SolflareWalletAdapter(),
];

export default function App() {
    return (
        <ThemeProvider attribute="class" defaultTheme="dark">
            <ConnectionProvider endpoint="https://api.mainnet-beta.solana.com">
                <WalletProvider wallets={wallets} autoConnect>
                    <WalletModalProvider>
                        <div className="min-h-screen bg-gradient-to-br from-gray-900 via-purple-900 to-violet-900 text-white">
                            {/* Header */}
                            <header className="border-b border-gray-800 bg-black/20 backdrop-blur-sm">
                                <div className="container mx-auto px-4 py-4">
                                    <div className="flex items-center justify-between">
                                        <div className="flex items-center space-x-4">
                                            <h1 className="text-2xl font-bold bg-gradient-to-r from-purple-400 to-pink-400 bg-clip-text text-transparent">
                                                MRX DeFi
                                            </h1>
                                            <span className="text-sm text-gray-400">Private Financial System</span>
                                        </div>
                                        <WalletMultiButton className="!bg-gradient-to-r from-purple-600 to-pink-600 hover:from-purple-700 hover:to-pink-700" />
                                    </div>
                                </div>
                            </header>

                            {/* Navigation */}
                            <nav className="border-b border-gray-800 bg-black/10">
                                <div className="container mx-auto px-4">
                                    <div className="flex space-x-1">
                                        {[
                                            { id: 'dashboard', name: 'Dashboard', icon: '📊' },
                                            { id: 'mining', name: 'Private Mining', icon: '⛏️' },
                                            { id: 'flash-loan', name: 'Flash Loan', icon: '⚡' },
                                            { id: 'liquidity', name: 'Liquidity', icon: '💧' },
                                            { id: 'wallet', name: 'Wallet Manager', icon: '👛' },
                                            { id: 'users', name: 'Users', icon: '👥' },
                                        ].map((tab) => (
                                            <button
                                                key={tab.id}
                                                onClick={() => setActiveTab(tab.id)}
                                                className={`flex items-center space-x-2 px-4 py-3 text-sm font-medium rounded-t-lg transition-colors ${
                                                    activeTab === tab.id
                                                        ? 'bg-purple-600/20 text-purple-400 border-b-2 border-purple-400'
                                                        : 'text-gray-400 hover:text-white hover:bg-gray-800/50'
                                                }`}
                                            >
                                                <span>{tab.icon}</span>
                                                <span>{tab.name}</span>
                                            </button>
                                        ))}
                                    </div>
                                </div>
                            </nav>

                            {/* Main Content */}
                            <main className="container mx-auto px-4 py-6">
                                {activeTab === 'dashboard' && <Dashboard />}
                                {activeTab === 'mining' && <PrivateMining />}
                                {activeTab === 'flash-loan' && <FlashLoan />}
                                {activeTab === 'liquidity' && <Liquidity />}
                                {activeTab === 'wallet' && <WalletManager />}
                                {activeTab === 'users' && <UserManagement />}
                            </main>

                            <Toaster position="bottom-right" />
                        </div>
                    </WalletModalProvider>
                </WalletProvider>
            </ConnectionProvider>
        </ThemeProvider>
    );
}