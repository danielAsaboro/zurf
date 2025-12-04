'use client';

import { useState, useEffect } from 'react';
import AddressCard from '@/components/AddressCard';
import AddAddressModal from '@/components/AddAddressModal';

interface Address {
  id: string;
  address: string;
  label: string;
  type: 'transparent' | 'sapling' | 'orchard';
  balance: number;
  createdAt: number;
  tags: string[];
}

export default function AddressesPage() {
  const [addresses, setAddresses] = useState<Address[]>([]);
  const [filter, setFilter] = useState<'all' | 'transparent' | 'sapling' | 'orchard'>('all');
  const [searchTerm, setSearchTerm] = useState('');
  const [showAddModal, setShowAddModal] = useState(false);

  useEffect(() => {
    loadAddresses();
  }, []);

  const loadAddresses = async () => {
    try {
      const response = await fetch('/api/addresses');

      if (!response.ok) {
        throw new Error('Failed to load addresses');
      }

      const data = await response.json();
      setAddresses(data.addresses || []);
    } catch (error) {
      console.error('Error loading addresses:', error);
      // Load mock data for demo
      setAddresses(getMockAddresses());
    }
  };

  const handleGenerateAddress = async (type: string, label: string) => {
    try {
      const response = await fetch('/api/addresses/generate', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ type, label }),
      });

      if (!response.ok) {
        throw new Error('Failed to generate address');
      }

      const newAddress = await response.json();
      setAddresses([newAddress, ...addresses]);
      setShowAddModal(false);
    } catch (error) {
      console.error('Error generating address:', error);
    }
  };

  const handleDeleteAddress = async (id: string) => {
    if (!confirm('Are you sure you want to delete this address?')) {
      return;
    }

    try {
      await fetch(`/api/addresses/${id}`, { method: 'DELETE' });
      setAddresses(addresses.filter((addr) => addr.id !== id));
    } catch (error) {
      console.error('Error deleting address:', error);
    }
  };

  const filteredAddresses = addresses
    .filter((addr) => filter === 'all' || addr.type === filter)
    .filter((addr) =>
      searchTerm === '' ||
      addr.address.toLowerCase().includes(searchTerm.toLowerCase()) ||
      addr.label.toLowerCase().includes(searchTerm.toLowerCase()) ||
      addr.tags.some((tag) => tag.toLowerCase().includes(searchTerm.toLowerCase()))
    );

  return (
    <div className="min-h-screen bg-gradient-to-br from-zinc-50 to-zinc-100 dark:from-zinc-900 dark:to-black">
      <div className="container mx-auto px-4 py-8">
        {/* Header */}
        <div className="mb-8">
          <div className="flex items-center justify-between mb-4">
            <div>
              <h1 className="text-4xl font-bold text-zinc-900 dark:text-zinc-50 mb-2">
                Address Book
              </h1>
              <p className="text-lg text-zinc-600 dark:text-zinc-400">
                Manage your test addresses and labels
              </p>
            </div>
            <button
              onClick={() => setShowAddModal(true)}
              className="px-6 py-3 bg-blue-600 hover:bg-blue-700 text-white font-medium rounded-lg transition-colors flex items-center gap-2"
            >
              <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
              </svg>
              Generate Address
            </button>
          </div>

          {/* Stats */}
          <div className="grid grid-cols-4 gap-4 mb-6">
            <StatCard label="Total" value={addresses.length} />
            <StatCard
              label="Transparent"
              value={addresses.filter((a) => a.type === 'transparent').length}
            />
            <StatCard
              label="Sapling"
              value={addresses.filter((a) => a.type === 'sapling').length}
            />
            <StatCard
              label="Orchard"
              value={addresses.filter((a) => a.type === 'orchard').length}
            />
          </div>

          {/* Search and Filter */}
          <div className="flex gap-4">
            <div className="flex-1">
              <input
                type="text"
                placeholder="Search by address, label, or tag..."
                value={searchTerm}
                onChange={(e) => setSearchTerm(e.target.value)}
                className="w-full px-4 py-2 rounded-lg border border-zinc-300 dark:border-zinc-600 bg-white dark:bg-zinc-900 text-zinc-900 dark:text-zinc-100 focus:ring-2 focus:ring-blue-500"
              />
            </div>
            <div className="flex gap-2">
              {(['all', 'transparent', 'sapling', 'orchard'] as const).map((type) => (
                <button
                  key={type}
                  onClick={() => setFilter(type)}
                  className={`px-4 py-2 rounded-lg font-medium transition-colors ${
                    filter === type
                      ? 'bg-blue-600 text-white'
                      : 'bg-white dark:bg-zinc-800 text-zinc-600 dark:text-zinc-400 hover:bg-zinc-100 dark:hover:bg-zinc-700'
                  }`}
                >
                  {type.charAt(0).toUpperCase() + type.slice(1)}
                </button>
              ))}
            </div>
          </div>
        </div>

        {/* Address List */}
        {filteredAddresses.length === 0 ? (
          <div className="bg-white dark:bg-zinc-800 rounded-lg shadow-lg p-12 text-center">
            <span className="text-6xl mb-4 block">📭</span>
            <h3 className="text-xl font-semibold text-zinc-900 dark:text-zinc-50 mb-2">
              {searchTerm || filter !== 'all' ? 'No addresses found' : 'No addresses yet'}
            </h3>
            <p className="text-zinc-600 dark:text-zinc-400 mb-6">
              {searchTerm || filter !== 'all'
                ? 'Try adjusting your search or filter'
                : 'Generate your first address to get started'}
            </p>
            {!searchTerm && filter === 'all' && (
              <button
                onClick={() => setShowAddModal(true)}
                className="px-6 py-3 bg-blue-600 hover:bg-blue-700 text-white font-medium rounded-lg transition-colors"
              >
                Generate Address
              </button>
            )}
          </div>
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
            {filteredAddresses.map((address) => (
              <AddressCard
                key={address.id}
                address={address}
                onDelete={() => handleDeleteAddress(address.id)}
              />
            ))}
          </div>
        )}

        {/* Add Address Modal */}
        {showAddModal && (
          <AddAddressModal
            onClose={() => setShowAddModal(false)}
            onGenerate={handleGenerateAddress}
          />
        )}
      </div>
    </div>
  );
}

function StatCard({ label, value }: { label: string; value: number }) {
  return (
    <div className="bg-white dark:bg-zinc-800 rounded-lg shadow p-4">
      <p className="text-sm text-zinc-500 dark:text-zinc-400 mb-1">{label}</p>
      <p className="text-2xl font-bold text-zinc-900 dark:text-zinc-50">{value}</p>
    </div>
  );
}

function getMockAddresses(): Address[] {
  return [
    {
      id: '1',
      address: 't1abc123def456ghi789jkl012mno345pqr678stu',
      label: 'Test Wallet 1',
      type: 'transparent',
      balance: 10.5,
      createdAt: Date.now() - 86400000,
      tags: ['testing', 'funded'],
    },
    {
      id: '2',
      address: 'zs1xyz789abc012def345ghi678jkl901mno234pqr567stu890',
      label: 'Shielded Receiver',
      type: 'sapling',
      balance: 5.25,
      createdAt: Date.now() - 172800000,
      tags: ['receiver', 'sapling'],
    },
    {
      id: '3',
      address: 'u1orchard456def789ghi012jkl345mno678pqr901stu234vwx567',
      label: 'Orchard Test',
      type: 'orchard',
      balance: 0,
      createdAt: Date.now() - 259200000,
      tags: ['orchard', 'new'],
    },
  ];
}
