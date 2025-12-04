'use client';

import { useState, useEffect } from 'react';
import Link from 'next/link';

interface Transaction {
  txid: string;
  type: 'transparent' | 'shielded' | 'mixed';
  direction: 'sent' | 'received';
  amount: number;
  timestamp: number;
  confirmations: number;
  blockHeight: number;
  memo?: string;
}

export default function HistoryPage() {
  const [transactions, setTransactions] = useState<Transaction[]>([]);
  const [loading, setLoading] = useState(true);
  const [filter, setFilter] = useState<'all' | 'sent' | 'received'>('all');
  const [searchTerm, setSearchTerm] = useState('');

  useEffect(() => {
    loadTransactions();
  }, []);

  const loadTransactions = async () => {
    try {
      const response = await fetch('/api/transactions/history');

      if (!response.ok) {
        throw new Error('Failed to load transactions');
      }

      const data = await response.json();
      setTransactions(data.transactions || []);
    } catch (error) {
      console.error('Error loading transactions:', error);
      // Load mock data for demo
      setTransactions(getMockTransactions());
    } finally {
      setLoading(false);
    }
  };

  const filteredTransactions = transactions
    .filter((tx) => filter === 'all' || tx.direction === filter)
    .filter(
      (tx) =>
        searchTerm === '' ||
        tx.txid.toLowerCase().includes(searchTerm.toLowerCase()) ||
        tx.memo?.toLowerCase().includes(searchTerm.toLowerCase())
    );

  const totalSent = transactions
    .filter((tx) => tx.direction === 'sent')
    .reduce((sum, tx) => sum + tx.amount, 0);

  const totalReceived = transactions
    .filter((tx) => tx.direction === 'received')
    .reduce((sum, tx) => sum + tx.amount, 0);

  if (loading) {
    return (
      <div className="min-h-screen bg-gradient-to-br from-zinc-50 to-zinc-100 dark:from-zinc-900 dark:to-black flex items-center justify-center">
        <div className="text-center">
          <div className="animate-spin h-12 w-12 border-4 border-blue-500 border-t-transparent rounded-full mx-auto mb-4"></div>
          <p className="text-zinc-600 dark:text-zinc-400">Loading transaction history...</p>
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
            Transaction History
          </h1>
          <p className="text-lg text-zinc-600 dark:text-zinc-400">
            View and search your transaction history
          </p>
        </div>

        {/* Stats */}
        <div className="grid grid-cols-1 md:grid-cols-3 gap-6 mb-6">
          <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg p-6">
            <p className="text-sm text-zinc-500 dark:text-zinc-400 mb-1">Total Transactions</p>
            <p className="text-3xl font-bold text-zinc-900 dark:text-zinc-50">{transactions.length}</p>
          </div>
          <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg p-6">
            <p className="text-sm text-zinc-500 dark:text-zinc-400 mb-1">Total Sent</p>
            <p className="text-3xl font-bold text-red-600 dark:text-red-400">
              -{totalSent.toFixed(4)} ZEC
            </p>
          </div>
          <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg p-6">
            <p className="text-sm text-zinc-500 dark:text-zinc-400 mb-1">Total Received</p>
            <p className="text-3xl font-bold text-green-600 dark:text-green-400">
              +{totalReceived.toFixed(4)} ZEC
            </p>
          </div>
        </div>

        {/* Search and Filter */}
        <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg p-6 mb-6">
          <div className="flex flex-col md:flex-row gap-4">
            <div className="flex-1">
              <input
                type="text"
                placeholder="Search by transaction ID or memo..."
                value={searchTerm}
                onChange={(e) => setSearchTerm(e.target.value)}
                className="w-full px-4 py-2 rounded-lg border border-zinc-300 dark:border-zinc-600 bg-white dark:bg-zinc-900 text-zinc-900 dark:text-zinc-100 focus:ring-2 focus:ring-blue-500"
              />
            </div>
            <div className="flex gap-2">
              {(['all', 'sent', 'received'] as const).map((type) => (
                <button
                  key={type}
                  onClick={() => setFilter(type)}
                  className={`px-4 py-2 rounded-lg font-medium transition-colors ${
                    filter === type
                      ? 'bg-blue-600 text-white'
                      : 'bg-zinc-100 dark:bg-zinc-700 text-zinc-600 dark:text-zinc-400 hover:bg-zinc-200 dark:hover:bg-zinc-600'
                  }`}
                >
                  {type.charAt(0).toUpperCase() + type.slice(1)}
                </button>
              ))}
            </div>
          </div>
        </div>

        {/* Transaction List */}
        {filteredTransactions.length === 0 ? (
          <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg p-12 text-center">
            <span className="text-6xl mb-4 block">📭</span>
            <h3 className="text-xl font-semibold text-zinc-900 dark:text-zinc-50 mb-2">
              {searchTerm || filter !== 'all' ? 'No transactions found' : 'No transactions yet'}
            </h3>
            <p className="text-zinc-600 dark:text-zinc-400">
              {searchTerm || filter !== 'all'
                ? 'Try adjusting your search or filter'
                : 'Transactions will appear here once you start using the network'}
            </p>
          </div>
        ) : (
          <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg overflow-hidden">
            <div className="overflow-x-auto">
              <table className="w-full">
                <thead className="bg-zinc-50 dark:bg-zinc-900 border-b border-zinc-200 dark:border-zinc-700">
                  <tr>
                    <th className="px-6 py-3 text-left text-xs font-medium text-zinc-500 dark:text-zinc-400 uppercase tracking-wider">
                      Transaction
                    </th>
                    <th className="px-6 py-3 text-left text-xs font-medium text-zinc-500 dark:text-zinc-400 uppercase tracking-wider">
                      Type
                    </th>
                    <th className="px-6 py-3 text-left text-xs font-medium text-zinc-500 dark:text-zinc-400 uppercase tracking-wider">
                      Amount
                    </th>
                    <th className="px-6 py-3 text-left text-xs font-medium text-zinc-500 dark:text-zinc-400 uppercase tracking-wider">
                      Date
                    </th>
                    <th className="px-6 py-3 text-left text-xs font-medium text-zinc-500 dark:text-zinc-400 uppercase tracking-wider">
                      Status
                    </th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-zinc-200 dark:divide-zinc-700">
                  {filteredTransactions.map((tx) => (
                    <TransactionRow key={tx.txid} transaction={tx} />
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

function TransactionRow({ transaction }: { transaction: Transaction }) {
  const typeConfig = {
    transparent: { color: 'text-gray-600 dark:text-gray-400', icon: '📤' },
    shielded: { color: 'text-purple-600 dark:text-purple-400', icon: '🛡️' },
    mixed: { color: 'text-blue-600 dark:text-blue-400', icon: '🔀' },
  };

  const config = typeConfig[transaction.type];
  const isSent = transaction.direction === 'sent';

  return (
    <tr className="hover:bg-zinc-50 dark:hover:bg-zinc-700 transition-colors">
      <td className="px-6 py-4">
        <Link
          href={`/inspector?tx=${transaction.txid}`}
          className="text-blue-600 dark:text-blue-400 hover:underline font-mono text-sm"
        >
          {transaction.txid.substring(0, 16)}...
        </Link>
        {transaction.memo && (
          <p className="text-xs text-zinc-500 dark:text-zinc-400 mt-1">
            Memo: {transaction.memo}
          </p>
        )}
      </td>
      <td className="px-6 py-4">
        <span className={`flex items-center gap-1 ${config.color}`}>
          <span>{config.icon}</span>
          <span className="text-sm">{transaction.type}</span>
        </span>
      </td>
      <td className="px-6 py-4">
        <span
          className={`font-bold ${
            isSent ? 'text-red-600 dark:text-red-400' : 'text-green-600 dark:text-green-400'
          }`}
        >
          {isSent ? '-' : '+'}{transaction.amount.toFixed(4)} ZEC
        </span>
      </td>
      <td className="px-6 py-4 text-sm text-zinc-600 dark:text-zinc-400">
        {new Date(transaction.timestamp).toLocaleString()}
      </td>
      <td className="px-6 py-4">
        <span
          className={`px-2 py-1 text-xs font-medium rounded ${
            transaction.confirmations >= 6
              ? 'bg-green-100 dark:bg-green-900 text-green-800 dark:text-green-200'
              : 'bg-yellow-100 dark:bg-yellow-900 text-yellow-800 dark:text-yellow-200'
          }`}
        >
          {transaction.confirmations} conf{transaction.confirmations !== 1 ? 's' : ''}
        </span>
      </td>
    </tr>
  );
}

function getMockTransactions(): Transaction[] {
  const now = Date.now();

  return [
    {
      txid: 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855',
      type: 'shielded',
      direction: 'sent',
      amount: 2.5,
      timestamp: now - 3600000,
      confirmations: 12,
      blockHeight: 1420,
      memo: 'Payment for services',
    },
    {
      txid: '3a7bd3e2f4c1a9b8d6e5f3c2b1a0987654321fedcba9876543210fedcba98765',
      type: 'mixed',
      direction: 'received',
      amount: 10.0,
      timestamp: now - 7200000,
      confirmations: 24,
      blockHeight: 1415,
    },
    {
      txid: 'abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890',
      type: 'transparent',
      direction: 'sent',
      amount: 0.5,
      timestamp: now - 10800000,
      confirmations: 36,
      blockHeight: 1410,
    },
    {
      txid: '1234567890abcdef1234567890abcdef1234567890abcdef1234567890abcdef',
      type: 'shielded',
      direction: 'received',
      amount: 5.25,
      timestamp: now - 14400000,
      confirmations: 48,
      blockHeight: 1405,
      memo: 'Test transaction',
    },
  ];
}
