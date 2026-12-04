import { apiGet } from './client';

export interface HealthResponse {
    status: string;
}

export async function getHealth(): Promise<HealthResponse> {
    return apiGet<HealthResponse>('/api/health'); // From client.ts
}