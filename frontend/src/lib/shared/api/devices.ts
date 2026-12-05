import { apiGet, apiPost } from './client';

export interface EnrollmentResponse {
    device_id: number;
    device_name: string;
    token: string;
}

export interface DeviceRecord {
    device_id: number;
    device_name: string;
    created_at: string;
    last_used_at: string | null;
    revoked_at: string | null;
}

export interface DeviceListResponse {
    devices: DeviceRecord[];
}

export interface RevokeDeviceResponse {
    revoked: boolean;
    device_id: number;
}

/**
 * Enrolls this browser/device using the enrollment secret.
 *
 * The returned plaintext token must be saved locally.
 */
export async function enrollDevice(
    enrollmentSecret: string,
    deviceName: string
): Promise<EnrollmentResponse> {
    return apiPost<EnrollmentResponse>(
        '/api/devices/enroll',
        {
            enrollment_secret: enrollmentSecret,
            device_name: deviceName
        },
        {
            authenticated: false
        }
    );
}

/**
 * Retrieves the registered devices.
 */
export async function getDevices(): Promise<DeviceListResponse> {
    return apiGet<DeviceListResponse>('/api/devices');
}

/**
 * Revokes an enrolled device.
 */
export async function revokeDevice(
    deviceId: number
): Promise<RevokeDeviceResponse> {
    return apiPost<RevokeDeviceResponse>(
        '/api/devices/revoke',
        {
            device_id: deviceId
        }
    );
}
