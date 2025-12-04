'use client';

import { useState, useEffect } from 'react';
import NetworkStatus from '@/components/NetworkStatus';
import TransactionFeed from '@/components/TransactionFeed';
import ShieldedPoolStats from '@/components/ShieldedPoolStats';
import BlockChart from '@/components/BlockChart';

interface NetworkData {
  nodeStatus: {
    connected: boolean;
    blockHeight: number;
    peers: number;
    sync: number;
    mempoolSize: number;
  };
  shieldedPools: {
    sapling: number;
    orchard: number;
  };
  recentTransactions: any[];
  blocks: any[];
}

export default function MonitorPage() {
  const [networkData, setNetworkData] = useState<NetworkData | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    fetchNetworkData();

    // Poll for updates every 5 seconds
    const interval = setInterval(fetchNetworkData, 5000);

    return () => clearInterval(interval);
  }, []);

  const fetchNetworkData = async () => {
    try {
      const response = await fetch('/api/network/status');

      if (!response.ok) {
        throw new Error('Failed to fetch network data');
      }

      const data = await response.json();
      setNetworkData(data);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Unknown error');
    } finally {
      setLoading(false);
    }
  };

  if (loading) {
    return (
      <div className="min-h-screen bg-gradient-to-br from-zinc-50 to-zinc-100 dark:from-zinc-900 dark:to-black flex items-center justify-center">
        <div className="text-center">
          <div className="animate-spin h-12 w-12 border-4 border-blue-500 border-t-transparent rounded-full mx-auto mb-4"></div>
          <p className="text-zinc-600 dark:text-zinc-400">Loading network data...</p>
        </div>
      </div>
    );
  }

  if (error && !networkData) {
    return (
      <div className="min-h-screen bg-gradient-to-br from-zinc-50 to-zinc-100 dark:from-zinc-900 dark:to-black flex items-center justify-center p-4">
        <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg p-8 max-w-md">
          <div className="text-center">
            <span className="text-6xl mb-4 block">⚠️</span>
            <h2 className="text-2xl font-bold text-zinc-900 dark:text-zinc-50 mb-2">
              Connection Error
            </h2>
            <p className="text-zinc-600 dark:text-zinc-400 mb-4">
              {error}
            </p>
            <p className="text-sm text-zinc-500 dark:text-zinc-500">
              Make sure your local network is running with <code className="bg-zinc-100 dark:bg-zinc-700 px-2 py-1 rounded">zecdev start</code>
            </p>
            <button
              onClick={fetchNetworkData}
              className="mt-6 px-6 py-2 bg-blue-600 hover:bg-blue-700 text-white font-medium rounded-lg transition-colors"
            >
              Retry
            </button>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-gradient-to-br from-zinc-50 to-zinc-100 dark:from-zinc-900 dark:to-black">
      <div className="container mx-auto px-4 py-8">
        {/* Header */}
        <div className="mb-8">
          <h1 className="text-4xl font-bold text-zinc-900 dark:text-zinc-50 mb-2">
            Network Monitor
          </h1>
          <p className="text-lg text-zinc-600 dark:text-zinc-400">
            Real-time view of your local Zcash network
          </p>
        </div>

        {/* Error Banner (if connection issues while data exists) */}
        {error && networkData && (
          <div className="mb-6 bg-yellow-50 dark:bg-yellow-900/20 border border-yellow-200 dark:border-yellow-800 rounded-lg p-4">
            <p className="text-yellow-800 dark:text-yellow-200">
              ⚠️ Connection issues detected. Showing last known state.
            </p>
          </div>
        )}

        {networkData && (
          <div className="space-y-6">
            {/* Top Row: Status and Pools */}
            <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
              <div className="lg:col-span-2">
                <NetworkStatus status={networkData.nodeStatus} />
              </div>
              <div>
                <ShieldedPoolStats pools={networkData.shieldedPools} />
              </div>
            </div>

            {/* Middle Row: Block Chart */}
            <div>
              <BlockChart blocks={networkData.blocks} />
            </div>

            {/* Bottom Row: Transaction Feed */}
            <div>
              <TransactionFeed transactions={networkData.recentTransactions} />
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
