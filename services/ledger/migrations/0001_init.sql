CREATE SCHEMA IF NOT EXISTS ledger;

CREATE TABLE ledger.accounts (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_ref      TEXT        NOT NULL,
    currency       CHAR(3)     NOT NULL,
    allow_negative BOOLEAN     NOT NULL DEFAULT FALSE,
    balance_minor  BIGINT      NOT NULL DEFAULT 0,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (owner_ref, currency),
    CONSTRAINT no_overdraft CHECK (allow_negative OR balance_minor >= 0)
);

CREATE TABLE ledger.transactions (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    idempotency_key TEXT        NOT NULL UNIQUE,
    request_hash    TEXT        NOT NULL,
    kind            TEXT        NOT NULL CHECK (kind IN ('transfer', 'deposit', 'withdrawal', 'reversal')),
    reverses_id     UUID        REFERENCES ledger.transactions (id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE ledger.entries (
    id             BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    transaction_id UUID        NOT NULL REFERENCES ledger.transactions (id),
    account_id     UUID        NOT NULL REFERENCES ledger.accounts (id),
    amount_minor   BIGINT      NOT NULL CHECK (amount_minor <> 0),
    currency       CHAR(3)     NOT NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX entries_account_idx     ON ledger.entries (account_id, id);
CREATE INDEX entries_transaction_idx ON ledger.entries (transaction_id);

CREATE FUNCTION ledger.check_balanced() RETURNS trigger AS $$
BEGIN
    IF EXISTS (
        SELECT 1
        FROM ledger.entries
        WHERE transaction_id = NEW.transaction_id
        GROUP BY currency
        HAVING SUM(amount_minor) <> 0
    ) THEN
        RAISE EXCEPTION 'ledger transaction % is not balanced', NEW.transaction_id;
    END IF;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

CREATE CONSTRAINT TRIGGER entries_balanced
    AFTER INSERT ON ledger.entries
    DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION ledger.check_balanced();

CREATE FUNCTION ledger.forbid_mutation() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'ledger.% is append-only', TG_TABLE_NAME;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER entries_append_only
    BEFORE UPDATE OR DELETE ON ledger.entries
    FOR EACH ROW EXECUTE FUNCTION ledger.forbid_mutation();

CREATE TRIGGER transactions_append_only
    BEFORE UPDATE OR DELETE ON ledger.transactions
    FOR EACH ROW EXECUTE FUNCTION ledger.forbid_mutation();
