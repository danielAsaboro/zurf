'use client';

interface NetworkStatusProps {
  status: {
    connected: boolean;
    blockHeight: number;
    peers: number;
    sync: number;
    mempoolSize: number;
  };
}

export default function NetworkStatus({ status }: NetworkStatusProps) {
  return (
    <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg p-6">
      <h2 className="text-xl font-semibold text-zinc-900 dark:text-zinc-50 mb-4 flex items-center gap-2">
        <span>📡</span>
        <span>Node Status</span>
      </h2>

      <div className="grid grid-cols-2 gap-4">
        <StatusCard
          label="Connection"
          value={
            <div className="flex items-center gap-2">
              <div className={`w-3 h-3 rounded-full ${status.connected ? 'bg-green-500 animate-pulse' : 'bg-red-500'}`} />
              <span>{status.connected ? 'Connected' : 'Disconnected'}</span>
            </div>
          }
        />

        <StatusCard
          label="Block Height"
          value={status.blockHeight.toLocaleString()}
        />

        <StatusCard
          label="Peers"
          value={status.peers}
        />

        <StatusCard
          label="Sync Progress"
          value={`${status.sync}%`}
        />

        <StatusCard
          label="Mempool"
          value={`${status.mempoolSize} txs`}
          className="col-span-2"
        />
      </div>
    </div>
  );
}

function StatusCard({ label, value, className = '' }: { label: string; value: React.ReactNode; className?: string }) {
  return (
    <div className={`bg-zinc-50 dark:bg-zinc-900 rounded-lg p-4 ${className}`}>
      <p className="text-sm text-zinc-500 dark:text-zinc-400 mb-1">{label}</p>
      <p className="text-lg font-semibold text-zinc-900 dark:text-zinc-50">{value}</p>
    </div>
  );
}
