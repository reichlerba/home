// Centralized HTTP communication
// API base URL configuration
// Authentication headers
// Common request handling
// Error handling

const API_BASE_URL = (
    import.meta.env.VITE_API_BASE_URL ?? ''
).replace(/\/+$/, '');

export class ApiError extends Error {
    constructor(
        message: string,
        public readonly status: number,
        public readonly responseBody: unknown
    ) {
        super(message);
        this.name = 'ApiError';
    }
}

/**
 * Sends a GET request to the backend API and parses its JSON response.
 *
 * Use paths beginning with /api, e.g. /api/health.
 */
export async function apiGet<T>(path: string): Promise<T> {
    if (!path.startsWith('/')) {
        throw new Error(`API path must begin with '/': ${path}`);
    }

    const response = await fetch(`${API_BASE_URL}${path}`, {
        method: 'GET',
        headers: {
            Accept: 'application/json'
        }
    });

    const contentType = response.headers.get('content-type') ?? '';
    let body: unknown = null;

    if (contentType.includes('application/json')) {
        body = await response.json();
    } else {
        body = await response.text();
    }

    if (!response.ok) {
        let message = `API request failed (${response.status})`;

        if (
            typeof body === 'object' &&
            body !== null &&
            'message' in body &&
            typeof body.message === 'string'
        ) {
            message = body.message;
        }

        throw new ApiError(message, response.status, body);
    }

    return body as T;
}