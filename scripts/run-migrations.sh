#!/bin/bash
set -e

# Run SQLx migrations for us-sync
echo "Running us-sync migration..."
DATABASE_URL="postgres://postgres:postgres@localhost:5432/sync" \
  sqlx migrate run --source crates/us-sync/migrations

echo "✅ Migrations completed"