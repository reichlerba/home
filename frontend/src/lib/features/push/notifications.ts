import { updatePushTimeZone } from './api';

const APP_BASE_PATH = import.meta.env.BASE_URL.replace(/\/$/, '');

/**
 * Registers the application's service worker.
 *
 * In production, base is "/home".
 * In development, base is normally an empty string.
 */
export async function registerHomeServiceWorker(): Promise<ServiceWorkerRegistration> {
    if (!('serviceWorker' in navigator)) {
        throw new Error('This browser does not support service workers.');
    }

    return navigator.serviceWorker.register(
        `${APP_BASE_PATH}/service-worker.js`,
        {
            scope: `${APP_BASE_PATH}/`
        }
    );
}

/**
 * Returns this device's current IANA timezone.
 */
export function getDeviceTimeZone(): string {
    const timeZone = Intl.DateTimeFormat().resolvedOptions().timeZone;

    if (!timeZone) {
        throw new Error('Unable to determine this device\'s timezone.');
    }

    return timeZone;
}

/**
 * Reports the device's current timezone to the backend.
 *
 * This only updates an existing push subscription.
 */
export async function reportDeviceTimeZone(): Promise<void> {
    await updatePushTimeZone(getDeviceTimeZone());
}

/**
 * Converts a URL-safe Base64 VAPID public key into bytes for
 * PushManager.subscribe().
 */
export function decodeVapidPublicKey(value: string): Uint8Array {
    const base64 = value
        .replace(/-/g, '+')
        .replace(/_/g, '/');

    const padded = base64.padEnd(
        base64.length + ((4 - (base64.length % 4)) % 4),
        '='
    );

    const binary = atob(padded);
    const bytes = new Uint8Array(binary.length);

    for (let i = 0; i < binary.length; i += 1) {
        bytes[i] = binary.charCodeAt(i);
    }

    return bytes;
}
