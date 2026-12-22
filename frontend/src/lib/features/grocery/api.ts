import {
    apiGet,
    apiPost,
    apiPut,
    apiDelete,
    apiRequest
} from '../../shared/api/client';

import type {
    AddGroceryItemResponse,
    GroceryClearedResponse,
    GroceryDeletedResponse,
    GroceryItemInput,
    GroceryState,
    GroceryUpdatedResponse
} from './types';

export async function getGroceryState(): Promise<GroceryState> {
    return apiGet<GroceryState>('/api/grocery');
}

export async function addGroceryItem(
    input: GroceryItemInput
): Promise<AddGroceryItemResponse> {
    return apiPost<AddGroceryItemResponse>('/api/grocery', input);
}

export async function updateGroceryItem(
    itemId: number,
    input: GroceryItemInput
): Promise<GroceryUpdatedResponse> {
    return apiPut<GroceryUpdatedResponse>(
        `/api/grocery/${itemId}`,
        input
    );
}

export async function setGroceryItemChecked(
    itemId: number,
    checked: boolean
): Promise<GroceryUpdatedResponse> {
    return apiRequest<GroceryUpdatedResponse>(
        `/api/grocery/${itemId}/checked`,
        {
            method: 'PATCH',
            body: { checked }
        }
    );
}

export async function deleteGroceryItem(
    itemId: number
): Promise<GroceryDeletedResponse> {
    return apiDelete<GroceryDeletedResponse>(
        `/api/grocery/${itemId}`
    );
}

export async function clearPurchasedGroceryItems(): Promise<GroceryClearedResponse> {
    return apiDelete<GroceryClearedResponse>(
        '/api/grocery/purchased'
    );
}

export async function decrementGrocerySuggestion(
    name: string
): Promise<GroceryUpdatedResponse> {
    return apiPost<GroceryUpdatedResponse>(
        '/api/grocery/suggestions/decrement',
        { name }
    );
}

export async function removeGrocerySuggestion(
    name: string
): Promise<GroceryDeletedResponse> {
    return apiPost<GroceryDeletedResponse>(
        '/api/grocery/suggestions/remove',
        { name }
    );
}
