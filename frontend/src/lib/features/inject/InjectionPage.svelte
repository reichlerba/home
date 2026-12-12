<svelte:options runes={true} />

<script lang="ts">
    import { onMount } from 'svelte';

    import {
        adjustInjectionInventory,
        clearInjectionReminder,
        deleteInjection,
        getInjectionState,
        recordInjection,
        setInjectionReminder,
        updateInjectionSettings
    } from './api';

    import type {
        InjectionSide,
        InjectionState
    } from './types';

    let injectionState: InjectionState | null = $state(null);
    let loading = $state(true);
    let saving = $state(false);
    let error = $state('');
    let message = $state('');

    let actualDateTime = $state('');
    let actualSide: InjectionSide = $state('left');

    let intervalDays = $state(14);
    let reminderTime = $state('16:00');
    let reminderDateTime = $state('');

    function localDateString(date: Date): string {
        const year = date.getFullYear();
        const month = String(date.getMonth() + 1).padStart(2, '0');
        const day = String(date.getDate()).padStart(2, '0');

        return `${year}-${month}-${day}`;
    }

    function toLocalDateTimeInput(date: Date): string {
        const year = date.getFullYear();
        const month = String(date.getMonth() + 1).padStart(2, '0');
        const day = String(date.getDate()).padStart(2, '0');
        const hour = String(date.getHours()).padStart(2, '0');
        const minute = String(date.getMinutes()).padStart(2, '0');

        return `${year}-${month}-${day}T${hour}:${minute}`;
    }

    function parseLocalDateTime(value: string): {
        date: string;
        time: string;
        utcMs: number;
        timeZone: string;
    } {
        const parsed = new Date(value);

        if (
            !Number.isFinite(parsed.getTime()) ||
            toLocalDateTimeInput(parsed) !== value
        ) {
            throw new Error(
                'The selected local date/time is invalid. Check whether it falls in a daylight-saving time gap.'
            );
        }

        const timeZone =
            Intl.DateTimeFormat().resolvedOptions().timeZone;

        if (!timeZone) {
            throw new Error('Unable to determine the device time zone.');
        }

        return {
            date: value.slice(0, 10),
            time: value.slice(11, 16),
            utcMs: parsed.getTime(),
            timeZone
        };
    }

    function applyState(next: InjectionState): void {
        injectionState = next;

        intervalDays = next.settings.interval_days;
        reminderTime = next.settings.reminder_time;

        reminderDateTime =
            `${next.scheduled_reminder.date}T${next.scheduled_reminder.time}`;

        actualSide = next.recommended_next.side;
    }

    async function refreshState(): Promise<void> {
        const today = localDateString(new Date());
        applyState(await getInjectionState(today));
    }

    async function load(): Promise<void> {
        loading = true;
        error = '';

        try {
            await refreshState();
        } catch (e) {
            error = e instanceof Error ? e.message : 'Unable to load injections.';
        } finally {
            loading = false;
        }
    }

    async function record(): Promise<void> {
        saving = true;
        error = '';
        message = '';

        try {
            const actual = parseLocalDateTime(actualDateTime);

            const result = await recordInjection({
                request_id: crypto.randomUUID(),
                occurred_at_utc_ms: actual.utcMs,
                local_date: actual.date,
                local_time: actual.time,
                time_zone: actual.timeZone,
                side: actualSide
            });

            applyState(result);

            message = result.inventory_warning
                ? 'Injection recorded. Pen inventory was already zero.'
                : 'Injection recorded.';
            actualDateTime = toLocalDateTimeInput(new Date());
        } catch (e) {
            error = e instanceof Error ? e.message : 'Unable to record injection.';
        } finally {
            saving = false;
        }
    }

    async function saveSettings(): Promise<void> {
        saving = true;
        error = '';
        message = '';

        try {
            await updateInjectionSettings({
                interval_days: intervalDays,
                reminder_time: reminderTime
            });

            await refreshState();

            message = 'Injection settings saved.';
        } catch (e) {
            error = e instanceof Error ? e.message : 'Unable to save settings.';
        } finally {
            saving = false;
        }
    }

    async function saveReminder(): Promise<void> {
        saving = true;
        error = '';
        message = '';

        try {
            if (!reminderDateTime) {
                throw new Error('Choose a reminder date and time.');
            }

            const date = reminderDateTime.slice(0, 10);
            const time = reminderDateTime.slice(11, 16);

            await setInjectionReminder({ date, time });
            await refreshState();
            message = 'Reminder schedule saved.';
        } catch (e) {
            error = e instanceof Error ? e.message : 'Unable to save reminder.';
        } finally {
            saving = false;
        }
    }

    async function resetReminder(): Promise<void> {
        saving = true;
        error = '';
        message = '';

        try {
            await clearInjectionReminder();
            await refreshState();
            message = 'Reminder now follows the recommendation.';
        } catch (e) {
            error = e instanceof Error ? e.message : 'Unable to reset reminder.';
        } finally {
            saving = false;
        }
    }

    async function removeInjection(
        injectionId: number,
        localDate: string,
        localTime: string
    ): Promise<void> {
        const confirmed = window.confirm(
            `Delete the injection recorded on ${localDate} at ${localTime}?\n\n` +
            'If this injection reduced your pen inventory, one pen will be restored.'
        );

        if (!confirmed) {
            return;
        }

        saving = true;
        error = '';
        message = '';

        try {
            await deleteInjection(injectionId);

            // Reload the authoritative shared state from the backend.
            await refreshState();

            message = 'Injection removed from history.';
        } catch (e) {
            error = e instanceof Error
                ? e.message
                : 'Unable to delete injection.';
        } finally {
            saving = false;
        }
    }

    async function changeInventory(delta: number): Promise<void> {
        saving = true;
        error = '';
        message = '';

        try {
            await adjustInjectionInventory({ delta });
            await refreshState();
            message = 'Pen inventory updated.';
        } catch (e) {
            error = e instanceof Error ? e.message : 'Unable to update inventory.';
        } finally {
            saving = false;
        }
    }

    onMount(() => {
        actualDateTime = toLocalDateTimeInput(new Date());
        void load();
    });
