<svelte:options runes={true} />

<script lang="ts">
    import type { ScoreEvent } from '../model/types';

    let {
        events,
        playerNames,
        disabled,
        onUndo
    }: {
        events: ScoreEvent[];
        playerNames: Record<string, string>;
        disabled: boolean;
        onUndo: () => void;
    } = $props();

    function describeEvent(event: ScoreEvent): string {
        const playerName = playerNames[event.playerId] ?? 'Unknown player';

        if (event.kind === 'skip') {
            return `${playerName} skipped`;
        }

        const amount = Math.abs(event.delta);

        return event.delta > 0
            ? `${playerName} gained ${amount} points`
            : `${playerName} lost ${amount} points`;
    }
</script>

<section class="panel">
    <div class="history-heading">
        <h2>History</h2>

        <button
            class="secondary-button"
            onclick={onUndo}
            disabled={disabled || events.length === 0}
        >
            Undo last
        </button>
    </div>

    {#if events.length === 0}
        <p class="muted">No score changes yet.</p>
    {:else}
        <ol class="history">
            {#each [...events].reverse() as event (event.id)}
                <li>
                    <div class="event-description">
                        <strong>{describeEvent(event)}</strong>

                        <span class="timestamp">
                            {new Date(event.createdAt).toLocaleString()}
                        </span>
                    </div>

                    {#if event.kind === 'skip'}
                        <span class="event-value skip-value">Skip</span>
                    {:else}
                        <span
                            class="event-value"
                            class:positive={event.delta > 0}
                            class:negative={event.delta < 0}
                        >
                            {event.delta > 0 ? '+' : '−'}{Math.abs(event.delta)}
                        </span>
                    {/if}
                </li>
            {/each}
        </ol>
    {/if}
</section>

<style>
    .panel {
        margin: 1rem 0;
        padding: 1rem;
        border: 1px solid #dedede;
        border-radius: 1rem;
        background: white;
    }

    .history-heading {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 0.75rem;
    }

    h2 {
        margin: 0;
        font-size: 1.1rem;
    }

    button {
        min-height: 2.4rem;
        padding: 0.45rem 0.75rem;
        border: 0;
        border-radius: 0.55rem;
        font: inherit;
        font-size: 0.85rem;
        font-weight: 600;
        cursor: pointer;
    }

    button:disabled {
        opacity: 0.5;
        cursor: default;
    }

    .secondary-button {
        background: #e8edf4;
        color: #26364b;
    }

    .muted {
        color: #666;
        font-size: 0.88rem;
    }

    .history {
        margin: 0.5rem 0 0;
        padding: 0;
        list-style: none;
    }

    .history li {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 0.75rem;
        padding: 0.7rem 0;
        border-bottom: 1px solid #eee;
    }

    .history li:last-child {
        border-bottom: 0;
    }

    .event-description {
        display: grid;
        gap: 0.2rem;
        min-width: 0;
    }

    .event-description strong {
        overflow-wrap: anywhere;
        font-size: 0.9rem;
    }

    .timestamp {
        color: #777;
        font-size: 0.75rem;
    }

    .event-value {
        flex: 0 0 auto;
        font-weight: 700;
        font-variant-numeric: tabular-nums;
    }

    .positive {
        color: #176b38;
    }

    .negative {
        color: #a32b2b;
    }

    .skip-value {
        color: #68778b;
        font-size: 0.8rem;
    }
</style>
