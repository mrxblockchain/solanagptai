// app/src/components/SettingsPanel.tsx
import React, { useState, useEffect } from 'react';
import { useWallet } from '@solana/wallet-adapter-react';

interface Settings {
  theme: 'dark' | 'light';
  notifications: boolean;
  autoConnect: boolean;
  slippage: string;
  deadline: string;
  rpcEndpoint: string;
  mining: {
    autoMine: boolean;
    miningInterval: number;
    maxDifficulty: number;
  };
  flashLoan: {
    maxLoanAmount: string;
    feePercentage: string;
    autoExecute: boolean;
  };
  raydium: {
    defaultSlippage: string;
    preferredFeeTier: number;
  };
}

const SettingsPanel: React.FC = () => {
  const { publicKey, disconnect } = useWallet();
  const [settings, setSettings] = useState<Settings>({
    theme: 'dark',
    notifications: true,
    autoConnect: true,
    slippage: '0.5',
    deadline: '30',
    rpcEndpoint: 'https://api.mainnet-beta.solana.com',
    mining: {
      autoMine: false,
      miningInterval: 24,
      maxDifficulty: 1000000,
    },
    flashLoan: {
      maxLoanAmount: '100000',
      feePercentage: '0.1',
      autoExecute: false,
    },
    raydium: {
      defaultSlippage: '0.5',
      preferredFeeTier: 1,
    },
  });

  useEffect(() => {
    // Load settings from localStorage
    const savedSettings = localStorage.getItem('defi-settings');
    if (savedSettings) {
      setSettings(JSON.parse(savedSettings));
    }
  }, []);

  const handleSettingChange = (key: keyof Settings, value: any) => {
    setSettings(prev => ({ ...prev, [key]: value }));
  };

  const handleNestedSettingChange = (parent: keyof Settings, key: string, value: any) => {
    setSettings(prev => ({
      ...prev,
      [parent]: { ...prev[parent as keyof typeof prev], [key]: value }
    }));
  };

  const handleSaveSettings = () => {
    localStorage.setItem('defi-settings', JSON.stringify(settings));
    alert('Settings saved successfully!');
  };

  const handleResetSettings = () => {
    const defaultSettings: Settings = {
      theme: 'dark',
      notifications: true,
      autoConnect: true,
      slippage: '0.5',
      deadline: '30',
      rpcEndpoint: 'https://api.mainnet-beta.solana.com',
      mining: {
        autoMine: false,
        miningInterval: 24,
        maxDifficulty: 1000000,
      },
      flashLoan: {
        maxLoanAmount: '100000',
        feePercentage: '0.1',
        autoExecute: false,
      },
      raydium: {
        defaultSlippage: '0.5',
        preferredFeeTier: 1,
      },
    };
    setSettings(defaultSettings);
    localStorage.setItem('defi-settings', JSON.stringify(defaultSettings));
    alert('Settings reset to defaults!');
  };

  const handleExportSettings = () => {
    const dataStr = JSON.stringify(settings, null, 2);
    const dataUri = 'data:application/json;charset=utf-8,'+ encodeURIComponent(dataStr);
    const exportFileDefaultName = 'defi-settings.json';
    
    const linkElement = document.createElement('a');
    linkElement.setAttribute('href', dataUri);
    linkElement.setAttribute('download', exportFileDefaultName);
    linkElement.click();
  };

  const handleImportSettings = (event: React.ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    if (file) {
      const reader = new FileReader();
      reader.onload = (e) => {
        try {
          const importedSettings = JSON.parse(e.target?.result as string);
          setSettings(importedSettings);
          localStorage.setItem('defi-settings', JSON.stringify(importedSettings));
          alert('Settings imported successfully!');
        } catch (error) {
          alert('Error importing settings. Please check the file format.');
        }
      };
      reader.readAsText(file);
    }
  };

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold">Settings</h2>
        <p className="text-gray-400">Customize your DeFi experience</p>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        {/* General Settings */}
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <h3 className="text-lg font-semibold mb-4">General</h3>
          <div className="space-y-4">
            <div className="flex items-center justify-between">
              <div>
                <p className="font-medium">Theme</p>
                <p className="text-sm text-gray-400">Choose your preferred theme</p>
              </div>
              <select
                value={settings.theme}
                onChange={(e) => handleSettingChange('theme', e.target.value)}
                className="bg-gray-900 border border-gray-700 rounded px-3 py-2 text-sm"
              >
                <option value="dark">Dark</option>
                <option value="light">Light</option>
              </select>
            </div>

            <div className="flex items-center justify-between">
              <div>
                <p className="font-medium">Notifications</p>
                <p className="text-sm text-gray-400">Receive notifications</p>
              </div>
              <label className="relative inline-flex items-center cursor-pointer">
                <input
                  type="checkbox"
                  checked={settings.notifications}
                  onChange={(e) => handleSettingChange('notifications', e.target.checked)}
                  className="sr-only peer"
                />
                <div className="w-11 h-6 bg-gray-700 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-purple-600"></div>
              </label>
            </div>

            <div className="flex items-center justify-between">
              <div>
                <p className="font-medium">Auto Connect</p>
                <p className="text-sm text-gray-400">Connect wallet on load</p>
              </div>
              <label className="relative inline-flex items-center cursor-pointer">
                <input
                  type="checkbox"
                  checked={settings.autoConnect}
                  onChange={(e) => handleSettingChange('autoConnect', e.target.checked)}
                  className="sr-only peer"
                />
                <div className="w-11 h-6 bg-gray-700 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-purple-600"></div>
              </label>
            </div>

            <div>
              <label className="block text-sm font-medium mb-2">RPC Endpoint</label>
              <input
                type="text"
                value={settings.rpcEndpoint}
                onChange={(e) => handleSettingChange('rpcEndpoint', e.target.value)}
                className="w-full bg-gray-900 border border-gray-700 rounded px-3 py-2 text-sm"
                placeholder="RPC URL"
              />
            </div>
          </div>
        </div>

        {/* Trading Settings */}
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <h3 className="text-lg font-semibold mb-4">Trading</h3>
          <div className="space-y-4">
            <div>
              <label className="block text-sm font-medium mb-2">Default Slippage (%)</label>
              <input
                type="number"
                value={settings.slippage}
                onChange={(e) => handleSettingChange('slippage', e.target.value)}
                className="w-full bg-gray-900 border border-gray-700 rounded px-3 py-2 text-sm"
                step="0.1"
                min="0"
                max="100"
              />
            </div>

            <div>
              <label className="block text-sm font-medium mb-2">Transaction Deadline (minutes)</label>
              <input
                type="number"
                value={settings.deadline}
                onChange={(e) => handleSettingChange('deadline', e.target.value)}
                className="w-full bg-gray-900 border border-gray-700 rounded px-3 py-2 text-sm"
                min="1"
                max="1440"
              />
            </div>

            <div>
              <label className="block text-sm font-medium mb-2">Raydium Default Slippage (%)</label>
              <input
                type="number"
                value={settings.raydium.defaultSlippage}
                onChange={(e) => handleNestedSettingChange('raydium', 'defaultSlippage', e.target.value)}
                className="w-full bg-gray-900 border border-gray-700 rounded px-3 py-2 text-sm"
                step="0.1"
                min="0"
                max="100"
              />
            </div>

            <div>
              <label className="block text-sm font-medium mb-2">Raydium Fee Tier</label>
              <select
                value={settings.raydium.preferredFeeTier}
                onChange={(e) => handleNestedSettingChange('raydium', 'preferredFeeTier', parseInt(e.target.value))}
                className="w-full bg-gray-900 border border-gray-700 rounded px-3 py-2 text-sm"
              >
                <option value={1}>Tier 1 (0.25%)</option>
                <option value={2}>Tier 2 (0.30%)</option>
                <option value={3}>Tier 3 (0.35%)</option>
              </select>
            </div>
          </div>
        </div>

        {/* Mining Settings */}
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <h3 className="text-lg font-semibold mb-4">Mining</h3>
          <div className="space-y-4">
            <div className="flex items-center justify-between">
              <div>
                <p className="font-medium">Auto Mining</p>
                <p className="text-sm text-gray-400">Automatically mine tokens</p>
              </div>
              <label className="relative inline-flex items-center cursor-pointer">
                <input
                  type="checkbox"
                  checked={settings.mining.autoMine}
                  onChange={(e) => handleNestedSettingChange('mining', 'autoMine', e.target.checked)}
                  className="sr-only peer"
                />
                <div className="w-11 h-6 bg-gray-700 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-purple-600"></div>
              </label>
            </div>

            <div>
              <label className="block text-sm font-medium mb-2">Mining Interval (hours)</label>
              <input
                type="number"
                value={settings.mining.miningInterval}
                onChange={(e) => handleNestedSettingChange('mining', 'miningInterval', parseInt(e.target.value))}
                className="w-full bg-gray-900 border border-gray-700 rounded px-3 py-2 text-sm"
                min="1"
                max="168"
              />
            </div>

            <div>
              <label className="block text-sm font-medium mb-2">Max Difficulty</label>
              <input
                type="number"
                value={settings.mining.maxDifficulty}
                onChange={(e) => handleNestedSettingChange('mining', 'maxDifficulty', parseInt(e.target.value))}
                className="w-full bg-gray-900 border border-gray-700 rounded px-3 py-2 text-sm"
                min="1"
              />
            </div>
          </div>
        </div>

        {/* Flash Loan Settings */}
        <div className="bg-gray-800/50 backdrop-blur-sm rounded-lg p-6 border border-gray-700">
          <h3 className="text-lg font-semibold mb-4">Flash Loan</h3>
          <div className="space-y-4">
            <div>
              <label className="block text-sm font-medium mb-2">Max Loan Amount (SOL)</label>
              <input
                type="number"
                value={settings.flashLoan.maxLoanAmount}
                onChange={(e) => handleNestedSettingChange('flashLoan', 'maxLoanAmount', e.target.value)}
                className="w-full bg-gray-900 border border-gray-700 rounded px-3 py-2 text-sm"
                min="1"
              />
            </div>

            <div>
              <label className="block text-sm font-medium mb-2">Fee Percentage (%)</label>
              <input
                type="number"
                value={settings.flashLoan.feePercentage}
                onChange={(e) => handleNestedSettingChange('flashLoan', 'feePercentage', e.target.value)}
                className="w-full bg-gray-900 border border-gray-700 rounded px-3 py-2 text-sm"
                step="0.01"
                min="0"
                max="100"
              />
            </div>

            <div className="flex items-center justify-between">
              <div>
                <p className="font-medium">Auto Execute</p>
                <p className="text-sm text-gray-400">Execute flash loans automatically</p>
              </div>
              <label className="relative inline-flex items-center cursor-pointer">
                <input
                  type="checkbox"
                  checked={settings.flashLoan.autoExecute}
                  onChange={(e) => handleNestedSettingChange('flashLoan', 'autoExecute', e.target.checked)}
                  className="sr-only peer"
                />
                <div className="w-11 h-6 bg-gray-700 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-purple-600"></div>
              </label>
            </div>
          </div>
        </div>
      </div>

      {/* Action Buttons */}
      <div className="flex flex-wrap gap-4">
        <button
          onClick={handleSaveSettings}
          className="px-6 py-3 bg-gradient-to-r from-purple-600 to-pink-600 hover:from-purple-700 hover:to-pink-700 rounded-lg font-semibold transition-colors"
        >
          Save Settings
        </button>
        
        <button
          onClick={handleResetSettings}
          className="px-6 py-3 bg-gray-700 hover:bg-gray-600 rounded-lg font-semibold transition-colors"
        >
          Reset to Defaults
        </button>

        <button
          onClick={handleExportSettings}
          className="px-6 py-3 bg-blue-600 hover:bg-blue-700 rounded-lg font-semibold transition-colors"
        >
          Export Settings
        </button>

        <label className="px-6 py-3 bg-green-600 hover:bg-green-700 rounded-lg font-semibold transition-colors cursor-pointer">
          Import Settings
          <input
            type="file"
            accept=".json"
            onChange={handleImportSettings}
            className="hidden"
          />
        </label>

        {publicKey && (
          <button
            onClick={disconnect}
            className="px-6 py-3 bg-red-600 hover:bg-red-700 rounded-lg font-semibold transition-colors"
          >
            Disconnect Wallet
          </button>
        )}
      </div>
    </div>
  );
};

export default SettingsPanel;