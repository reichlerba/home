// Common API error representation
// Consistent handling of unsuccessful responses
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
