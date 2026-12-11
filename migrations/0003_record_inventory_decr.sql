-- Migration number: 0003
-- Track whether an injection actually decremented inventory.

ALTER TABLE injections
ADD COLUMN inventory_decremented INTEGER NOT NULL DEFAULT 0
CHECK (inventory_decremented IN (0, 1));
