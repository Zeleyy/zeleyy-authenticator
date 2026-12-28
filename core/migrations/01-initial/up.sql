CREATE TABLE accounts (
    account_id INTEGER PRIMARY KEY,
    issuer TEXT,
    account_name TEXT NOT NULL,
    secret TEXT NOT NULL,
    digits INTEGER DEFAULT 6,
    interval INTEGER DEFAULT 30,
    created_at INTEGER NOT NULL DEFAULT (CAST(unixepoch ('subsec') * 1000 AS INTEGER))
) STRICT;
