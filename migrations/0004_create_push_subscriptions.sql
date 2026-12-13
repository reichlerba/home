-- Push subscriptions belong to individual enrolled devices.
CREATE TABLE push_subscriptions (
    device_id INTEGER PRIMARY KEY
        REFERENCES devices(device_id) ON DELETE CASCADE,

    -- The serialized PushSubscription object:
    -- endpoint + keys.p256dh + keys.auth.
    subscription_json TEXT NOT NULL,

    time_zone TEXT NOT NULL
        CHECK (length(time_zone) BETWEEN 1 AND 80),

    enabled_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Prevent duplicate delivery attempts for the same device/reminder.
CREATE TABLE push_deliveries (
    device_id INTEGER NOT NULL
        REFERENCES devices(device_id) ON DELETE CASCADE,

    reminder_key TEXT NOT NULL,
    accepted_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

    PRIMARY KEY (device_id, reminder_key)
);
