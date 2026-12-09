ALTER TABLE ledger.accounts
    ADD CONSTRAINT accounts_currency_ngn CHECK (currency = 'NGN');
ALTER TABLE ledger.entries
    ADD CONSTRAINT entries_currency_ngn CHECK (currency = 'NGN');
