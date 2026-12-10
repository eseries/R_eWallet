# Architecture

## Goals

- Move money correctly: no lost, duplicated, or invented funds.
- Keep the money logic small, isolated, and heavily tested.
- Make every balance explainable from an append-only history.

## Non-goals (for now)

- Real payment rails (cards, bank transfers, mobile money)
- KYC and compliance workflows
- Multi-currency support and conversion (the ledger is NGN-only, enforced by migration 0002)
- Native mobile apps (the dashboard is a responsive web app)

## Components

| Component | Tech | Owns | Must never |
|---|---|---|---|
| `apps/web` | Next.js, Tailwind | UI, session cookie handling | Call the ledger or DB directly |
| `apps/api` | NestJS | Users, auth, validation, rate limits, public REST API, schema `app` | Write to schema `ledger` |
| `services/ledger` | Rust, Axum, sqlx | Accounts, balances, transfers, schema `ledger` | Be reachable from the internet |
| PostgreSQL | Postgres 15+ | Persistence, constraints | Hold secrets in plain text |

## Trust boundaries

1. **Browser to api:** untrusted. Validate everything, authenticate every request (JWT), rate limit.
2. **api to ledger:** trusted but authenticated. The ledger listens on `127.0.0.1` only and requires an internal API key header. The ledger trusts the api to have authenticated the user and checked that the caller owns the source account.
3. **ledger to database:** the ledger connects with a database role that can write to schema `ledger` only.

## Transfer flow

1. Web sends `POST /wallet/transfers` to the api with `Idempotency-Key`.
2. Api authenticates the user, validates the body, checks the user owns the source account.
3. Api calls `POST /v1/transfers` on the ledger with the same idempotency key.
4. Ledger, inside **one SQL transaction**:
   1. Insert the transaction row. If the idempotency key already exists, compare the request hash. Same hash: return the stored result. Different hash: reject with a conflict error.
   2. Lock both accounts with `SELECT ... FOR UPDATE`, always in ascending `id` order, to avoid deadlocks.
   3. Check currency match and sufficient funds (unless the account allows negative).
   4. Insert two entries: debit (negative) on the source, credit (positive) on the destination.
   5. Update both cached balances.
   6. Commit.
5. Ledger returns the transaction id and new balances. Api maps this to its public response.

## Data model (schema `ledger`)

- `accounts(id, owner_ref, currency, allow_negative, balance_minor, created_at)`
- `transactions(id, idempotency_key, request_hash, kind, reverses_id, created_at)`
- `entries(id, transaction_id, account_id, amount_minor, currency, created_at)`

`owner_ref` holds the user id from schema `app` as plain text. There is no cross-schema foreign key, so the two services can evolve independently.

### Invariants (enforced in code and again in the database)

1. For every transaction and currency, the entries sum to zero.
2. Entries are never updated or deleted.
3. A balance cannot go below zero unless the account explicitly allows it.
4. One idempotency key produces at most one transaction.
5. Cached `balance_minor` always equals the sum of that account's entries (verify with a periodic reconciliation job).

## Failure modes

| Failure | Expected behavior |
|---|---|
| Client retries after a timeout | Same idempotency key returns the original result |
| Same key, different payload | 409 conflict, nothing is written |
| Ledger crashes mid-transfer | SQL transaction rolls back, no partial entries |
| Two transfers race on one account | Row lock serializes them, the second sees the updated balance |
| Api cannot reach the ledger | Api returns a retryable error, never assumes success |

## Decisions

**ADR-1: Rust as a separate service, not a Node native addon.**
Money movement needs real SQL transactions with row locks. A service using sqlx owns that cleanly, has an obvious HTTP boundary, runs with a plain `cargo run`, and avoids native-addon build problems across platforms. Trade-off: one extra network hop and one more process to run.

**ADR-2: Separate Postgres schemas, separate migration tools.**
The api (Prisma) owns schema `app`. The ledger (sqlx migrations) owns schema `ledger`. This avoids two tools fighting over the same tables and allows a restricted database role per service.

**ADR-3: Integer minor units.**
All amounts are `BIGINT` kobo (1 NGN = 100 kobo). Rounding rules for fees and interest are defined explicitly in the ledger code, never left to floating point.

**ADR-4: Append-only entries with reversals.**
History is never edited. A mistake is fixed by a new transaction that references the original through `reverses_id`.

## Open questions

- Which payment provider or rails will fund and withdraw balances?
- KYC and transaction limits per user tier?
- When (and how) to add currencies beyond NGN?
- Notification channels (email, SMS, push)?
- Data retention and audit requirements in the target country?