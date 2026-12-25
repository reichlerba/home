import type { ScoreGame } from '../model/types';
import type { ScoreStorage } from './ScoreStorage';

const STORAGE_KEY = 'home.score.game.v1';

function isRecord(value: unknown): value is Record<string, unknown> {
    return (
        typeof value === 'object' &&
        value !== null &&
        !Array.isArray(value)
    );
}

function isNonEmptyString(value: unknown): value is string {
    return typeof value === 'string' && value.length > 0;
}

function isTimestamp(value: unknown): value is number {
    return (
        typeof value === 'number' &&
        Number.isSafeInteger(value) &&
        value >= 0
    );
}

function isValidGame(value: unknown): value is ScoreGame {
    if (!isRecord(value)) return false;

    if (
        value.version !== 1 ||
        !isNonEmptyString(value.id) ||
        !isTimestamp(value.createdAt) ||
        !isTimestamp(value.updatedAt) ||
        !Array.isArray(value.players) ||
        !Array.isArray(value.events)
    ) {
        return false;
    }

    const playerIds = new Set<string>();

    for (const player of value.players) {
        if (
            !isRecord(player) ||
            !isNonEmptyString(player.id) ||
            typeof player.name !== 'string' ||
            player.name.trim().length === 0 ||
            player.name.length > 40 ||
            !isTimestamp(player.createdAt) ||
            playerIds.has(player.id)
        ) {
            return false;
        }

        playerIds.add(player.id);
    }

    for (const event of value.events) {
        if (
            !isRecord(event) ||
            !isNonEmptyString(event.id) ||
            !isNonEmptyString(event.playerId) ||
            !playerIds.has(event.playerId) ||
            !isTimestamp(event.createdAt) ||
            !Number.isSafeInteger(event.delta)
        ) {
            return false;
        }

        if (
            event.kind === 'score' &&
            event.delta !== 0
        ) {
            continue;
        }

        if (
            event.kind === 'skip' &&
            event.delta === 0
        ) {
            continue;
        }

        return false;
    }

    return true;
}

export class LocalScoreStorage implements ScoreStorage {
    async load(): Promise<ScoreGame | null> {
        try {
            const stored = localStorage.getItem(STORAGE_KEY);

            if (stored === null) {
                return null;
            }

            const parsed: unknown = JSON.parse(stored);

            if (!isValidGame(parsed)) {
                throw new Error(
                    'The saved score game has an invalid format.'
                );
            }

            return parsed;
        } catch (error) {
            if (error instanceof Error) {
                throw new Error(`Unable to load the saved game: ${error.message}`);
            }

            throw new Error('Unable to load the saved game.');
        }
    }

    async save(game: ScoreGame): Promise<void> {
        if (!isValidGame(game)) {
            throw new Error('Refusing to save an invalid score game.');
        }

        try {
            localStorage.setItem(STORAGE_KEY, JSON.stringify(game));
        } catch (error) {
            if (error instanceof Error) {
                throw new Error(`Unable to save the game: ${error.message}`);
            }

            throw new Error('Unable to save the game.');
        }
    }

    async clear(): Promise<void> {
        try {
            localStorage.removeItem(STORAGE_KEY);
        } catch (error) {
            if (error instanceof Error) {
                throw new Error(`Unable to clear the saved game: ${error.message}`);
            }

            throw new Error('Unable to clear the saved game.');
        }
    }
}
