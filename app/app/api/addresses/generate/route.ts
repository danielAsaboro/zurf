import { NextRequest, NextResponse } from 'next/server';
import { prisma } from '@/lib/prisma';
import * as crypto from 'crypto';

// Helper to generate addresses (simplified for demo - in production use proper Zcash libraries)
function generateAddress(type: 'TRANSPARENT' | 'SAPLING' | 'ORCHARD'): string {
  const prefix = {
    TRANSPARENT: 't1',
    SAPLING: 'zs1',
    ORCHARD: 'u1',
  }[type];

  // Generate a random address (this is a placeholder - real implementation would use zcash_primitives)
  const randomPart = crypto.randomBytes(32).toString('hex').substring(0, 60);
  return `${prefix}${randomPart}`;
}

export async function POST(request: NextRequest) {
  try {
    const body = await request.json();
    const { type, label } = body;

    // Validate type
    if (!['TRANSPARENT', 'SAPLING', 'ORCHARD'].includes(type)) {
      return NextResponse.json(
        { error: 'Invalid address type. Must be TRANSPARENT, SAPLING, or ORCHARD' },
        { status: 400 }
      );
    }

    // Generate address
    const address = generateAddress(type as 'TRANSPARENT' | 'SAPLING' | 'ORCHARD');

    // Store in database
    const newAddress = await prisma.address.create({
      data: {
        address,
        label: label || null,
        type: type as 'TRANSPARENT' | 'SAPLING' | 'ORCHARD',
        balance: 0,
        tags: [],
      },
    });

    return NextResponse.json(newAddress);
  } catch (error) {
    console.error('Error generating address:', error);
    return NextResponse.json(
      { error: 'Failed to generate address' },
      { status: 500 }
    );
  }
}
