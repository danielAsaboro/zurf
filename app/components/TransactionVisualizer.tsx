'use client';

import { useState } from 'react';

interface TransactionVisualizerProps {
  data: any;
}

export default function TransactionVisualizer({ data }: TransactionVisualizerProps) {
  const [expandedSections, setExpandedSections] = useState<Set<string>>(new Set(['overview']));

  const toggleSection = (section: string) => {
    setExpandedSections(prev => {
      const next = new Set(prev);
      if (next.has(section)) {
        next.delete(section);
      } else {
        next.add(section);
      }
      return next;
    });
  };

  const isExpanded = (section: string) => expandedSections.has(section);

  return (
    <div className="space-y-6">
      {/* Transaction Overview */}
      <Section
        title="Transaction Overview"
        icon="📊"
        expanded={isExpanded('overview')}
        onToggle={() => toggleSection('overview')}
      >
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <InfoCard label="Type" value={data.type || 'Unknown'} />
          <InfoCard label="Version" value={data.version || 'N/A'} />
          <InfoCard label="Network" value={data.network || 'Unknown'} />
          <InfoCard label="Confirmations" value={data.confirmations?.toString() || '0'} />
          <InfoCard label="Fee" value={`${data.fee || '0'} ZEC`} />
          <InfoCard label="Size" value={`${data.size || '0'} bytes`} />
        </div>
      </Section>

      {/* Visual Flow */}
      <Section
        title="Visual Flow"
        icon="🔄"
        expanded={isExpanded('flow')}
        onToggle={() => toggleSection('flow')}
      >
        <TransactionFlowDiagram data={data} />
      </Section>

      {/* Transparent Inputs */}
      {data.transparentInputs && data.transparentInputs.length > 0 && (
        <Section
          title={`Transparent Inputs (${data.transparentInputs.length})`}
          icon="📥"
          expanded={isExpanded('transparent-inputs')}
          onToggle={() => toggleSection('transparent-inputs')}
        >
          <div className="space-y-3">
            {data.transparentInputs.map((input: any, idx: number) => (
              <InputOutput key={idx} data={input} type="input" />
            ))}
          </div>
        </Section>
      )}

      {/* Shielded Spends */}
      {data.shieldedSpends && data.shieldedSpends.length > 0 && (
        <Section
          title={`Shielded Spends (${data.shieldedSpends.length})`}
          icon="🛡️"
          expanded={isExpanded('shielded-spends')}
          onToggle={() => toggleSection('shielded-spends')}
        >
          <div className="space-y-3">
            {data.shieldedSpends.map((spend: any, idx: number) => (
              <ShieldedSpend key={idx} data={spend} index={idx} />
            ))}
          </div>
        </Section>
      )}

      {/* Shielded Outputs */}
      {data.shieldedOutputs && data.shieldedOutputs.length > 0 && (
        <Section
          title={`Shielded Outputs (${data.shieldedOutputs.length})`}
          icon="🔒"
          expanded={isExpanded('shielded-outputs')}
          onToggle={() => toggleSection('shielded-outputs')}
        >
          <div className="space-y-3">
            {data.shieldedOutputs.map((output: any, idx: number) => (
              <ShieldedOutput key={idx} data={output} index={idx} />
            ))}
          </div>
        </Section>
      )}

      {/* Transparent Outputs */}
      {data.transparentOutputs && data.transparentOutputs.length > 0 && (
        <Section
          title={`Transparent Outputs (${data.transparentOutputs.length})`}
          icon="📤"
          expanded={isExpanded('transparent-outputs')}
          onToggle={() => toggleSection('transparent-outputs')}
        >
          <div className="space-y-3">
            {data.transparentOutputs.map((output: any, idx: number) => (
              <InputOutput key={idx} data={output} type="output" />
            ))}
          </div>
        </Section>
      )}

      {/* Binding Signature */}
      {data.bindingSignature && (
        <Section
          title="Binding Signature"
          icon="✍️"
          expanded={isExpanded('binding-sig')}
          onToggle={() => toggleSection('binding-sig')}
        >
          <HexData data={data.bindingSignature} />
        </Section>
      )}
    </div>
  );
}

function Section({ title, icon, expanded, onToggle, children }: any) {
  return (
    <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg overflow-hidden">
      <button
        onClick={onToggle}
        className="w-full px-6 py-4 flex items-center justify-between hover:bg-zinc-50 dark:hover:bg-zinc-700 transition-colors"
      >
        <h2 className="text-xl font-semibold text-zinc-900 dark:text-zinc-50 flex items-center gap-2">
          <span>{icon}</span>
          <span>{title}</span>
        </h2>
        <svg
          className={`w-5 h-5 text-zinc-500 transition-transform ${expanded ? 'transform rotate-180' : ''}`}
          fill="none"
          stroke="currentColor"
          viewBox="0 0 24 24"
        >
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
        </svg>
      </button>
      {expanded && (
        <div className="px-6 py-4 border-t border-zinc-200 dark:border-zinc-700">
          {children}
        </div>
      )}
    </div>
  );
}

