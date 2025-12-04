'use client';

import { useState } from 'react';

interface Address {
  id: string;
  address: string;
  label: string;
  type: 'transparent' | 'sapling' | 'orchard';
  balance: number;
  createdAt: number;
  tags: string[];
}

interface AddressCardProps {
  address: Address;
  onDelete: () => void;
}

export default function AddressCard({ address, onDelete }: AddressCardProps) {
  const [copied, setCopied] = useState(false);

  const typeConfig = {
    transparent: {
      color: 'bg-gray-100 dark:bg-gray-900 text-gray-700 dark:text-gray-300 border-gray-300 dark:border-gray-700',
      icon: '📤',
    },
    sapling: {
      color: 'bg-purple-100 dark:bg-purple-900 text-purple-700 dark:text-purple-300 border-purple-300 dark:border-purple-700',
      icon: '🛡️',
    },
    orchard: {
      color: 'bg-blue-100 dark:bg-blue-900 text-blue-700 dark:text-blue-300 border-blue-300 dark:border-blue-700',
      icon: '🌳',
    },
  };

  const config = typeConfig[address.type];

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(address.address);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch (error) {
      console.error('Failed to copy:', error);
    }
  };

  return (
    <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg p-6 hover:shadow-xl transition-shadow">
      {/* Header */}
      <div className="flex items-start justify-between mb-4">
        <div className="flex-1">
          <h3 className="text-lg font-semibold text-zinc-900 dark:text-zinc-50 mb-1">
            {address.label}
          </h3>
          <div className={`inline-flex items-center gap-1 px-2 py-1 rounded text-xs font-medium border ${config.color}`}>
            <span>{config.icon}</span>
            <span>{address.type}</span>
          </div>
        </div>
        <button
          onClick={onDelete}
          className="text-red-500 hover:text-red-700 dark:text-red-400 dark:hover:text-red-300 transition-colors"
        >
          <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
          </svg>
        </button>
      </div>

      {/* Address */}
      <div className="mb-4">
        <div className="bg-zinc-50 dark:bg-zinc-900 rounded-lg p-3">
          <p className="text-xs font-mono text-zinc-600 dark:text-zinc-400 break-all mb-2">
            {address.address}
          </p>
          <button
            onClick={handleCopy}
            className="text-xs text-blue-600 dark:text-blue-400 hover:underline flex items-center gap-1"
          >
            {copied ? (
              <>
                <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
                </svg>
                Copied!
              </>
            ) : (
              <>
                <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z" />
                </svg>
                Copy Address
              </>
            )}
          </button>
        </div>
      </div>

      {/* Balance */}
      <div className="mb-4">
        <p className="text-sm text-zinc-500 dark:text-zinc-400 mb-1">Balance</p>
        <p className="text-2xl font-bold text-zinc-900 dark:text-zinc-50">
          {address.balance.toFixed(4)} ZEC
        </p>
      </div>

      {/* Tags */}
      {address.tags.length > 0 && (
        <div className="flex flex-wrap gap-2 mb-4">
          {address.tags.map((tag) => (
            <span
              key={tag}
              className="px-2 py-1 bg-zinc-100 dark:bg-zinc-700 text-zinc-600 dark:text-zinc-300 text-xs rounded"
            >
              {tag}
            </span>
          ))}
        </div>
      )}

      {/* Created Date */}
      <p className="text-xs text-zinc-400 dark:text-zinc-500">
        Created {new Date(address.createdAt).toLocaleDateString()}
      </p>
    </div>
  );
}
