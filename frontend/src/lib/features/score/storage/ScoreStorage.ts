import type { ScoreGame } from '../model/types';

export interface ScoreStorage {
    load(): Promise<ScoreGame | null>;
    save(game: ScoreGame): Promise<void>;
    clear(): Promise<void>;
}
