import {
    apiDelete,
    apiGet,
    apiPost,
    apiPut,
    apiRequest
} from '../../shared/api/client';

import type {
    PublicVapidKeyResponse,
    PushSubscribeResponse,
    PushTimeZoneResponse,
    PushUnsubscribeResponse
} from './types';

/**
 * Gets the public VAPID key.
 *
 * This endpoint is intentionally unauthenticated because the public key
 * is not a secret.
 */
export async function getPublicVapidKey(): Promise<string> {
    const result = await apiRequest<PublicVapidKeyResponse>(
        '/api/push/public-key',
        {
            authenticated: false
        }
    );

    return result.public_key;
}

/**
 * Saves or replaces this device's browser subscription.
 */
export async function savePushSubscription(
    subscription: PushSubscriptionJSON,
    timeZone: string
): Promise<void> {
    await apiPost<PushSubscribeResponse>(
        '/api/push/subscribe',
        {
            subscription,
            time_zone: timeZone
        }
    );
}

/**
 * Reports the latest timezone observed by this device.
 */
export async function updatePushTimeZone(
    timeZone: string
): Promise<void> {
    await apiPut<PushTimeZoneResponse>(
        '/api/push/timezone',
        {
            time_zone: timeZone
        }
    );
}

/**
 * Removes this device's server-side subscription.
 */
export async function deletePushSubscription(): Promise<void> {
    await apiDelete<PushUnsubscribeResponse>(
        '/api/push/subscribe'
    );
}
