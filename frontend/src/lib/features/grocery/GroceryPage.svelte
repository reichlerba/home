<svelte:options runes={true} />

<script lang="ts">
    import { onMount } from 'svelte';

    import {
        addGroceryItem,
        clearPurchasedGroceryItems,
        decrementGrocerySuggestion,
        deleteGroceryItem,
        getGroceryState,
        removeGrocerySuggestion,
        setGroceryItemChecked,
        updateGroceryItem
    } from './api';

    import {
        GROCERY_CATEGORIES
    } from './types';

    import type {
        GroceryCategory,
        GroceryItem,
        GroceryItemInput,
        GroceryState
    } from './types';

    let groceryState: GroceryState | null = $state(null);

    let loading = $state(true);
    let saving = $state(false);
    let error = $state('');
    let message = $state('');

    let name = $state('');
    let quantity = $state('');
    let category: GroceryCategory | '' = $state('');
    let notes = $state('');

    let editingItemId = $state<number | null>(null);
    let editName = $state('');
    let editQuantity = $state('');
    let editCategory: GroceryCategory | '' = $state('');
    let editNotes = $state('');

    let lastRefreshAt = 0;

    const POLL_INTERVAL_MS = 10_000;

    function inputFromForm(
        itemName: string,
        itemQuantity: string,
        itemCategory: GroceryCategory | '',
        itemNotes: string
    ): GroceryItemInput {
        return {
            name: itemName.trim(),
            quantity: itemQuantity.trim() || null,
            category: itemCategory || null,
            notes: itemNotes.trim() || null
        };
    }

    function applyState(next: GroceryState): void {
        groceryState = next;
        lastRefreshAt = Date.now();
    }

    async function refreshState(): Promise<void> {
        const next = await getGroceryState();
        applyState(next);
    }

    async function load(): Promise<void> {
        loading = true;
        error = '';

        try {
            await refreshState();
        } catch (e) {
            error = e instanceof Error
                ? e.message
                : 'Unable to load the grocery list.';
        } finally {
            loading = false;
        }
    }

    async function addItem(): Promise<void> {
        if (saving) return;

        saving = true;
        error = '';
        message = '';

        try {
            const input = inputFromForm(
                name,
                quantity,
                category,
                notes
            );

            if (!input.name) {
                throw new Error('Enter an item name.');
            }

            await addGroceryItem(input);

            name = '';
            quantity = '';
            category = '';
            notes = '';

            await refreshState();
            message = 'Item added.';
        } catch (e) {
            error = e instanceof Error
                ? e.message
                : 'Unable to add item.';
        } finally {
            saving = false;
        }
    }

    async function addSuggestion(suggestionName: string): Promise<void> {
        if (saving) return;

        saving = true;
        error = '';
        message = '';

        try {
            await addGroceryItem({
                name: suggestionName,
                quantity: null,
                category: null,
                notes: null
            });

            await refreshState();
            message = `${suggestionName} added.`;
        } catch (e) {
            error = e instanceof Error
                ? e.message
                : 'Unable to add suggestion.';
        } finally {
            saving = false;
        }
    }

    async function toggleItem(item: GroceryItem): Promise<void> {
        if (saving) return;

        saving = true;
        error = '';
        message = '';

        try {
            await setGroceryItemChecked(item.item_id, !item.checked);
            await refreshState();
        } catch (e) {
            error = e instanceof Error
                ? e.message
                : 'Unable to update item.';
        } finally {
            saving = false;
        }
    }

    function beginEdit(item: GroceryItem): void {
        editingItemId = item.item_id;
        editName = item.name;
        editQuantity = item.quantity ?? '';
        editCategory = item.category ?? '';
        editNotes = item.notes ?? '';
        error = '';
        message = '';
    }

    function cancelEdit(): void {
        editingItemId = null;
        editName = '';
        editQuantity = '';
        editCategory = '';
        editNotes = '';
    }

    async function saveEdit(itemId: number): Promise<void> {
        if (saving) return;

        saving = true;
        error = '';
        message = '';

        try {
            const input = inputFromForm(
                editName,
                editQuantity,
                editCategory,
                editNotes
            );

            if (!input.name) {
                throw new Error('Enter an item name.');
            }

            await updateGroceryItem(itemId, input);
            cancelEdit();
            await refreshState();
            message = 'Item updated.';
        } catch (e) {
            error = e instanceof Error
                ? e.message
                : 'Unable to update item.';
        } finally {
            saving = false;
        }
    }

    async function removeItem(item: GroceryItem): Promise<void> {
        if (saving) return;

        const confirmed = window.confirm(
            `Delete "${item.name}" from the grocery list?`
        );

        if (!confirmed) return;

        saving = true;
        error = '';
        message = '';

        try {
            await deleteGroceryItem(item.item_id);
            await refreshState();
            message = 'Item deleted.';
        } catch (e) {
            error = e instanceof Error
                ? e.message
                : 'Unable to delete item.';
        } finally {
            saving = false;
        }
    }

    async function clearPurchased(): Promise<void> {
        if (saving || !groceryState) return;

        const purchasedCount = groceryState.items.filter(
            item => item.checked
        ).length;

        if (purchasedCount === 0) return;

        const confirmed = window.confirm(
            `Remove all ${purchasedCount} purchased items from the list?\n\n` +
            'Your frequently purchased suggestions will be preserved.'
        );

        if (!confirmed) return;

        saving = true;
        error = '';
        message = '';

        try {
            await clearPurchasedGroceryItems();
            await refreshState();
            message = 'Purchased items cleared.';
        } catch (e) {
            error = e instanceof Error
                ? e.message
                : 'Unable to clear purchased items.';
        } finally {
            saving = false;
        }
    }

    function itemsForCategory(
        items: GroceryItem[],
        selectedCategory: GroceryCategory | null
    ): GroceryItem[] {
        return items.filter(item => item.category === selectedCategory);
    }

    function categoryLabel(categoryValue: GroceryCategory | null): string {
        return categoryValue ?? 'Uncategorized';
    }

    async function refreshIfVisible(): Promise<void> {
        if (
            document.visibilityState !== 'visible' ||
            saving ||
            Date.now() - lastRefreshAt < POLL_INTERVAL_MS - 500
        ) {
            return;
        }

        try {
            await refreshState();
            error = '';
        } catch {
            // Do not replace the currently displayed list with an error
            // merely because a background refresh failed.
        }
    }

    async function decrementSuggestion(suggestionName: string): Promise<void> {
        if (saving) return;

        saving = true;
        error = '';
        message = '';

        try {
            await decrementGrocerySuggestion(suggestionName);
            await refreshState();
            message = `Decreased the purchase count for ${suggestionName}.`;
        } catch (e) {
            error = e instanceof Error
                ? e.message
                : 'Unable to decrease suggestion count.';
        } finally {
            saving = false;
        }
    }

    async function removeSuggestion(suggestionName: string): Promise<void> {
        if (saving) return;

        const confirmed = window.confirm(
            `Remove "${suggestionName}" from frequently purchased?`
        );

        if (!confirmed) return;

        saving = true;
        error = '';
        message = '';

        try {
            await removeGrocerySuggestion(suggestionName);
            await refreshState();
            message = `${suggestionName} removed from frequently purchased.`;
        } catch (e) {
            error = e instanceof Error
                ? e.message
                : 'Unable to remove suggestion.';
        } finally {
            saving = false;
        }
    }

    onMount(() => {
        void load();

        const intervalId = window.setInterval(() => {
            void refreshIfVisible();
        }, POLL_INTERVAL_MS);

        const handleFocus = (): void => {
            lastRefreshAt = 0;
            void refreshIfVisible();
        };

        const handleVisibility = (): void => {
            if (document.visibilityState === 'visible') {
                lastRefreshAt = 0;
                void refreshIfVisible();
            }
        };

        window.addEventListener('focus', handleFocus);
        document.addEventListener('visibilitychange', handleVisibility);

        return () => {
            window.clearInterval(intervalId);
            window.removeEventListener('focus', handleFocus);
            document.removeEventListener(
                'visibilitychange',
                handleVisibility
            );
        };
    });