function InfoCard({ label, value }: { label: string; value: string }) {
  return (
    <div className="bg-zinc-50 dark:bg-zinc-900 rounded-lg p-4">
      <p className="text-sm text-zinc-500 dark:text-zinc-400 mb-1">{label}</p>
      <p className="text-lg font-semibold text-zinc-900 dark:text-zinc-50">{value}</p>
    </div>
  );
}

function TransactionFlowDiagram({ data }: { data: any }) {
  const totalIn = data.totalIn || 0;
  const totalOut = data.totalOut || 0;
  const fee = data.fee || 0;

  return (
    <div className="flex items-center justify-center py-8">
      <div className="flex items-center gap-4 text-center">
        <div className="flex flex-col items-center">
          <div className="w-24 h-24 rounded-full bg-blue-500 flex items-center justify-center text-white font-bold text-xl">
            {totalIn}
          </div>
          <p className="mt-2 text-sm text-zinc-600 dark:text-zinc-400">Total In (ZEC)</p>
        </div>

        <svg className="w-12 h-12 text-zinc-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M14 5l7 7m0 0l-7 7m7-7H3" />
        </svg>

        <div className="flex flex-col items-center">
          <div className="w-32 h-32 rounded-lg bg-purple-600 flex items-center justify-center text-white font-bold">
            <div className="text-center">
              <div className="text-2xl">🛡️</div>
              <div className="text-xs mt-1">Shielded Pool</div>
            </div>
          </div>
        </div>

        <svg className="w-12 h-12 text-zinc-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M14 5l7 7m0 0l-7 7m7-7H3" />
        </svg>

        <div className="flex flex-col items-center">
          <div className="w-24 h-24 rounded-full bg-green-500 flex items-center justify-center text-white font-bold text-xl">
            {totalOut}
          </div>
          <p className="mt-2 text-sm text-zinc-600 dark:text-zinc-400">Total Out (ZEC)</p>
        </div>
      </div>
    </div>
  );
}

function InputOutput({ data, type }: { data: any; type: 'input' | 'output' }) {
  return (
    <div className="bg-zinc-50 dark:bg-zinc-900 rounded-lg p-4">
      <div className="flex items-start justify-between mb-2">
        <span className="text-sm font-medium text-zinc-700 dark:text-zinc-300">
          {type === 'input' ? 'Input' : 'Output'} #{data.index || 0}
        </span>
        <span className="text-sm font-bold text-zinc-900 dark:text-zinc-50">
          {data.amount || '0'} ZEC
        </span>
      </div>
      {data.address && (
        <p className="text-xs font-mono text-zinc-500 dark:text-zinc-400 break-all">
          {data.address}
        </p>
      )}
    </div>
  );
}

function ShieldedSpend({ data, index }: { data: any; index: number }) {
  return (
    <div className="bg-zinc-50 dark:bg-zinc-900 rounded-lg p-4 space-y-2">
      <div className="flex items-center justify-between">
        <span className="text-sm font-medium text-zinc-700 dark:text-zinc-300">Spend #{index}</span>
      </div>
      {data.nullifier && (
        <div>
          <p className="text-xs text-zinc-500 dark:text-zinc-400 mb-1">Nullifier:</p>
          <p className="text-xs font-mono text-zinc-600 dark:text-zinc-300 break-all">
            {data.nullifier.substring(0, 64)}...
          </p>
        </div>
      )}
      {data.anchor && (
        <div>
          <p className="text-xs text-zinc-500 dark:text-zinc-400 mb-1">Anchor:</p>
          <p className="text-xs font-mono text-zinc-600 dark:text-zinc-300 break-all">
            {data.anchor.substring(0, 64)}...
          </p>
        </div>
      )}
    </div>
  );
}

function ShieldedOutput({ data, index }: { data: any; index: number }) {
  return (
    <div className="bg-zinc-50 dark:bg-zinc-900 rounded-lg p-4 space-y-2">
      <div className="flex items-center justify-between">
        <span className="text-sm font-medium text-zinc-700 dark:text-zinc-300">Output #{index}</span>
      </div>
      {data.noteCommitment && (
        <div>
          <p className="text-xs text-zinc-500 dark:text-zinc-400 mb-1">Note Commitment:</p>
          <p className="text-xs font-mono text-zinc-600 dark:text-zinc-300 break-all">
            {data.noteCommitment.substring(0, 64)}...
          </p>
        </div>
      )}
      {data.ephemeralKey && (
        <div>
          <p className="text-xs text-zinc-500 dark:text-zinc-400 mb-1">Ephemeral Key:</p>
          <p className="text-xs font-mono text-zinc-600 dark:text-zinc-300 break-all">
            {data.ephemeralKey.substring(0, 64)}...
          </p>
        </div>
      )}
      {data.encryptedNote && (
        <div>
          <p className="text-xs text-zinc-500 dark:text-zinc-400 mb-1">Encrypted Note:</p>
          <button className="text-xs text-blue-600 dark:text-blue-400 hover:underline">
            Decrypt with viewing key
          </button>
        </div>
      )}
    </div>
  );
}

function HexData({ data }: { data: string }) {
  return (
    <div className="bg-zinc-50 dark:bg-zinc-900 rounded-lg p-4 font-mono text-xs break-all">
      {data}
    </div>
  );
}
