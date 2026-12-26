<svelte:options runes={true} />

<script lang="ts">
    import type {
        ScoreDirection,
        ScorePlayer
    } from '../model/types';

    let {
        players,
        totals,
        rankings,
        turnNums,
        disabled,
        canScore,
        editingPlayerId,
        onScore,
        onSkip,
        onEdit,
        onRemove
    }: {
        players: ScorePlayer[];
        totals: Record<string, number>;
        rankings: Record<string, number>;
        turnNums: Record<string, number>;
        disabled: boolean;
        canScore: boolean;
        editingPlayerId: string | null;
        onScore: (playerId: string, direction: ScoreDirection) => void;
        onSkip: (playerId: string) => void;
        onEdit: (player: ScorePlayer) => void;
        onRemove: (player: ScorePlayer) => void;
    } = $props();
</script>

<section class="panel">
    <h2>Players</h2>

    <ol class="players">
        {#each players as player, index (player.id)}
            <li>
                <div class="player-main">
                    <div class="player-identity">
                        <span class="rank">
                            {rankings[player.id] === 1 ? 
                                '🥇'
                                : rankings[player.id] === 2 ? 
                                    '🥈'
                                    : rankings[player.id] === 3 ? 
                                        '🥉' 
                                        : rankings[player.id]
                            }
                        </span>

                        <div class="player-name">
                            <strong>{player.name}</strong>
                            <span class="turn">
                                {turnNums[player.id] ?? '—'} turn{turnNums[player.id] === 1 ? '' : 's'}
                            </span>
                        </div>
                    </div>

                    <strong class="total">
                        {totals[player.id] ?? 0}
                    </strong>
                </div>

                <div class="player-actions">
                    <button
                        class="add-button"
                        onclick={() => onScore(player.id, 1)}
                        disabled={disabled || !canScore}
                        aria-label={`Add points to ${player.name}`}
                    >
                        + Add
                    </button>

                    <button
                        class="subtract-button"
                        onclick={() => onScore(player.id, -1)}
                        disabled={disabled || !canScore}
                        aria-label={`Subtract points from ${player.name}`}
                    >
                        − Subtract
                    </button>

                    <button
                        class="secondary-button"
                        onclick={() => onSkip(player.id)}
                        disabled={disabled}
                        aria-label={`Record a skip for ${player.name}`}
                    >
                        Skip
                    </button>

                    <button
                        class="text-button"
                        onclick={() => onEdit(player)}
                        disabled={disabled || editingPlayerId !== null}
                    >
                        Rename
                    </button>

                    <button
                        class="text-button delete-text"
                        onclick={() => onRemove(player)}
                        disabled={disabled || editingPlayerId !== null}
                    >
                        Remove
                    </button>
                </div>
            </li>
        {/each}
    </ol>
</section>

<style>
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

    .players {
        margin: 0;
        padding: 0;
        list-style: none;
    }

    .players li {
        padding: 0.85rem 0;
        border-bottom: 1px solid #eee;
    }

    .players li:last-child {
        border-bottom: 0;
    }

    .player-main {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 0.75rem;
    }

    .player-identity {
        display: flex;
        align-items: center;
        gap: 0.65rem;
        min-width: 0;
    }

    .rank {
        display: grid;
        flex: 0 0 auto;
        place-items: center;
        width: 1.8rem;
        height: 1.8rem;
        border-radius: 50%;
        background: #e8edf4;
        color: #26364b;
        font-size: 1.00rem;
        font-weight: 700;
    }

    .player-name {
        display: grid;
        gap: 0.15rem;
        min-width: 0;
    }

    .player-name strong {
        overflow-wrap: anywhere;
    }

    .turn {
        color: #666;
        font-size: 0.78rem;
    }

    .total {
        flex: 0 0 auto;
        font-size: 1.25rem;
        font-variant-numeric: tabular-nums;
    }

    .player-actions {
        display: flex;
        flex-wrap: wrap;
        gap: 0.4rem;
        margin: 0.7rem 0 0 2.45rem;
    }

    button {
        min-height: 2.4rem;
        padding: 0.45rem 0.7rem;
        border: 0;
        border-radius: 0.55rem;
        background: #244c83;
        color: white;
        font: inherit;
        font-size: 0.85rem;
        font-weight: 600;
        cursor: pointer;
    }

    button:disabled {
        opacity: 0.5;
        cursor: default;
    }

    .add-button {
        background: #244c83;
    }

    .subtract-button {
        background: #586779;
    }

    .secondary-button {
        background: #e8edf4;
        color: #26364b;
    }

    .text-button {
        padding-inline: 0.45rem;
        background: transparent;
        color: #244c83;
    }

    .delete-text {
        color: #a32b2b;
    }

    @media (max-width: 420px) {
        .player-actions {
            margin-left: 0;
        }
    }
</style>
