'use client';

interface ShieldedPoolStatsProps {
  pools: {
    sapling: number;
    orchard: number;
  };
}

export default function ShieldedPoolStats({ pools }: ShieldedPoolStatsProps) {
  const total = pools.sapling + pools.orchard;

  return (
    <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg p-6 h-full">
      <h2 className="text-xl font-semibold text-zinc-900 dark:text-zinc-50 mb-4 flex items-center gap-2">
        <span>🛡️</span>
        <span>Shielded Pools</span>
      </h2>

      <div className="space-y-4">
        <div className="bg-purple-50 dark:bg-purple-900/20 rounded-lg p-4 border border-purple-200 dark:border-purple-800">
          <div className="flex items-center justify-between mb-2">
            <span className="text-sm font-medium text-purple-700 dark:text-purple-300">
              Sapling
            </span>
            <span className="text-lg font-bold text-purple-900 dark:text-purple-100">
              {pools.sapling.toFixed(2)} ZEC
            </span>
          </div>
          <div className="w-full bg-purple-200 dark:bg-purple-900 rounded-full h-2">
            <div
              className="bg-purple-600 dark:bg-purple-400 h-2 rounded-full transition-all"
              style={{ width: `${total > 0 ? (pools.sapling / total) * 100 : 0}%` }}
            />
          </div>
        </div>

        <div className="bg-blue-50 dark:bg-blue-900/20 rounded-lg p-4 border border-blue-200 dark:border-blue-800">
          <div className="flex items-center justify-between mb-2">
            <span className="text-sm font-medium text-blue-700 dark:text-blue-300">
              Orchard
            </span>
            <span className="text-lg font-bold text-blue-900 dark:text-blue-100">
              {pools.orchard.toFixed(2)} ZEC
            </span>
          </div>
          <div className="w-full bg-blue-200 dark:bg-blue-900 rounded-full h-2">
            <div
              className="bg-blue-600 dark:bg-blue-400 h-2 rounded-full transition-all"
              style={{ width: `${total > 0 ? (pools.orchard / total) * 100 : 0}%` }}
            />
          </div>
        </div>

        <div className="pt-4 border-t border-zinc-200 dark:border-zinc-700">
          <div className="flex items-center justify-between">
            <span className="text-sm font-medium text-zinc-600 dark:text-zinc-400">
              Total Shielded
            </span>
            <span className="text-xl font-bold text-zinc-900 dark:text-zinc-50">
              {total.toFixed(2)} ZEC
            </span>
          </div>
        </div>
      </div>
    </div>
  );
}
