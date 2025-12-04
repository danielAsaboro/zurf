# Zev Toolkit - Getting Started

This guide will help you set up and run the Zev Toolkit for Phase 2 development.

## Prerequisites

Before starting, ensure you have:

- **Docker Desktop** installed and running
  - Download from: https://docs.docker.com/get-docker/
  - Make sure Docker daemon is running
- **Rust 1.70+**
  - Install from: https://rustup.rs/
- **Node.js 18+**
  - Install from: https://nodejs.org/
- **8GB+ RAM** and **20GB+ disk space**

## Architecture Overview

The Zev Toolkit uses a multi-tier architecture:

```
┌─────────────────────────────────────────────────────────────┐
│  Web UI (Next.js)                                           │
│  http://localhost:3000                                      │
│  - Transaction Inspector                                    │
│  - Network Monitor                                          │
│  - Address Book (stores in PostgreSQL via Prisma)          │
│  - Transaction History                                      │
└───────────────┬─────────────────────────────────────────────┘
                │
                ├─────────────────────────────────────────────┐
                │                                             │
┌───────────────▼─────────────┐   ┌─────────────────────────▼┐
│  Rust Web Server            │   │  PostgreSQL              │
│  http://localhost:8080      │   │  localhost:5432          │
│  - Network status           │   │  - Address storage       │
│  - Transaction decoding     │   │  - Transaction history   │
│  - RPC proxy                │   │                          │
└───────────────┬─────────────┘   └──────────────────────────┘
                │
┌───────────────▼─────────────────────────────────────────────┐
│  Docker Services                                            │
│  - Zebra (Zcash Node) - http://localhost:18232             │
│  - Lightwalletd - localhost:9067                            │
└─────────────────────────────────────────────────────────────┘
```

## Quick Start

### 1. Start Docker Desktop

Make sure Docker Desktop is running. You can verify with:

```bash
docker ps
```

### 2. Run the Demo Script

We've created a single script that starts everything:

```bash
./start-demo.sh
```

This script will:
1. ✅ Check all prerequisites (Docker, Rust, Node.js)
2. 🐳 Start PostgreSQL, Zebra, and Lightwalletd in Docker
3. 🗄️ Run database migrations with Prisma
4. 🔨 Build the Rust web server
5. 🦀 Start the Rust API server (port 8080)
6. ⚛️ Start the Next.js development server (port 3000)
7. ✅ Display all service URLs

### 3. Access the Application

Once all services are running, you can access:

- **Web UI**: http://localhost:3000
- **Transaction Inspector**: http://localhost:3000/inspector
- **Network Monitor**: http://localhost:3000/monitor
- **Address Book**: http://localhost:3000/addresses
- **Transaction History**: http://localhost:3000/history

## Database Schema

The application uses PostgreSQL with Prisma ORM:

### Address Table
```prisma
model Address {
  id        String      @id @default(uuid())
  address   String      @unique
  label     String?
  type      AddressType // TRANSPARENT, SAPLING, or ORCHARD
  balance   Float       @default(0)
  tags      String[]
  keys      Json?
  createdAt DateTime    @default(now())
  updatedAt DateTime    @updatedAt
}
```

### Transaction Table
```prisma
model Transaction {
  id            String               @id @default(uuid())
  txid          String               @unique
  type          TransactionType      // TRANSPARENT, SHIELDED, or MIXED
  direction     TransactionDirection // SENT or RECEIVED
  amount        Float
  fee           Float?
  timestamp     DateTime
  confirmations Int                  @default(0)
  blockHeight   Int?
  memo          String?
  fromAddress   String?
  toAddress     String?
  createdAt     DateTime             @default(now())
}
```

## API Endpoints

### Rust Web Server (port 8080)

- `GET  /api/network/status` - Get current network status, pool values, recent blocks
- `POST /api/transaction/decode` - Decode a transaction by txid or raw hex
- `GET  /api/transactions/history` - Get transaction history

### Next.js API (port 3000) with Prisma

- `GET    /api/addresses` - List all addresses from database
- `POST   /api/addresses/generate` - Generate and store new address
- `DELETE /api/addresses/:id` - Delete an address

## CLI Commands

You can also use the CLI directly:

```bash
# Check network status
cargo run --bin zecdev -- status

# Generate a new address
cargo run --bin zecdev -- addr generate

# Create a transaction
cargo run --bin zecdev -- tx create

# Decode a transaction
cargo run --bin zecdev -- tx decode <txid>
```

## Stopping the Application

To stop all services:

```bash
./stop-demo.sh
```

Or press `Ctrl+C` in the terminal where `start-demo.sh` is running (it will cleanup gracefully).

## Clean Up

To remove all data and start fresh:

```bash
# Stop all services
./stop-demo.sh

# Remove Docker volumes (this deletes all blockchain and database data)
docker compose down -v

# Next time you run start-demo.sh, it will start fresh
./start-demo.sh
```

## Troubleshooting

### Docker not running
```
Error: Cannot connect to the Docker daemon
```
**Solution**: Start Docker Desktop and wait for it to fully initialize.

### Port already in use
```
Error: Address already in use (port 8080 or 3000)
```
**Solution**: Run `./stop-demo.sh` to kill existing processes, or manually:
```bash
lsof -ti:8080 | xargs kill -9
lsof -ti:3000 | xargs kill -9
```

### Database connection failed
```
Error: Can't reach database server
```
**Solution**: Wait for PostgreSQL to finish starting:
```bash
docker compose logs postgres
```

### Zebra not syncing
Zebra (Zcash node) can take several minutes to initialize on first run. Check logs:
```bash
docker compose logs zebra
```

## Development

### Database Migrations

To create a new migration:
```bash
cd app
npx prisma migrate dev --name your_migration_name
```

To reset the database:
```bash
cd app
npx prisma migrate reset
```

### Prisma Studio (Database GUI)

To view and edit the database visually:
```bash
cd app
npx prisma studio
```
Opens at http://localhost:5555

### Rebuilding Rust Server

After making changes to Rust code:
```bash
cargo build --release -p zecdev-web
./stop-demo.sh
./start-demo.sh
```

## Environment Variables

The application uses these environment variables (configured in `app/.env`):

```env
# Database (PostgreSQL)
DATABASE_URL="postgresql://zecdev:zecdev_dev_password@localhost:5432/zecdev?schema=public"

# Rust Backend API
RUST_API_URL="http://localhost:8080"

# Zcash RPC (optional, for direct access)
ZCASH_RPC_URL="http://localhost:18232"
```

## Phase 2 Features Implemented

✅ **Real PostgreSQL Database** - No mocks, all address data persists
✅ **Prisma ORM** - Type-safe database access
✅ **Rust Web Server** - Transaction decoding and network monitoring
✅ **Docker Orchestration** - Zebra + Lightwalletd + PostgreSQL
✅ **Single Demo Script** - One command to start everything
✅ **Address Management** - Generate, list, and delete addresses
✅ **Database Migrations** - Proper schema management

## Next Steps

1. Start the application with `./start-demo.sh`
2. Generate some addresses in the Address Book
3. Monitor the network in the Network Monitor
4. Try decoding transactions in the Transaction Inspector

For more information, see [PRD.md](./prd.md) for the full product requirements.
