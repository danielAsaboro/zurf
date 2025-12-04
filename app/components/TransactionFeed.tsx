'use client';

import Link from 'next/link';

interface Transaction {
  txid: string;
  type: 'transparent' | 'shielded' | 'mixed';
  amount: number;
  timestamp: number;
  confirmations: number;
}

interface TransactionFeedProps {
  transactions: Transaction[];
}

export default function TransactionFeed({ transactions }: TransactionFeedProps) {
  return (
    <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg p-6">
      <h2 className="text-xl font-semibold text-zinc-900 dark:text-zinc-50 mb-4 flex items-center gap-2">
        <span>📡</span>
        <span>Live Transaction Feed</span>
      </h2>

      {transactions.length === 0 ? (
        <div className="text-center py-12">
          <span className="text-6xl mb-4 block">💤</span>
          <p className="text-zinc-500 dark:text-zinc-400">
            No recent transactions. The network is quiet.
          </p>
        </div>
      ) : (
        <div className="space-y-3 max-h-[500px] overflow-y-auto">
          {transactions.map((tx) => (
            <TransactionCard key={tx.txid} transaction={tx} />
          ))}
        </div>
      )}
    </div>
  );
}

function TransactionCard({ transaction }: { transaction: Transaction }) {
  const typeColors = {
    transparent: 'bg-gray-100 dark:bg-gray-900 text-gray-700 dark:text-gray-300',
    shielded: 'bg-purple-100 dark:bg-purple-900 text-purple-700 dark:text-purple-300',
    mixed: 'bg-blue-100 dark:bg-blue-900 text-blue-700 dark:text-blue-300',
  };

  const typeIcons = {
    transparent: '📤',
    shielded: '🛡️',
    mixed: '🔀',
  };

  const timeAgo = getTimeAgo(transaction.timestamp);

  return (
    <Link
      href={`/inspector?tx=${transaction.txid}`}
      className="block bg-zinc-50 dark:bg-zinc-900 rounded-lg p-4 hover:bg-zinc-100 dark:hover:bg-zinc-800 transition-colors"
    >
      <div className="flex items-start justify-between gap-4">
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2 mb-2">
            <span className={`px-2 py-1 rounded text-xs font-medium ${typeColors[transaction.type]}`}>
              {typeIcons[transaction.type]} {transaction.type}
            </span>
            <span className="text-sm font-bold text-zinc-900 dark:text-zinc-50">
              {transaction.amount.toFixed(4)} ZEC
            </span>
          </div>
          <p className="text-xs font-mono text-zinc-500 dark:text-zinc-400 truncate">
            {transaction.txid}
          </p>
        </div>
        <div className="text-right text-sm">
          <p className="text-zinc-600 dark:text-zinc-400">{timeAgo}</p>
          <p className="text-xs text-zinc-500 dark:text-zinc-500">
            {transaction.confirmations} conf{transaction.confirmations !== 1 ? 's' : ''}
          </p>
        </div>
      </div>
    </Link>
  );
}

function getTimeAgo(timestamp: number): string {
  const seconds = Math.floor((Date.now() - timestamp) / 1000);

  if (seconds < 60) return `${seconds}s ago`;
  if (seconds < 3600) return `${Math.floor(seconds / 60)}m ago`;
  if (seconds < 86400) return `${Math.floor(seconds / 3600)}h ago`;
  return `${Math.floor(seconds / 86400)}d ago`;
}
