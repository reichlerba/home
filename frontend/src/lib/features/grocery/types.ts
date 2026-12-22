export const GROCERY_CATEGORIES = [
    'Produce',
    'Meat',
    'Dairy',
    'Frozen',
    'Bakery',
    'Canned & Dry Goods',
    'Beverages',
    'Household',
    'Other'
] as const;

export type GroceryCategory = typeof GROCERY_CATEGORIES[number];

export interface GroceryItem {
    item_id: number;
    name: string;
    quantity: string | null;
    category: GroceryCategory | null;
    notes: string | null;
    checked: boolean;
    checked_at_ms: number | null;
    created_by_device_id: number;
    updated_at_ms: number;
}

export interface GrocerySuggestion {
    name: string;
    purchase_count: number;
}

export interface GroceryState {
    items: GroceryItem[];
    suggestions: GrocerySuggestion[];
}

export interface GroceryItemInput {
    name: string;
    quantity: string | null;
    category: GroceryCategory | null;
    notes: string | null;
}

export interface AddGroceryItemResponse {
    item_id: number;
}

export interface GroceryUpdatedResponse {
    updated: boolean;
}

export interface GroceryDeletedResponse {
    deleted: boolean;
}

export interface GroceryClearedResponse {
    cleared: boolean;
}
