'use client';

import { useState } from 'react';

interface AddAddressModalProps {
  onClose: () => void;
  onGenerate: (type: string, label: string) => void;
}

export default function AddAddressModal({ onClose, onGenerate }: AddAddressModalProps) {
  const [type, setType] = useState<'transparent' | 'sapling' | 'orchard'>('sapling');
  const [label, setLabel] = useState('');

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (label.trim()) {
      onGenerate(type, label.trim());
    }
  };

  return (
    <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50 p-4">
      <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-xl max-w-md w-full p-6">
        <div className="flex items-center justify-between mb-6">
          <h2 className="text-2xl font-bold text-zinc-900 dark:text-zinc-50">
            Generate Address
          </h2>
          <button
            onClick={onClose}
            className="text-zinc-500 hover:text-zinc-700 dark:text-zinc-400 dark:hover:text-zinc-200"
          >
            <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>
        </div>

        <form onSubmit={handleSubmit} className="space-y-6">
          {/* Address Type */}
          <div>
            <label className="block text-sm font-medium text-zinc-700 dark:text-zinc-300 mb-3">
              Address Type
            </label>
            <div className="grid grid-cols-3 gap-3">
              <TypeOption
                value="transparent"
                label="Transparent"
                icon="📤"
                selected={type === 'transparent'}
                onSelect={() => setType('transparent')}
              />
              <TypeOption
                value="sapling"
                label="Sapling"
                icon="🛡️"
                selected={type === 'sapling'}
                onSelect={() => setType('sapling')}
              />
              <TypeOption
                value="orchard"
                label="Orchard"
                icon="🌳"
                selected={type === 'orchard'}
                onSelect={() => setType('orchard')}
              />
            </div>
          </div>

          {/* Label */}
          <div>
            <label htmlFor="label" className="block text-sm font-medium text-zinc-700 dark:text-zinc-300 mb-2">
              Label
            </label>
            <input
              type="text"
              id="label"
              value={label}
              onChange={(e) => setLabel(e.target.value)}
              placeholder="e.g., Test Wallet, Receiver Address"
              className="w-full px-4 py-2 rounded-lg border border-zinc-300 dark:border-zinc-600 bg-white dark:bg-zinc-900 text-zinc-900 dark:text-zinc-100 focus:ring-2 focus:ring-blue-500"
              required
            />
          </div>

          {/* Info */}
          <div className="bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-800 rounded-lg p-4">
            <p className="text-sm text-blue-800 dark:text-blue-200">
              <strong>Note:</strong> Generated addresses are stored locally and can be used for testing on your local network.
            </p>
          </div>

          {/* Actions */}
          <div className="flex gap-3">
            <button
              type="button"
              onClick={onClose}
              className="flex-1 px-4 py-2 border border-zinc-300 dark:border-zinc-600 text-zinc-700 dark:text-zinc-300 font-medium rounded-lg hover:bg-zinc-50 dark:hover:bg-zinc-700 transition-colors"
            >
              Cancel
            </button>
            <button
              type="submit"
              disabled={!label.trim()}
              className="flex-1 px-4 py-2 bg-blue-600 hover:bg-blue-700 disabled:bg-zinc-400 dark:disabled:bg-zinc-600 text-white font-medium rounded-lg transition-colors"
            >
              Generate
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}

function TypeOption({
  value,
  label,
  icon,
  selected,
  onSelect,
}: {
  value: string;
  label: string;
  icon: string;
  selected: boolean;
  onSelect: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onSelect}
      className={`p-4 rounded-lg border-2 transition-all ${
        selected
          ? 'border-blue-600 bg-blue-50 dark:bg-blue-900/20'
          : 'border-zinc-300 dark:border-zinc-600 hover:border-zinc-400 dark:hover:border-zinc-500'
      }`}
    >
      <div className="text-2xl mb-2">{icon}</div>
      <div className="text-sm font-medium text-zinc-900 dark:text-zinc-50">{label}</div>
    </button>
  );
}
