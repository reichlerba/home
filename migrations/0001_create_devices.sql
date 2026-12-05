-- Migration number: 0001 	 2026-12-05T14:23:10.339Z
CREATE TABLE devices (
    device_id INTEGER PRIMARY KEY AUTOINCREMENT,

    device_name TEXT NOT NULL
        CHECK(length(device_name) BETWEEN 1 AND 40),

    token_hash TEXT NOT NULL UNIQUE
        CHECK(length(token_hash) = 64),

    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

    last_used_at TEXT,

    revoked_at TEXT
);

CREATE INDEX idx_devices_revoked_at
    ON devices(revoked_at);