</script>

<svelte:head>
    <title>Groceries | Home</title>
    <meta
        name="description"
        content="Manage the shared grocery shopping list."
    />
</svelte:head>

<section class="feature">
    <h1>Groceries</h1>

    {#if loading}
        <p>Loading grocery list…</p>
    {:else if groceryState}
        {#if groceryState.suggestions.length > 0}
            <section class="panel">
                <h2>Frequently purchased</h2>
                <p class="muted">
                    Tap an item to add it to the list.
                </p>

                <div class="suggestions">
                    {#each groceryState.suggestions as suggestion (suggestion.name.toLowerCase())}
                        <div class="suggestion">
                            <button
                                class="suggestion-add"
                                onclick={() => addSuggestion(suggestion.name)}
                                disabled={saving}
                                title={`Add ${suggestion.name} to the grocery list`}
                            >
                                <span>{suggestion.name}</span>
                                <span class="suggestion-count">
                                    {suggestion.purchase_count}
                                </span>
                                <span aria-hidden="true">+</span>
                            </button>

                            <button
                                class="suggestion-action"
                                onclick={() => decrementSuggestion(suggestion.name)}
                                disabled={saving || suggestion.purchase_count === 0}
                                aria-label={`Decrease ${suggestion.name} purchase count`}
                                title="Decrease purchase count"
                            >
                                −
                            </button>

                            <button
                                class="suggestion-action suggestion-remove"
                                onclick={() => removeSuggestion(suggestion.name)}
                                disabled={saving}
                                aria-label={`Remove ${suggestion.name} from frequently purchased`}
                                title="Remove suggestion"
                            >
                                ×
                            </button>
                        </div>
                    {/each}
                </div>
            </section>
        {/if}

        <section class="panel">
            <h2>Add an item</h2>

            <form
                onsubmit={(event) => {
                    event.preventDefault();
                    void addItem();
                }}
            >
                <label>
                    Item name
                    <input
                        bind:value={name}
                        maxlength="120"
                        placeholder="e.g. Milk"
                        autocomplete="off"
                        required
                    />
                </label>

                <div class="form-grid">
                    <label>
                        Quantity
                        <input
                            bind:value={quantity}
                            maxlength="40"
                            placeholder="e.g. 2 litres"
                        />
                    </label>

                    <label>
                        Category
                        <select bind:value={category}>
                            <option value="">Uncategorized</option>
                            {#each GROCERY_CATEGORIES as option}
                                <option value={option}>{option}</option>
                            {/each}
                        </select>
                    </label>
                </div>

                <label>
                    Notes
                    <input
                        bind:value={notes}
                        maxlength="500"
                        placeholder="Optional"
                    />
                </label>

                <button type="submit" disabled={saving || !name.trim()}>
                    Add to list
                </button>
            </form>
        </section>

        {@const categories = [
            ...GROCERY_CATEGORIES,
            null
        ]}

        {@const purchasedCount = groceryState.items.filter(item => item.checked).length}

        {#if groceryState.items.length === 0}
            <section class="panel empty-state">
                <p>Your grocery list is empty.</p>
                <p class="muted">
                    Add an item above or use one of your frequent suggestions.
                </p>
            </section>
        {:else}
            {#each categories as selectedCategory}
                {@const categoryItems = itemsForCategory(
                    groceryState.items,
                    selectedCategory
                )}

                {#if categoryItems.length > 0}
                    <section class="panel">
                        <h2>{categoryLabel(selectedCategory)}</h2>

                        <ul class="grocery-list">
                            {#each categoryItems as item (item.item_id)}
                                <li class:checked-item={item.checked}>
                                    {#if editingItemId === item.item_id}
                                        <div class="edit-form">
                                            <label>
                                                Name
                                                <input
                                                    bind:value={editName}
                                                    maxlength="120"
                                                />
                                            </label>

                                            <div class="form-grid">
                                                <label>
                                                    Quantity
                                                    <input
                                                        bind:value={editQuantity}
                                                        maxlength="40"
                                                    />
                                                </label>

                                                <label>
                                                    Category
                                                    <select bind:value={editCategory}>
                                                        <option value="">Uncategorized</option>
                                                        {#each GROCERY_CATEGORIES as option}
                                                            <option value={option}>{option}</option>
                                                        {/each}
                                                    </select>
                                                </label>
                                            </div>

                                            <label>
                                                Notes
                                                <input
                                                    bind:value={editNotes}
                                                    maxlength="500"
                                                />
                                            </label>

                                            <div class="button-row">
                                                <button
                                                    onclick={() => saveEdit(item.item_id)}
                                                    disabled={saving || !editName.trim()}
                                                >
                                                    Save
                                                </button>

                                                <button
                                                    class="secondary-button"
                                                    onclick={cancelEdit}
                                                    disabled={saving}
                                                >
                                                    Cancel
                                                </button>
                                            </div>
                                        </div>
                                    {:else}
                                        <div class="item-main">
                                            <label class="item-check">
                                                <input
                                                    type="checkbox"
                                                    checked={item.checked}
                                                    onchange={() => toggleItem(item)}
                                                    disabled={saving}
                                                />

                                                <span class="item-text">
                                                    <strong>{item.name}</strong>

                                                    {#if item.quantity}
                                                        <span class="item-quantity">
                                                            {item.quantity}
                                                        </span>
                                                    {/if}
                                                </span>
                                            </label>

                                            <div class="item-actions">
                                                <button
                                                    class="text-button"
                                                    onclick={() => beginEdit(item)}
                                                    disabled={saving}
                                                >
                                                    Edit
                                                </button>

                                                <button
                                                    class="text-button delete-text"
                                                    onclick={() => removeItem(item)}
                                                    disabled={saving}
                                                >
                                                    Delete
                                                </button>
                                            </div>
                                        </div>

                                        {#if item.notes}
                                            <p class="item-notes">{item.notes}</p>
                                        {/if}

                                        {#if item.checked && item.checked_at_ms !== null}
                                            <p class="muted item-timestamp">
                                                Purchased
                                                {new Date(item.checked_at_ms).toLocaleString()}
                                            </p>
                                        {/if}
                                    {/if}
                                </li>
                            {/each}
                        </ul>
                    </section>
                {/if}
            {/each}
        {/if}

        {#if purchasedCount > 0}
            <section class="purchased-actions">
                <span>
                    {purchasedCount}
                    {purchasedCount === 1 ? 'item' : 'items'} purchased
                </span>

                <button
                    class="clear-button"
                    onclick={clearPurchased}
                    disabled={saving}
                >
                    Clear purchased
                </button>
            </section>
        {/if}
    {:else}
        <section class="panel">
            <p>Grocery data is unavailable.</p>
        </section>
    {/if}

    {#if message}
        <p role="status" class="success">{message}</p>
    {/if}

    {#if error}
        <p role="alert" class="error">{error}</p>
    {/if}
</section>

<style>
    .feature {
        width: 100%;
        max-width: 42rem;
        margin: 0 auto;
    }

    h1 {
        margin-bottom: 1.25rem;
    }

    .panel {
        margin: 1rem 0;
        padding: 1rem;
        border: 1px solid #dedede;
        border-radius: 1rem;
        background: white;
    }

    h2 {
        margin-top: 0;
        font-size: 1.1rem;
    }

    label {
        display: grid;
        gap: 0.4rem;
        margin: 0.8rem 0;
        font-weight: 600;
    }

    input:not([type="checkbox"]),
    select {
        box-sizing: border-box;
        width: 100%;
        min-height: 2.7rem;
        padding: 0.5rem;
        border: 1px solid #bbb;
        border-radius: 0.5rem;
        background: white;
        font: inherit;
    }

    button {
        min-height: 2.7rem;
        padding: 0.6rem 1rem;
        border: 0;
        border-radius: 0.6rem;
        background: #244c83;
        color: white;
        font: inherit;
        font-weight: 600;
        cursor: pointer;
    }

    button:disabled {
        opacity: 0.55;
        cursor: default;
    }

    .form-grid {
        display: grid;
        grid-template-columns: 1fr 1fr;
        gap: 0.75rem;
    }

    .suggestions {
        display: flex;
        flex-wrap: wrap;
        gap: 0.5rem;
    }

    .suggestion {
        display: flex;
        align-items: center;
        gap: 0.15rem;
        min-height: 2.4rem;
        padding: 0.2rem 0.35rem 0.2rem 0.65rem;
        border: 1px solid #cbd5e1;
        border-radius: 999px;
        background: #f4f7fb;
        color: #183b72;
    }

    .suggestion-add {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        min-height: 2rem;
        padding: 0.15rem 0.2rem;
        background: transparent;
        color: #183b72;
        font-size: 0.9rem;
    }

    .suggestion-count {
        color: #68778b;
        font-size: 0.75rem;
    }

    .suggestion-action {
        display: grid;
        place-items: center;
        width: 1.8rem;
        min-height: 1.8rem;
        padding: 0;
        border-radius: 50%;
        background: #e2e8f0;
        color: #26364b;
        font-size: 1.1rem;
        line-height: 1;
    }

    .suggestion-remove {
        background: transparent;
        color: #a32b2b;
        font-size: 1.25rem;
    }

    .muted {
        color: #666;
        font-size: 0.88rem;
    }

    .grocery-list {
        margin: 0;
        padding: 0;
        list-style: none;
    }

    .grocery-list li {
        padding: 0.8rem 0;
        border-bottom: 1px solid #eee;
    }

    .grocery-list li:last-child {
        border-bottom: 0;
    }

    .item-main {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 0.5rem;
    }

    .item-check {
        display: flex;
        flex: 1;
        align-items: center;
        gap: 0.7rem;
        margin: 0;
        font-weight: 400;
    }

    .item-check input {
        width: 1.25rem;
        height: 1.25rem;
        flex: 0 0 auto;
        accent-color: #244c83;
    }

    .item-text {
        display: flex;
        flex-wrap: wrap;
        align-items: baseline;
        gap: 0.5rem;
    }

    .item-quantity {
        color: #666;
        font-size: 0.88rem;
    }

    .item-actions {
        display: flex;
        flex: 0 0 auto;
        gap: 0.3rem;
    }

    .text-button {
        min-height: 2rem;
        padding: 0.3rem 0.5rem;
        background: transparent;
        color: #244c83;
        font-size: 0.8rem;
    }

    .delete-text {
        color: #a32b2b;
    }

    .checked-item .item-text {
        color: #777;
        text-decoration: line-through;
    }

    .item-notes {
        margin: 0.35rem 0 0 2rem;
        color: #666;
        font-size: 0.85rem;
    }

    .item-timestamp {
        margin: 0.35rem 0 0 2rem;
    }

    .edit-form {
        display: grid;
        gap: 0.3rem;
    }

    .button-row {
        display: flex;
        flex-wrap: wrap;
        gap: 0.6rem;
    }

    .secondary-button {
        background: #e8edf4;
        color: #26364b;
    }

    .purchased-actions {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 0.75rem;
        margin: 1rem 0;
        padding: 0.5rem 0;
        color: #555;
        font-size: 0.9rem;
    }

    .clear-button {
        background: #a32b2b;
    }

    .empty-state {
        text-align: center;
    }

    .error {
        color: #a32020;
    }

    .success {
        color: #176b38;
    }

    @media (max-width: 420px) {
        .form-grid {
            grid-template-columns: 1fr;
            gap: 0;
        }

        .item-main {
            align-items: flex-start;
        }

        .item-actions {
            flex-direction: column;
        }
    }
</style>
