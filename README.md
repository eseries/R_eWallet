# R_myApp: Mobile Wallet

A mobile-first digital wallet. Users hold balances, receive funds, and send money to each other. A web dashboard (Next.js) talks to an API (NestJS), and a Rust service owns all money movement on top of PostgreSQL.

> **Status: early development. Sandbox (fake) money only.**
> Do not handle real funds, real card data, or real bank accounts until licensing, security review, and compliance requirements for your country have been met.

## Architecture

```
Browser / phone
      |
      v
apps/web  (Next.js + Tailwind)      port 3000
      |  HTTPS + JWT
      v
apps/api  (NestJS)                  port 3001
      |  auth, validation, rate limits, idempotency key
      |  internal HTTP + API key
      v
services/ledger  (Rust, Axum)       port 4000, localhost only
      |  one SQL transaction per money movement
      v
PostgreSQL
  - schema "app"     owned by apps/api   (users, sessions, profiles)
  - schema "ledger"  owned by services/ledger (accounts, transactions, entries)
```

Full detail: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)

## Tech stack

| Layer | Technology |
|---|---|
| Dashboard | Next.js (App Router), React, TypeScript, Tailwind CSS |
| API | NestJS, TypeScript, Prisma (schema `app`) |
| Money engine | Rust, Axum, sqlx, Tokio |
| Database | PostgreSQL 15+ |

## Responsibilities

- **web:** UI only. Never talks to the ledger or the database directly.
- **api:** authentication, authorization, input validation, rate limiting, and the public REST API. Never writes to the `ledger` schema.
- **ledger:** the only code allowed to change balances. Enforces double-entry, no overdrafts, and idempotency.

## Prerequisites

- Node.js 20 or newer
- Rust (stable) via rustup
- PostgreSQL 15+ (local install or a hosted dev database such as Neon or Supabase)
- Git
- VS Code with the rust-analyzer and GitHub Copilot extensions

## Quick start

```bash
# 1. Environment
cp .env.example .env              # then copy the relevant values into each service (see .env.example)

# 2. Database: create a database named wallet_dev and the two schemas
psql "$DATABASE_URL_ADMIN" -c "CREATE SCHEMA IF NOT EXISTS app;" -c "CREATE SCHEMA IF NOT EXISTS ledger;"

# 3. Ledger migrations
cd services/ledger
sqlx migrate run --database-url "$DATABASE_URL_LEDGER"

# 4. Run everything (three terminals)
cd services/ledger && cargo run          # http://127.0.0.1:4000/health
cd apps/api && npm run start:dev         # http://localhost:3001
cd apps/web && npm run dev               # http://localhost:3000
```

## Ports

| Service | Port | Exposed to |
|---|---|---|
| web | 3000 | browser |
| api | 3001 | browser (via web) |
| ledger | 4000 | api only (bind to 127.0.0.1) |

## Project structure

```
R_myApp/
  README.md
  .env.example
  .github/copilot-instructions.md
  Cargo.toml                 # Rust workspace root
  docs/
    ARCHITECTURE.md
  apps/
    api/                     # NestJS
    web/                     # Next.js
  services/
    ledger/                  # Rust (Axum + sqlx)
      migrations/
      src/
```

## Conventions

- **Money:** integer minor units (cents) in `BIGINT` / `i64`. Never floats. A currency code always travels with an amount.
- **IDs:** UUIDs.
- **Timestamps:** UTC, ISO 8601, `TIMESTAMPTZ` in the database.
- **Idempotency:** every request that moves money carries an `Idempotency-Key`. Retrying must never move money twice.
- **Ledger is append-only:** corrections are reversing transactions, never edits or deletes.
- **Errors:** the API returns `{ "error": { "code": "...", "message": "..." } }`.
- **Secrets:** only in `.env` files, which are never committed.

## Testing

```bash
cd services/ledger && cargo test
cd apps/api && npm test
cd apps/web && npm run lint
```

## Roadmap

- [ ] Health checks for all three services
- [ ] Database schemas and ledger migrations
- [ ] Ledger: create account, get balance
- [ ] Ledger: transfer with idempotency and overdraft protection
- [ ] API: auth (register, login, JWT)
- [ ] API: wallet endpoints that call the ledger
- [ ] Web: login, dashboard, send money, transaction history
- [ ] Reversals, limits, audit log
- [ ] Security review before any real-money use

## License

To be decided.