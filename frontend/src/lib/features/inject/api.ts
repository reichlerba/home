
import {
    apiGet,
    apiPost,
    apiPut,
    apiDelete
} from '../../shared/api/client';

export type InjectionSide = 'left' | 'right';

export interface InjectionHistoryItem {
    injection_id: number;
    occurred_at_utc_ms: number;
    local_date: string;
    local_time: string;
    time_zone: string;
    side: InjectionSide;
    created_by_device_id: number;
}

export interface InjectionSettings {
    interval_days: number;
    reminder_time: string;
}

export interface InjectionInventory {
    pens_remaining: number;
}

export interface InjectionRecommendation {
    date: string;
    time: string;
    side: InjectionSide;
}

export interface ScheduledReminder {
    date: string;
    time: string;
    side: InjectionSide;
    source: 'recommended' | 'manual';
}

export interface InjectionState {
    injections: InjectionHistoryItem[];
    settings: InjectionSettings;
    inventory: InjectionInventory;
    last_injection: InjectionHistoryItem | null;
    recommended_next: InjectionRecommendation;
    scheduled_reminder: ScheduledReminder;
    inventory_warning: boolean;
}

export interface RecordInjectionInput {
    request_id: string;
    occurred_at_utc_ms: number;
    local_date: string;
    local_time: string;
    time_zone: string;
    side: InjectionSide;
}

export interface UpdateInjectionSettingsInput {
    interval_days: number;
    reminder_time: string;
}

export interface SetReminderInput {
    date: string;
    time: string;
}

export interface AdjustInventoryInput {
    delta: number;
}

export interface UpdatedResponse {
    updated: boolean;
}

export interface AdjustInventoryResponse {
    pens_remaining: number;
}

/**
 * Retrieves shared injection state.
 *
 * `today` is the requesting device's local calendar date.
 */
export async function getInjectionState(
    today: string
): Promise<InjectionState> {
    return apiGet<InjectionState>(
        `/api/injections?today=${encodeURIComponent(today)}`
    );
}

/**
 * Records an actual injection.
 */
export async function recordInjection(
    input: RecordInjectionInput
): Promise<InjectionState> {
    return apiPost<InjectionState>(
        '/api/injections',
        input
    );
}

export interface DeleteInjectionResponse {
    deleted: boolean;
    injection_id: number;
}

export async function deleteInjection(
    injectionId: number
): Promise<DeleteInjectionResponse> {
    if (!Number.isSafeInteger(injectionId) || injectionId <= 0) {
        throw new Error('Invalid injection ID.');
    }

    return apiDelete<DeleteInjectionResponse>(
        `/api/injections/${injectionId}`
    );
}

/**
 * Updates the shared injection interval and reminder time.
 */
export async function updateInjectionSettings(
    input: UpdateInjectionSettingsInput
): Promise<UpdatedResponse> {
    return apiPut<UpdatedResponse>(
        '/api/injections/settings',
        input
    );
}

/**
 * Sets the shared manual reminder override.
 */
export async function setInjectionReminder(
    input: SetReminderInput
): Promise<UpdatedResponse> {
    return apiPut<UpdatedResponse>(
        '/api/injections/reminder',
        input
    );
}

/**
 * Clears the shared manual reminder override.
 */
export async function clearInjectionReminder(): Promise<UpdatedResponse> {
    return apiDelete<UpdatedResponse>(
        '/api/injections/reminder'
    );
}

/**
 * Adds or removes pens from shared inventory.
 */
export async function adjustInjectionInventory(
    input: AdjustInventoryInput
): Promise<AdjustInventoryResponse> {
    return apiPost<AdjustInventoryResponse>(
        '/api/injections/inventory/adjust',
        input
    );
}
