<script lang="ts">
    import { onMount } from 'svelte';

    import BackendHealth from '#lib/shared/components/BackendHealth.svelte';
    import NavigationIsland from '#lib/shared/navigation/NavigationIsland.svelte';

    import {
        registerHomeServiceWorker,
        reportDeviceTimeZone
    } from '../lib/features/push/notifications';

    let { children } = $props();

    onMount(() => {
        let disposed = false;

        async function synchronizeDevice(): Promise<void> {
            try {
                await registerHomeServiceWorker();

                if (disposed) {
                    return;
                }

                // A missing device token or disabled push subscription is
                // not fatal. The user can still use the rest of the app.
                await reportDeviceTimeZone();
            } catch {
                // Push setup is optional. Do not prevent the app from loading.
            }
        }

        const handleVisibilityChange = (): void => {
            if (document.visibilityState === 'visible') {
                void synchronizeDevice();
            }
        };

        const handleFocus = (): void => {
            void synchronizeDevice();
        };

        void synchronizeDevice();

        document.addEventListener(
            'visibilitychange',
            handleVisibilityChange
        );

        window.addEventListener('focus', handleFocus);

        return () => {
            disposed = true;

            document.removeEventListener(
                'visibilitychange',
                handleVisibilityChange
            );

            window.removeEventListener('focus', handleFocus);
        };
    });
</script>

<div class="app-shell">
    <BackendHealth />

    <main>
        {@render children()}
    </main>

    <NavigationIsland />
</div>

<style>
    .app-shell {
        min-height: 100svh;
    }

    main {
        padding: 1rem 1rem 7rem;
    }
</style>
