import { NextResponse } from 'next/server';
import { prisma } from '@/lib/prisma';

export async function GET() {
  try {
    const addresses = await prisma.address.findMany({
      orderBy: {
        createdAt: 'desc',
      },
    });

    return NextResponse.json({ addresses });
  } catch (error) {
    console.error('Database error:', error);
    return NextResponse.json(
      { error: 'Failed to fetch addresses from database' },
      { status: 500 }
    );
  }
}