</script>

<svelte:head>
    <title>Injection | Home</title>
    <meta
        name="description"
        content="Track injection history, reminders, and pen inventory."
    />
</svelte:head>

<section class="feature">
    <h1>Injection</h1>

    {#if loading}
        <p>Loading injection data…</p>
    {:else if injectionState}
        <section class="panel">
            <h2>Next injection</h2>

            <p class="primary-value">
                {injectionState.recommended_next.date}
                at
                {injectionState.recommended_next.time}
            </p>

            <p>
                Recommended side:
                <strong>{injectionState.recommended_next.side}</strong>
            </p>

            <p>
                Scheduled reminder:
                <strong>
                    {injectionState.scheduled_reminder.date}
                    at
                    {injectionState.scheduled_reminder.time}
                </strong>
            </p>

            {#if injectionState.scheduled_reminder.source === 'manual'}
                <p class="muted">Using your manual reminder override.</p>
            {/if}
        </section>

        <section class="panel">
            <h2>Record an injection</h2>

            <label>
                Actual date and time
                <input type="datetime-local" bind:value={actualDateTime} />
            </label>

            <label>
                Injection side
                <select bind:value={actualSide}>
                    <option value="left">Left</option>
                    <option value="right">Right</option>
                </select>
            </label>

            <button onclick={record} disabled={saving}>
                Record injection
            </button>
        </section>

        <section class="panel">
            <h2>Pen inventory</h2>

            <p class="primary-value">
                {injectionState.inventory.pens_remaining}
                {injectionState.inventory.pens_remaining === 1 ? 'pen' : 'pens'} remaining
            </p>

            <div class="button-row">
                <button
                    onclick={() => changeInventory(-1)}
                    disabled={saving || injectionState.inventory.pens_remaining === 0}
                >
                    Remove one
                </button>

                <button onclick={() => changeInventory(1)} disabled={saving}>
                    Add one
                </button>
            </div>
        </section>

        <section class="panel">
            <h2>Injection settings</h2>

            <label>
                Interval (calendar days)
                <input
                    type="number"
                    min="1"
                    max="365"
                    bind:value={intervalDays}
                />
            </label>

            <label>
                Recommended reminder time
                <input type="time" bind:value={reminderTime} />
            </label>

            <button onclick={saveSettings} disabled={saving}>
                Save settings
            </button>
        </section>

        <section class="panel">
            <h2>Scheduled reminder</h2>

            <p class="muted">
                This can differ from the calculated recommendation.
            </p>

            <label>
                Reminder date and time
                <input
                    type="datetime-local"
                    bind:value={reminderDateTime}
                />
            </label>

            <div class="button-row">
                <button onclick={saveReminder} disabled={saving}>
                    Save reminder
                </button>

                <button onclick={resetReminder} disabled={saving}>
                    Use recommendation
                </button>
            </div>
        </section>

        <section class="panel">
            <h2>Injection history</h2>

            {#if injectionState.injections.length === 0}
                <p>No injections recorded yet.</p>
            {:else}
                <ul class="history">
                    {#each injectionState.injections as injection (injection.injection_id)}
                        <li>
                            <div class="history-details">
                                <strong>
                                    {injection.local_date}
                                    at
                                    {injection.local_time}
                                </strong>

                                <span>{injection.side} side</span>
                            </div>

                            <button
                                class="delete-button"
                                onclick={() => removeInjection(
                                    injection.injection_id,
                                    injection.local_date,
                                    injection.local_time
                                )}
                                disabled={saving}
                                aria-label={`Delete injection from ${injection.local_date}`}
                            >
                                Delete
                            </button>
                        </li>
                    {/each}
                </ul>
            {/if}
        </section>
    {:else}
        <p>Injection data is unavailable.</p>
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

    .panel {
        margin: 1rem 0;
        padding: 1rem;
        border: 1px solid #dedede;
        border-radius: 1rem;
        background: white;
    }

    h1 {
        margin-bottom: 1.25rem;
    }

    h2 {
        margin-top: 0;
        font-size: 1.1rem;
    }

    label {
        display: grid;
        gap: 0.4rem;
        margin: 0.9rem 0;
        font-weight: 600;
    }

    input,
    select {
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
    }

    button:disabled {
        opacity: 0.55;
    }

    .button-row {
        display: flex;
        flex-wrap: wrap;
        gap: 0.6rem;
    }

    .primary-value {
        font-size: 1.3rem;
        font-weight: 700;
    }

    .muted {
        color: #666;
        font-size: 0.9rem;
    }

    .history {
        padding-left: 1.2rem;
    }

    .history li {
        display: flex;
        flex-wrap: wrap;
        justify-content: space-between;
        gap: 0.4rem;
        padding: 0.6rem 0;
        border-bottom: 1px solid #eee;
    }

    .history-details {
        display: grid;
        gap: 0.25rem;
    }

    .delete-button {
        min-height: 2.2rem;
        padding: 0.4rem 0.75rem;
        background: #a32b2b;
        font-size: 0.85rem;
    }

    .error {
        color: #a32020;
    }

    .success {
        color: #176b38;
    }
</style>
