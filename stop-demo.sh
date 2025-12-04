#!/bin/bash

echo "🛑 Stopping Zev Toolkit..."
echo ""

# Kill processes on specific ports
echo "🧹 Stopping web services..."
lsof -ti:3000 | xargs kill -9 2>/dev/null || true
lsof -ti:8081 | xargs kill -9 2>/dev/null || true

# Stop Docker services
echo "🐳 Stopping Docker services..."
docker compose stop postgres zebra lightwalletd 2>/dev/null || true

echo ""
echo "✅ All services stopped"
echo ""
echo "💡 To start again, run: ./start-demo.sh"
echo "💡 To clean all data, run: docker compose down -v"
