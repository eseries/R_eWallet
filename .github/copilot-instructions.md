# Copilot instructions for R_eWallet

This is a mobile wallet. Read `README.md` and `docs/ARCHITECTURE.md` before suggesting structural changes.

## How to help me

- I am learning Rust and building this by hand. Prefer small, focused suggestions over large generated files.
- When you introduce a Rust concept (ownership, borrowing, lifetimes, traits, `Result` and `?`), explain it in one or two sentences.
- Do not invent endpoints, tables, or environment variables that are not in the docs. If something is missing, say so and ask.
- Suggest tests together with the code they cover.

## Stack

- `apps/web`: Next.js (App Router), React, TypeScript, Tailwind CSS
- `apps/api`: NestJS, TypeScript, Prisma, schema `app`
- `services/ledger`: Rust, Axum, sqlx, Tokio, schema `ledger`
- PostgreSQL 15+

## Hard rules (money)

1. Amounts are integer kobo, the minor unit (`i64` in Rust, `bigint` in SQL, `string` or `bigint` in TypeScript JSON). Never use floats or `number` for money.
2. A currency code always accompanies an amount.
3. Only `services/ledger` may write to schema `ledger`. `apps/api` must call the ledger over HTTP.
4. The ledger is append-only. Never write UPDATE or DELETE against `ledger.entries` or `ledger.transactions`. Corrections are reversing transactions.
5. Every money-moving request requires an idempotency key. Retries must never move money twice.
6. A money movement is exactly one SQL transaction. Lock accounts in ascending id order.
7. Never log secrets, tokens, full account numbers, or personal data.
8. The only currency is NGN. Amounts are integer kobo (1 NGN = 100 kobo). Convert to naira only for display.

## Rust conventions (services/ledger)

- Use `Result<T, E>` with a custom error type (`thiserror`). Avoid `unwrap()` and `expect()` outside tests and `main`.
- Use `sqlx` with parameterized queries only. Never build SQL by string concatenation.
- Keep HTTP handlers thin. Put business logic in plain functions that can be unit tested without a server.
- Run `cargo fmt` and `cargo clippy` clean before suggesting a change is done.

## NestJS conventions (apps/api)

- One module per feature (`auth`, `users`, `wallet`, `ledger-client`).
- Validate every request body with DTOs and `class-validator`. Reject unknown fields.
- Never call the database for ledger data. Use the `ledger-client` module.
- Return errors as `{ "error": { "code", "message" } }`.

## Next.js conventions (apps/web)

- Server Components by default. Use Client Components only when needed for interactivity.
- Mobile-first Tailwind. Design for a 375px wide screen first.
- Call only `apps/api`, using `NEXT_PUBLIC_API_URL`. No secrets in client code.

## Security defaults

- Secrets come from environment variables. `.env` files are never committed.
- The ledger binds to `127.0.0.1` and requires the `x-internal-key` header.
- Hash passwords with argon2 or bcrypt. Do not write custom cryptography.
- Treat all input as untrusted.

## Commands

```bash
cd services/ledger && cargo run | cargo test | cargo fmt | cargo clippy
cd apps/api && npm run start:dev | npm test
cd apps/web && npm run dev | npm run lint
```