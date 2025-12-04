'use client';

interface Block {
  height: number;
  timestamp: number;
  txCount: number;
  size: number;
}

interface BlockChartProps {
  blocks: Block[];
}

export default function BlockChart({ blocks }: BlockChartProps) {
  if (!blocks || blocks.length === 0) {
    return (
      <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg p-6">
        <h2 className="text-xl font-semibold text-zinc-900 dark:text-zinc-50 mb-4 flex items-center gap-2">
          <span>📊</span>
          <span>Block Production (24h)</span>
        </h2>
        <div className="text-center py-12">
          <p className="text-zinc-500 dark:text-zinc-400">No block data available</p>
        </div>
      </div>
    );
  }

  const maxTxCount = Math.max(...blocks.map(b => b.txCount), 1);

  return (
    <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg p-6">
      <h2 className="text-xl font-semibold text-zinc-900 dark:text-zinc-50 mb-4 flex items-center gap-2">
        <span>📊</span>
        <span>Block Production (Recent)</span>
      </h2>

      <div className="flex items-end justify-between gap-1 h-48">
        {blocks.map((block) => {
          const heightPercent = (block.txCount / maxTxCount) * 100;

          return (
            <div
              key={block.height}
              className="flex-1 flex flex-col items-center justify-end group relative"
            >
              <div
                className="w-full bg-blue-500 dark:bg-blue-400 rounded-t hover:bg-blue-600 dark:hover:bg-blue-500 transition-all cursor-pointer"
                style={{ height: `${Math.max(heightPercent, 5)}%` }}
              >
                {/* Tooltip */}
                <div className="opacity-0 group-hover:opacity-100 absolute bottom-full left-1/2 transform -translate-x-1/2 mb-2 px-3 py-2 bg-zinc-900 dark:bg-zinc-700 text-white text-xs rounded shadow-lg whitespace-nowrap z-10 transition-opacity">
                  <p className="font-bold">Block {block.height}</p>
                  <p>{block.txCount} transaction{block.txCount !== 1 ? 's' : ''}</p>
                  <p>{(block.size / 1024).toFixed(1)} KB</p>
                </div>
              </div>
            </div>
          );
        })}
      </div>

      <div className="mt-4 flex items-center justify-between text-sm text-zinc-500 dark:text-zinc-400">
        <span>Oldest</span>
        <span>Most Recent</span>
      </div>
    </div>
  );
}
