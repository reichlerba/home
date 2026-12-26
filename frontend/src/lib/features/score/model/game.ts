import type {
    ScoreDirection,
    ScoreEvent,
    ScoreGame,
    ScorePlayer
} from './types';

function createId(): string {
    return crypto.randomUUID();
}

function updatedGame(
    game: ScoreGame,
    changes: Partial<Pick<ScoreGame, 'players' | 'events'>>,
    now: number
): ScoreGame {
    return {
        ...game,
        ...changes,
        updatedAt: now
    };
}

export function createGame(now = Date.now()): ScoreGame {
    return {
        version: 1,
        id: createId(),
        createdAt: now,
        updatedAt: now,
        players: [],
        events: []
    };
}

export function addPlayer(
    game: ScoreGame,
    name: string,
    position: number,
    now = Date.now()
): ScoreGame {
    const trimmedName = name.trim();

    if (!trimmedName) {
        throw new Error('Enter a player name.');
    }

    if (trimmedName.length > 40) {
        throw new Error('Player names must be 40 characters or fewer.');
    }

    if (
        !Number.isInteger(position) ||
        position < 0 ||
        position > game.players.length
    ) {
        throw new Error('Invalid player position.');
    }

    const player: ScorePlayer = {
        id: createId(),
        name: trimmedName,
        createdAt: now
    };

    const players = [...game.players];
    players.splice(position, 0, player);

    return updatedGame(game, { players }, now);
}

export function renamePlayer(
    game: ScoreGame,
    playerId: string,
    name: string,
    now = Date.now()
): ScoreGame {
    const trimmedName = name.trim();

    if (!trimmedName) {
        throw new Error('Enter a player name.');
    }

    if (trimmedName.length > 40) {
        throw new Error('Player names must be 40 characters or fewer.');
    }

    if (!game.players.some(player => player.id === playerId)) {
        throw new Error('Player not found.');
    }

    const players = game.players.map(player =>
        player.id === playerId
            ? { ...player, name: trimmedName }
            : player
    );

    return updatedGame(game, { players }, now);
}

export function removePlayer(
    game: ScoreGame,
    playerId: string,
    now = Date.now()
): ScoreGame {
    if (!game.players.some(player => player.id === playerId)) {
        throw new Error('Player not found.');
    }

    return updatedGame(
        game,
        {
            players: game.players.filter(player => player.id !== playerId),

            // Removing a player also removes their score history.
            events: game.events.filter(event => event.playerId !== playerId)
        },
        now
    );
}

export function calculateTotals(
    game: ScoreGame
): Record<string, number> {
    const totals: Record<string, number> = {};

    for (const player of game.players) {
        totals[player.id] = 0;
    }

    for (const event of game.events) {
        totals[event.playerId] =
            (totals[event.playerId] ?? 0) + event.delta;
    }

    return totals;
}

export function getPlayerRankings(
    game: ScoreGame
): Record<string, number> {
    const totals = calculateTotals(game);

    // This is a separate temporary array. The actual player/turn order
    // stored in game.players is never modified.
    const rankedPlayers = game.players
        .map((player, index) => ({
            playerId: player.id,
            total: totals[player.id] ?? 0,
            originalIndex: index
        }))
        .sort((a, b) =>
            b.total - a.total ||
            a.originalIndex - b.originalIndex
        );

    const rankings: Record<string, number> = {};
    let previousTotal: number | null = null;
    let previousRank = 0;

    for (let i = 0; i < rankedPlayers.length; i++) {
        const entry = rankedPlayers[i];

        const rank = entry.total === previousTotal
            ? previousRank
            : i + 1;

        rankings[entry.playerId] = rank;
        previousTotal = entry.total;
        previousRank = rank;
    }

    return rankings;
}

export function getPlayerTurnNums(
    game: ScoreGame
): Record<string, number> {
    const turnNums: Record<string, number> = {};

    for (const player of game.players) {
        turnNums[player.id] = 0;
    }

    for (const event of game.events) {
        turnNums[event.playerId] =
            (turnNums[event.playerId] ?? 0) + 1;
    }

    return turnNums;
}

export function recordScore(
    game: ScoreGame,
    playerId: string,
    direction: ScoreDirection,
    amount: number,
    now = Date.now()
): ScoreGame {
    if (!game.players.some(player => player.id === playerId)) {
        throw new Error('Player not found.');
    }

    if (!Number.isSafeInteger(amount) || amount <= 0) {
        throw new Error('Enter a positive whole-number score.');
    }

    const delta = direction * amount;
    const currentTotal = calculateTotals(game)[playerId] ?? 0;

    if (!Number.isSafeInteger(currentTotal + delta)) {
        throw new Error('That score would exceed the supported number range.');
    }

    const event: ScoreEvent = {
        id: createId(),
        playerId,
        kind: 'score',
        delta,
        createdAt: now
    };

    return updatedGame(
        game,
        { events: [...game.events, event] },
        now
    );
}

export function recordSkip(
    game: ScoreGame,
    playerId: string,
    now = Date.now()
): ScoreGame {
    if (!game.players.some(player => player.id === playerId)) {
        throw new Error('Player not found.');
    }

    const event: ScoreEvent = {
        id: createId(),
        playerId,
        kind: 'skip',
        delta: 0,
        createdAt: now
    };

    return updatedGame(
        game,
        { events: [...game.events, event] },
        now
    );
}

export function undoLastEvent(
    game: ScoreGame,
    now = Date.now()
): ScoreGame {
    if (game.events.length === 0) {
        return game;
    }

    return updatedGame(
        game,
        { events: game.events.slice(0, -1) },
        now
    );
}
