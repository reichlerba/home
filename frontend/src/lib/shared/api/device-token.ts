const DEVICE_TOKEN_STORAGE_KEY = 'home.deviceToken.v1';

/**
 * Retrieves the current device's authentication token.
 *
 * Returns null during server-side rendering or when no token exists.
 */
export function getDeviceToken(): string | null {
    if (typeof localStorage === 'undefined') {
        return null;
    }

    try {
        return localStorage.getItem(DEVICE_TOKEN_STORAGE_KEY);
    } catch {
        return null;
    }
}

/**
 * Saves the device authentication token in this browser.
 */
export function saveDeviceToken(token: string): void {
    if (typeof localStorage === 'undefined') {
        throw new Error('Device token storage is unavailable');
    }

    if (token.length !== 64) {
        throw new Error('Invalid device token format');
    }

    localStorage.setItem(DEVICE_TOKEN_STORAGE_KEY, token);
}

/**
 * Removes this browser's device authentication token.
 */
export function clearDeviceToken(): void {
    if (typeof localStorage === 'undefined') {
        return;
    }

    localStorage.removeItem(DEVICE_TOKEN_STORAGE_KEY);
}
