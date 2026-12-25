<svelte:options runes={true} />

<script lang="ts">
    import { onMount } from 'svelte';

    import PlayerEditor from './components/PlayerEditor.svelte';
    import PlayerList from './components/PlayerList.svelte';
    import ScoreHistory from './components/ScoreHistory.svelte';

    import {
        addPlayer,
        calculateTotals,
        createGame,
        getPlayerRankings,
        recordScore,
        recordSkip,
        removePlayer,
        renamePlayer,
        undoLastEvent
    } from './model/game';

    import type {
        ScoreDirection,
        ScoreGame,
        ScorePlayer
    } from './model/types';

    import { LocalScoreStorage } from './storage/LocalScoreStorage';

    const storage = new LocalScoreStorage();

    let game = $state<ScoreGame | null>(null);

    let loading = $state(true);
    let saving = $state(false);
    let loadFailed = $state(false);

    let error = $state('');
    let message = $state('');

    let playerName = $state('');
    let insertionIndex = $state('0');
    let amount = $state('');

    let editingPlayerId: string | null = $state(null);

    const totals = $derived(
        game ? calculateTotals(game) : {}
    );

    const rankings = $derived(
        game ? getPlayerRankings(game) : {}
    );

    const playerNames = $derived(
        game
            ? Object.fromEntries(
                game.players.map(player => [player.id, player.name])
            )
            : {}
    );

    const parsedAmount = $derived(parseAmount(amount));

    const editingPlayer = $derived(
        game?.players.find(player => player.id === editingPlayerId) ?? null
    );

    function parseAmount(value: string): number | null {
        if (!/^\d+$/.test(value.trim())) {
            return null;
        }

        const parsed = Number(value);

        return Number.isSafeInteger(parsed) && parsed > 0
            ? parsed
            : null;
    }

    function errorMessage(value: unknown, fallback: string): string {
        return value instanceof Error ? value.message : fallback;
    }

    async function load(): Promise<void> {
        loading = true;
        error = '';
        loadFailed = false;

        try {
            game = await storage.load();
        } catch (e) {
            game = null;
            loadFailed = true;
            error = errorMessage(e, 'Unable to load the saved game.');
        } finally {
            loading = false;
        }
    }

    async function persist(
        nextGame: ScoreGame,
        successMessage: string
    ): Promise<void> {
        if (saving) return;

        saving = true;
        error = '';
        message = '';

        try {
            await storage.save(nextGame);

            game = nextGame;
            loadFailed = false;
            message = successMessage;
        } catch (e) {
            error = errorMessage(e, 'Unable to save the game.');
        } finally {
            saving = false;
        }
    }

    async function addNewPlayer(): Promise<void> {
        if (saving || loading || loadFailed) return;

        try {
            const baseGame = game ?? createGame();
            const requestedPosition = Number(insertionIndex);
            const position = Math.min(
                Math.max(0, requestedPosition),
                baseGame.players.length
            );

            const nextGame = addPlayer(
                baseGame,
                playerName,
                position
            );

            await persist(nextGame, `${playerName.trim()} added.`);

            if (!error) {
                playerName = '';
                insertionIndex = String(nextGame.players.length);
            }
        } catch (e) {
            error = errorMessage(e, 'Unable to add player.');
        }
    }

    async function changeScore(
        playerId: string,
        direction: ScoreDirection
    ): Promise<void> {
        if (!game || saving || loading || loadFailed) return;

        if (parsedAmount === null) {
            error = 'Enter a positive whole-number score first.';
            return;
        }

        try {
            const nextGame = recordScore(
                game,
                playerId,
                direction,
                parsedAmount
            );

            await persist(
                nextGame,
                direction > 0 ? 'Points added.' : 'Points subtracted.'
            );
        } catch (e) {
            error = errorMessage(e, 'Unable to record the score.');
        }
    }

    async function skipPlayer(playerId: string): Promise<void> {
        if (!game || saving || loading || loadFailed) return;

        try {
            await persist(
                recordSkip(game, playerId),
                'Skip recorded.'
            );
        } catch (e) {
            error = errorMessage(e, 'Unable to record the skip.');
        }
    }

    async function savePlayerName(name: string): Promise<void> {
        if (!game || !editingPlayerId || saving) return;

        try {
            const nextGame = renamePlayer(
                game,
                editingPlayerId,
                name
            );

            await persist(nextGame, 'Player renamed.');

            if (!error) {
                editingPlayerId = null;
            }
        } catch (e) {
            error = errorMessage(e, 'Unable to rename player.');
        }
    }

    function beginEdit(player: ScorePlayer): void {
        editingPlayerId = player.id;
        error = '';
        message = '';
    }

    function cancelEdit(): void {
        editingPlayerId = null;
    }

    async function deletePlayer(player: ScorePlayer): Promise<void> {
        if (!game || saving) return;

        const confirmed = window.confirm(
            `Remove "${player.name}" from this game?\n\n` +
            'Their score history will also be deleted.'
        );

        if (!confirmed) return;

        try {
            const nextGame = removePlayer(game, player.id);

            await persist(nextGame, `${player.name} removed.`);

            if (!error) {
                if (editingPlayerId === player.id) {
                    editingPlayerId = null;
                }

                insertionIndex = String(
                    Math.min(Number(insertionIndex), nextGame.players.length)
                );
            }
        } catch (e) {
            error = errorMessage(e, 'Unable to remove player.');
        }
    }

    async function undo(): Promise<void> {
        if (!game || saving || game.events.length === 0) return;

        await persist(
            undoLastEvent(game),
            'Last event undone.'
        );
    }

    async function resetGame(): Promise<void> {
        if (saving || loading) return;

        const prompt = loadFailed
            ? 'The saved game could not be read. Clear the unreadable saved data?'
            : 'Reset this game?\n\nAll players and score history will be permanently cleared from this device.';

        if (!window.confirm(prompt)) return;

        saving = true;
        error = '';
        message = '';

        try {
            await storage.clear();

            game = null;
            loadFailed = false;
            editingPlayerId = null;
            playerName = '';
            insertionIndex = '0';
            amount = '';

            message = 'Game reset.';
        } catch (e) {
            error = errorMessage(e, 'Unable to reset the game.');
        } finally {
            saving = false;
        }
    }

    onMount(() => {
        void load();
    });
