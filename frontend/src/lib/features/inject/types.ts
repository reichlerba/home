export type InjectionSide = 'left' | 'right';

export interface InjectionRecord {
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

export interface ScheduledReminder extends InjectionRecommendation {
    source: 'recommended' | 'manual';
}

export interface InjectionState {
    injections: InjectionRecord[];
    settings: InjectionSettings;
    inventory: InjectionInventory;
    last_injection: InjectionRecord | null;
    recommended_next: InjectionRecommendation;
    scheduled_reminder: ScheduledReminder;
    inventory_warning?: boolean;
}

export interface RecordInjectionRequest {
    request_id: string;
    occurred_at_utc_ms: number;
    local_date: string;
    local_time: string;
    time_zone: string;
    side: InjectionSide;
}

export interface UpdateInjectionSettingsRequest {
    interval_days: number;
    reminder_time: string;
}
