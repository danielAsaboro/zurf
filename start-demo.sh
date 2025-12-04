#!/bin/bash

set -e

echo "🚀 Zev Toolkit Demo Startup Script"
echo "======================================"
echo ""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Function to check if a command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Function to check if a port is in use
port_in_use() {
    lsof -ti:$1 >/dev/null 2>&1
}

echo "📋 Checking Prerequisites..."
echo ""

# Check Docker
if ! command_exists docker; then
    echo -e "${RED}❌ Docker is not installed${NC}"
    echo "   Install from: https://docs.docker.com/get-docker/"
    exit 1
fi

# Check if Docker daemon is running
if ! docker info >/dev/null 2>&1; then
    echo -e "${RED}❌ Docker daemon is not running${NC}"
    echo "   Please start Docker Desktop and try again"
    exit 1
fi
echo -e "${GREEN}✅ Docker is running${NC}"

# Check Rust
if ! command_exists cargo; then
    echo -e "${RED}❌ Rust/Cargo is not installed${NC}"
    echo "   Install from: https://rustup.rs/"
    exit 1
fi
echo -e "${GREEN}✅ Rust is installed${NC}"

# Check Node.js
if ! command_exists npm; then
    echo -e "${RED}❌ Node.js/npm is not installed${NC}"
    echo "   Install from: https://nodejs.org/"
    exit 1
fi
echo -e "${GREEN}✅ Node.js is installed${NC}"

echo ""
echo "🔧 Starting Services..."
echo ""

# Stop any running services on our ports
echo "🧹 Cleaning up existing processes..."
if port_in_use 8081; then
    echo "   Killing process on port 8081..."
    lsof -ti:8081 | xargs kill -9 2>/dev/null || true
fi
if port_in_use 3000; then
    echo "   Killing process on port 3000..."
    lsof -ti:3000 | xargs kill -9 2>/dev/null || true
fi

# 1. Start Docker services (PostgreSQL, Zebra, Lightwalletd)
echo "📦 Starting Docker services..."
docker compose up -d postgres
sleep 3

# Wait for PostgreSQL to be ready
echo "⏳ Waiting for PostgreSQL to be ready..."
MAX_TRIES=30
TRIES=0
until docker compose exec -T postgres pg_isready -U zev >/dev/null 2>&1; do
    TRIES=$((TRIES + 1))
    if [ $TRIES -eq $MAX_TRIES ]; then
        echo -e "${RED}❌ PostgreSQL failed to start${NC}"
        exit 1
    fi
    printf "."
    sleep 1
done
echo -e " ${GREEN}✅${NC}"

# Start Zebra and Lightwalletd
echo "📦 Starting Zcash node (Zebra) and Lightwalletd..."
docker compose up -d zebra lightwalletd
echo -e "${YELLOW}   Note: Zebra may take a few minutes to fully initialize${NC}"

# 2. Setup database
echo "🗄️  Setting up database..."
cd app
if [ ! -d "node_modules" ]; then
    echo "   Installing Next.js dependencies..."
    npm install --silent
fi

# Run Prisma migrations
echo "   Running database migrations..."
npx prisma migrate deploy --schema=./prisma/schema.prisma 2>/dev/null || npx prisma migrate dev --name init --schema=./prisma/schema.prisma

# Generate Prisma client
echo "   Generating Prisma client..."
npx prisma generate

cd ..

# 3. Build Rust backend
echo "🔨 Building Rust web server..."
if [ ! -f "target/release/zev-web" ]; then
    cargo build --release -p zev-web 2>&1 | grep -E "(Compiling|Finished)" || true
else
    echo "   Using existing build"
fi

# 4. Start Rust web server
echo "🦀 Starting Rust API server (port 8081)..."
PORT=8081 RUST_LOG=info ZCASH_RPC_URL=http://localhost:18232 ./target/release/zev-web &
RUST_PID=$!
sleep 2

# Check if Rust server started
if ! kill -0 $RUST_PID 2>/dev/null; then
    echo -e "${RED}❌ Rust server failed to start${NC}"
    exit 1
fi

# 5. Start Next.js development server
echo "⚛️  Starting Next.js UI (port 3000)..."
cd app
npm run dev &
NEXTJS_PID=$!
cd ..

# Wait for services to be ready
echo ""
echo "⏳ Waiting for services to start..."
sleep 5

# Check if Next.js is responding
MAX_TRIES=30
TRIES=0
until curl -s http://localhost:3000 >/dev/null 2>&1; do
    TRIES=$((TRIES + 1))
    if [ $TRIES -eq $MAX_TRIES ]; then
        echo -e "${YELLOW}⚠️  Next.js may still be starting...${NC}"
        break
    fi
    sleep 1
done

# Display status
echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo -e "${GREEN}✅ All Services Running!${NC}"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "🌐 Web UI:         http://localhost:3000"
echo "🦀 Rust API:       http://localhost:8081"
echo "🗄️  PostgreSQL:     localhost:5432 (db: zev)"
echo "⛓️  Zcash RPC:      http://localhost:18232"
echo "📡 Lightwalletd:   localhost:9067"
echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "📚 Quick Links:"
echo "   • Transaction Inspector: http://localhost:3000/inspector"
echo "   • Network Monitor:       http://localhost:3000/monitor"
echo "   • Address Book:          http://localhost:3000/addresses"
echo "   • Transaction History:   http://localhost:3000/history"
echo ""
echo "🔧 CLI Commands:"
echo "   • cargo run --bin zev -- status"
echo "   • cargo run --bin zev -- tx create"
echo "   • cargo run --bin zev -- addr generate"
echo ""
echo "🛑 To stop all services, run: ./stop-demo.sh"
echo "   Or press Ctrl+C here to stop (will cleanup gracefully)"
echo ""

# Trap Ctrl+C and cleanup
cleanup() {
    echo ""
    echo "🛑 Stopping services..."
    kill $RUST_PID $NEXTJS_PID 2>/dev/null || true
    docker compose stop postgres zebra lightwalletd 2>/dev/null || true
    echo "✅ Stopped"
    exit 0
}

trap cleanup INT TERM

# Keep script running and show logs
echo "📋 Service Logs (Ctrl+C to stop):"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
wait
