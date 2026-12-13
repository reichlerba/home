
<script lang="ts">
    import { onMount } from 'svelte';

    import {
        deletePushSubscription,
        getPublicVapidKey,
        savePushSubscription
    } from './api';

    import {
        decodeVapidPublicKey,
        getDeviceTimeZone,
        registerHomeServiceWorker
    } from './notifications';

    let supported = $state(true);
    let installed = $state(false);
    let enabled = $state(false);
    let busy = $state(false);
    let error = $state('');
    let message = $state('');

    function isInstalledPwa(): boolean {
        const displayMode = window.matchMedia(
            '(display-mode: standalone)'
        ).matches;

        const iosStandalone = (
            navigator as Navigator & {
                standalone?: boolean;
            }
        ).standalone === true;

        return displayMode || iosStandalone;
    }

    async function refreshStatus(): Promise<void> {
        error = '';
        message = '';

        if (
            !('serviceWorker' in navigator)
            || typeof PushManager === 'undefined'
            || typeof Notification === 'undefined'
        ) {
            supported = false;
            return;
        }

        supported = true;
        installed = isInstalledPwa();

        try {
            const registration = await registerHomeServiceWorker();
            const subscription = await registration.pushManager.getSubscription();

            enabled = (
                subscription !== null
                && Notification.permission === 'granted'
            );
        } catch {
            enabled = false;
        }
    }

    async function enableNotifications(): Promise<void> {
        busy = true;
        error = '';
        message = '';

        try {
            if (!supported) {
                throw new Error(
                    'This browser does not support push notifications.'
                );
            }

            if (Notification.permission === 'denied') {
                throw new Error(
                    'Notifications are blocked in browser settings. Enable them in your device settings first.'
                );
            }

            // This permission request is intentionally initiated by the
            // user's button click.
            const permission = await Notification.requestPermission();

            if (permission !== 'granted') {
                throw new Error(
                    'Notification permission was not granted.'
                );
            }

            const registration = await registerHomeServiceWorker();

            const publicKey = await getPublicVapidKey();

            const existingSubscription =
                await registration.pushManager.getSubscription();

            const subscription =
                existingSubscription
                ?? await registration.pushManager.subscribe({
                    userVisibleOnly: true,
                    applicationServerKey: (() => {
                        const decoded = decodeVapidPublicKey(publicKey);
                        const buffer = new ArrayBuffer(decoded.byteLength);
                        new Uint8Array(buffer).set(decoded);
                        return buffer;
                    })()
                });

            await savePushSubscription(
                subscription.toJSON(),
                getDeviceTimeZone()
            );

            enabled = true;
            message = 'Notifications are enabled on this device.';
        } catch (e) {
            error = e instanceof Error
                ? e.message
                : 'Unable to enable notifications.';
        } finally {
            busy = false;
        }
    }

    async function disableNotifications(): Promise<void> {
        busy = true;
        error = '';
        message = '';

        try {
            const registration = await registerHomeServiceWorker();

            const subscription =
                await registration.pushManager.getSubscription();

            // Remove the server-side subscription first. If that request
            // fails, retain the browser subscription so the user can retry.
            await deletePushSubscription();

            if (subscription) {
                await subscription.unsubscribe();
            }

            enabled = false;
            message = 'Notifications have been disabled on this device.';
        } catch (e) {
            error = e instanceof Error
                ? e.message
                : 'Unable to disable notifications.';
        } finally {
            busy = false;
        }
    }

    onMount(() => {
        void refreshStatus();
    });
</script>

<section class="panel">
    <h2>Push notifications</h2>

    <p>
        Receive your injection reminder even when Home is closed.
        Notifications are configured separately for each device.
    </p>

    {#if !supported}
        <p role="status">
            This browser does not support the required push notification APIs.
        </p>
    {:else if enabled}
        <p class="status">
            Notifications are enabled on this device.
        </p>

        <button
            type="button"
            onclick={disableNotifications}
            disabled={busy}
        >
            {busy ? 'Please wait…' : 'Disable notifications'}
        </button>
    {:else}
        {#if !installed}
            <p class="hint">
                On iPhone, first install Home using Safari's
                Share → Add to Home Screen option. Then open the
                installed Home app and enable notifications here.
            </p>
        {/if}

        <button
            type="button"
            onclick={enableNotifications}
            disabled={busy}
        >
            {busy ? 'Please wait…' : 'Enable notifications'}
        </button>
    {/if}

    {#if message}
        <p role="status" class="status">{message}</p>
    {/if}

    {#if error}
        <p role="alert" class="error">{error}</p>
    {/if}
</section>

<style>
    .panel {
        margin: 1rem 0;
        padding: 1rem;
        border: 1px solid #dedede;
        border-radius: 1rem;
        background: white;
    }

    h2 {
        margin-top: 0;
        font-size: 1.1rem;
    }

    p {
        line-height: 1.5;
    }

    .hint {
        color: #555;
    }

    .status {
        color: #176b38;
    }

    .error {
        color: #a32020;
    }

    button {
        min-height: 2.7rem;
        padding: 0.6rem 1rem;
        border: 0;
        border-radius: 0.6rem;
        background: #244c83;
        color: white;
        font: inherit;
        font-weight: 600;
    }

    button:disabled {
        opacity: 0.55;
    }
</style>

