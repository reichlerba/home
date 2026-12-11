// Centralized HTTP communication
// API base URL configuration
// Authentication headers
// Common request handling
// Error handling

import { getDeviceToken } from './device-token';
import { ApiError } from './errors';

const API_BASE_URL = (
    import.meta.env.VITE_API_BASE_URL ?? ''
).replace(/\/+$/, '');

export interface ApiRequestOptions {
    method?: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';
    body?: unknown;

    /**
     * Whether to attach the stored device token.
     *
     * Defaults to true.
     */
    authenticated?: boolean;
}

/**
 * Performs a request to the backend API.
 *
 * All frontend HTTP communication should go through this function
 * or one of its convenience wrappers.
 */
export async function apiRequest<T>(
    path: string,
    options: ApiRequestOptions = {}
): Promise<T> {
    if (!path.startsWith('/')) {
        throw new Error(`API path must begin with '/': ${path}`);
    }

    const method = options.method ?? 'GET';
    const headers = new Headers({
        Accept: 'application/json'
    });

    if (options.body !== undefined) {
        headers.set('Content-Type', 'application/json');
    }

    if (options.authenticated !== false) {
        const token = getDeviceToken();

        if (token !== null) {
            headers.set('Authorization', `Bearer ${token}`);
        }
    }

    const response = await fetch(`${API_BASE_URL}${path}`, {
        method,
        headers,
        body:
            options.body === undefined
                ? undefined
                : JSON.stringify(options.body)
    });

    const contentType = response.headers.get('content-type') ?? '';
    const responseText = await response.text();

    let body: unknown = null;

    if (responseText.length > 0) {
        if (contentType.includes('application/json')) {
            try {
                body = JSON.parse(responseText);
            } catch {
                body = responseText;
            }
        } else {
            body = responseText;
        }
    }

    if (!response.ok) {
        let message = `API request failed (${response.status})`;

        if (typeof body === 'object' && body !== null) {
            if (
                'error' in body &&
                typeof body.error === 'string'
            ) {
                message = body.error;
            } else if (
                'message' in body &&
                typeof body.message === 'string'
            ) {
                message = body.message;
            }
        }

        throw new ApiError(message, response.status, body);
    }

    return body as T;
}

/**
 * Sends an authenticated GET request.
 */
export async function apiGet<T>(
    path: string
): Promise<T> {
    return apiRequest<T>(path, {
        method: 'GET'
    });
}

/**
 * Sends a POST request.
 *
 * Requests are authenticated by default. Set authenticated: false
 * for endpoints such as initial device enrollment.
 */
export async function apiPost<T>(
    path: string,
    body: unknown,
    options: Pick<ApiRequestOptions, 'authenticated'> = {}
): Promise<T> {
    return apiRequest<T>(path, {
        method: 'POST',
        body,
        ...options
    });
}

/**
 * Sends an authenticated PUT request.
 */
export async function apiPut<T>(
    path: string,
    body: unknown
): Promise<T> {
    return apiRequest<T>(path, {
        method: 'PUT',
        body
    });
}

/**
 * Sends an authenticated DELETE request.
 */
export async function apiDelete<T>(
    path: string
): Promise<T> {
    return apiRequest<T>(path, {
        method: 'DELETE'
    });
}
