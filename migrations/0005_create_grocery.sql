-- Shared grocery list. Items are not partitioned by device.
CREATE TABLE grocery_items (
    item_id INTEGER PRIMARY KEY AUTOINCREMENT,

    name TEXT NOT NULL
        CHECK (length(trim(name)) BETWEEN 1 AND 120),

    quantity TEXT
        CHECK (quantity IS NULL OR length(quantity) <= 40),

    category TEXT
        CHECK (
            category IS NULL OR category IN (
                'Produce',
                'Meat',
                'Dairy',
                'Frozen',
                'Bakery',
                'Canned & Dry Goods',
                'Beverages',
                'Household',
                'Other'
            )
        ),

    notes TEXT
        CHECK (notes IS NULL OR length(notes) <= 500),

    checked INTEGER NOT NULL DEFAULT 0
        CHECK (checked IN (0, 1)),

    -- UTC Unix milliseconds. NULL while unchecked.
    checked_at_ms INTEGER,

    created_by_device_id INTEGER NOT NULL
        REFERENCES devices(device_id) ON DELETE RESTRICT,

    updated_at_ms INTEGER NOT NULL,

    CHECK (
        (checked = 0 AND checked_at_ms IS NULL)
        OR
        (checked = 1 AND checked_at_ms IS NOT NULL)
    )
);

CREATE INDEX idx_grocery_items_category_checked
    ON grocery_items(category, checked, name);

CREATE INDEX idx_grocery_items_checked_at
    ON grocery_items(checked, checked_at_ms);

-- Suggestions survive deletion of purchased grocery items.
CREATE TABLE grocery_suggestions (
    normalized_name TEXT PRIMARY KEY
        CHECK (length(normalized_name) BETWEEN 1 AND 120),

    display_name TEXT NOT NULL
        CHECK (length(display_name) BETWEEN 1 AND 120),

    purchase_count INTEGER NOT NULL DEFAULT 1
        CHECK (purchase_count > 0),

    last_purchased_at_ms INTEGER NOT NULL
);

CREATE INDEX idx_grocery_suggestions_rank
    ON grocery_suggestions(purchase_count DESC, last_purchased_at_ms DESC);
