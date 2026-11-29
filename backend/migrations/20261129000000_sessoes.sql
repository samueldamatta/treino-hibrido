CREATE TABLE sessoes (
    token_hash BYTEA PRIMARY KEY,
    expira_em TIMESTAMPTZ NOT NULL
);