</script>

<svelte:head>
    <title>Score | Home</title>
    <meta
        name="description"
        content="Keep score for card games, darts, and other games."
    />
</svelte:head>

<section class="feature">
    <div class="page-heading">
        <h1>Score</h1>

        {#if game || loadFailed}
            <button
                class="reset-button"
                onclick={resetGame}
                disabled={saving || loading}
            >
                Reset game
            </button>
        {/if}
    </div>

    {#if loading}
        <section class="panel">
            <p>Loading saved game…</p>
        </section>
    {:else if loadFailed}
        <section class="panel">
            <p>The saved game could not be loaded.</p>
            <p class="muted">
                Your saved data has not been overwritten. You can reset it
                if you want to discard the unreadable saved game.
            </p>
        </section>
    {:else}
        <section class="panel">
            <h2>Add a player</h2>

            <form
                onsubmit={(event) => {
                    event.preventDefault();
                    void addNewPlayer();
                }}
            >
                <label>
                    Player name
                    <input
                        bind:value={playerName}
                        maxlength="40"
                        placeholder="e.g. Alex"
                        autocomplete="off"
                        required
                        disabled={saving}
                    />
                </label>

                {#if game && game.players.length > 0}
                    <label>
                        Insert position
                        <select bind:value={insertionIndex} disabled={saving}>
                            <option value="0">Before the first player</option>

                            {#each game.players as player, index (player.id)}
                                <option value={String(index + 1)}>
                                    After {player.name}
                                </option>
                            {/each}
                        </select>
                    </label>
                {/if}

                <button
                    type="submit"
                    disabled={saving || !playerName.trim()}
                >
                    Add player
                </button>
            </form>
        </section>

        {#if !game || game.players.length === 0}
            <section class="panel empty-state">
                <h2>No players yet</h2>
                <p class="muted">
                    Add players above to start a game. Your game will be
                    saved automatically on this device.
                </p>
            </section>
        {:else}
            <section class="panel score-entry">
                <h2>Score amount</h2>

                <label>
                    Points
                    <input
                        type="text"
                        bind:value={amount}
                        min="1"
                        step="1"
                        inputmode="numeric"
                        placeholder="Enter points"
                        disabled={saving}
                    />
                </label>

                <p class="muted">
                    Enter the amount once, then use Add or Subtract beside
                    each player. The amount stays entered for the next action.
                </p>
            </section>

            <PlayerList
                players={game.players}
                {totals}
                {rankings}
                disabled={saving}
                canScore={parsedAmount !== null}
                {editingPlayerId}
                onScore={changeScore}
                onSkip={skipPlayer}
                onEdit={beginEdit}
                onRemove={deletePlayer}
            />

            {#if editingPlayer}
                <section class="panel">
                    <h2>Rename player</h2>

                    <PlayerEditor
                        player={editingPlayer}
                        disabled={saving}
                        onSave={savePlayerName}
                        onCancel={cancelEdit}
                    />
                </section>
            {/if}

            <ScoreHistory
                events={game.events}
                {playerNames}
                disabled={saving}
                onUndo={undo}
            />
        {/if}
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

    .page-heading {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 0.75rem;
        margin-bottom: 1.25rem;
    }

    h1 {
        margin: 0;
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

    input,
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

    .reset-button {
        background: #a32b2b;
        font-size: 0.85rem;
    }

    .muted {
        color: #666;
        font-size: 0.88rem;
    }

    .empty-state {
        text-align: center;
    }

    .score-entry {
        margin-bottom: 0.5rem;
    }

    .score-entry label {
        max-width: 12rem;
    }

    .error {
        color: #a32020;
    }

    .success {
        color: #176b38;
    }

    @media (max-width: 420px) {
        .page-heading {
            align-items: flex-start;
        }
    }
</style>
