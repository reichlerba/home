export interface ScorePlayer {
    id: string;
    name: string;
    createdAt: number;
}

export type ScoreEventKind = 'score' | 'skip';

export interface ScoreEvent {
    id: string;
    playerId: string;
    kind: ScoreEventKind;

    // Positive for points added, negative for points subtracted.
    // Skip events always have a delta of zero.
    delta: number;

    createdAt: number;
}

export interface ScoreGame {
    version: 1;
    id: string;
    createdAt: number;
    updatedAt: number;

    // This array is always in turn order. Never sort it for ranking.
    players: ScorePlayer[];

    // Events are stored in chronological order.
    events: ScoreEvent[];
}

export type ScoreDirection = 1 | -1;
