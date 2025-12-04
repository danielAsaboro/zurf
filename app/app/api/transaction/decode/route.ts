import { NextRequest, NextResponse } from 'next/server';

const RUST_API_URL = process.env.RUST_API_URL || 'http://localhost:8080';

export async function POST(request: NextRequest) {
  try {
    const body = await request.json();
    const { input } = body;

    if (!input) {
      return NextResponse.json({ error: 'Missing input field' }, { status: 400 });
    }

    const response = await fetch(`${RUST_API_URL}/api/transaction/decode`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ input }),
    });

    if (!response.ok) {
      const errorText = await response.text();
      return NextResponse.json(
        { error: `Rust backend error (${response.status}): ${errorText}` },
        { status: response.status }
      );
    }

    const data = await response.json();
    return NextResponse.json(data);
  } catch (error) {
    return NextResponse.json(
      {
        error: `Failed to connect to Rust backend at ${RUST_API_URL}: ${error instanceof Error ? error.message : String(error)}`,
        hint: 'Make sure the Rust server is running on port 8080'
      },
      { status: 503 }
    );
  }
}
