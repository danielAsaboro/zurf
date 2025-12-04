'use client';

import { useState } from 'react';
import TransactionDecoder from '@/components/TransactionDecoder';
import TransactionVisualizer from '@/components/TransactionVisualizer';

export default function InspectorPage() {
  const [transactionData, setTransactionData] = useState<any>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleDecode = async (input: string) => {
    setLoading(true);
    setError(null);

    try {
      const response = await fetch('/api/transaction/decode', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ input }),
      });

      if (!response.ok) {
        throw new Error(`Failed to decode: ${response.statusText}`);
      }

      const data = await response.json();
      setTransactionData(data);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Unknown error occurred');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="min-h-screen bg-gradient-to-br from-zinc-50 to-zinc-100 dark:from-zinc-900 dark:to-black">
      <div className="container mx-auto px-4 py-8">
        {/* Header */}
        <div className="mb-8">
          <h1 className="text-4xl font-bold text-zinc-900 dark:text-zinc-50 mb-2">
            Transaction Inspector
          </h1>
          <p className="text-lg text-zinc-600 dark:text-zinc-400">
            Decode and visualize Zcash shielded transactions
          </p>
        </div>

        {/* Input Section */}
        <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg p-6 mb-6">
          <TransactionDecoder onDecode={handleDecode} loading={loading} />

          {error && (
            <div className="mt-4 p-4 bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-lg">
              <p className="text-red-800 dark:text-red-200 font-medium">Error:</p>
              <p className="text-red-600 dark:text-red-400 mt-1">{error}</p>
            </div>
          )}
        </div>

        {/* Visualization Section */}
        {transactionData && (
          <div className="space-y-6">
            <TransactionVisualizer data={transactionData} />
          </div>
        )}

        {/* Help Text */}
        {!transactionData && !loading && (
          <div className="bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-800 rounded-lg p-6">
            <h3 className="text-lg font-semibold text-blue-900 dark:text-blue-100 mb-2">
              Getting Started
            </h3>
            <ul className="text-blue-800 dark:text-blue-200 space-y-2 list-disc list-inside">
              <li>Paste a transaction hash (txid) or raw transaction hex</li>
              <li>View detailed breakdown of inputs, outputs, and proofs</li>
              <li>Visualize the flow of funds through shielded pools</li>
              <li>Inspect memo fields, nullifiers, and note commitments</li>
            </ul>
          </div>
        )}
      </div>
    </div>
  );
}
