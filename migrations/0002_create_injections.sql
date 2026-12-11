-- Migration number: 0002
-- Shared Injection feature state.

CREATE TABLE injections (
    injection_id INTEGER PRIMARY KEY AUTOINCREMENT,

    -- Unique per logical recording request; prevents duplicate decrements
    -- when a phone retries after a network failure.
    request_id TEXT NOT NULL UNIQUE
        CHECK (length(request_id) BETWEEN 1 AND 80),

    -- Absolute instant, used for ordering and audit.
    occurred_at_utc_ms INTEGER NOT NULL
        CHECK (occurred_at_utc_ms > 0),

    -- Local calendar values used by the scheduling rule.
    local_date TEXT NOT NULL
        CHECK (
            length(local_date) = 10
            AND local_date GLOB
                '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
        ),

    local_time TEXT NOT NULL
        CHECK (
            length(local_time) = 5
            AND local_time GLOB '[0-2][0-9]:[0-5][0-9]'
        ),

    time_zone TEXT NOT NULL
        CHECK (length(time_zone) BETWEEN 1 AND 80),

    side TEXT NOT NULL
        CHECK (side IN ('left', 'right')),

    -- Audit metadata only. This does NOT partition shared feature data.
    created_by_device_id INTEGER NOT NULL
        REFERENCES devices(device_id) ON DELETE RESTRICT,

    -- Used internally to make the multi-statement write idempotent.
    post_process_pending INTEGER NOT NULL DEFAULT 1
        CHECK (post_process_pending IN (0, 1))
);

CREATE INDEX idx_injections_occurred_at
    ON injections(occurred_at_utc_ms DESC, injection_id DESC);


CREATE TABLE injection_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),

    interval_days INTEGER NOT NULL DEFAULT 14
        CHECK (interval_days BETWEEN 1 AND 365),

    reminder_time TEXT NOT NULL DEFAULT '16:00'
        CHECK (
            length(reminder_time) = 5
            AND reminder_time GLOB '[0-2][0-9]:[0-5][0-9]'
        ),

    -- Optional manual override for the next reminder.
    -- Both fields must be set or both must be NULL.
    override_date TEXT,
    override_time TEXT,

    CHECK (
        (override_date IS NULL AND override_time IS NULL)
        OR
        (override_date IS NOT NULL AND override_time IS NOT NULL)
    )
);

INSERT INTO injection_settings (id, interval_days, reminder_time)
VALUES (1, 14, '16:00');


CREATE TABLE injection_inventory (
    id INTEGER PRIMARY KEY CHECK (id = 1),

    pens_remaining INTEGER NOT NULL DEFAULT 3
        CHECK (pens_remaining >= 0)
);

INSERT INTO injection_inventory (id, pens_remaining)
VALUES (1, 3);
