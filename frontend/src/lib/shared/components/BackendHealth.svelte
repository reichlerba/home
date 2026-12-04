<script lang="ts">
    import { onMount } from 'svelte';
    import { getHealth } from '#lib/shared/api/health.ts';

    let status = $state('Checking...');
    let error = $state('');

    onMount(async () => {
        try {
            const result = await getHealth();
            status = result.status;
        } catch (e) {
            status = 'Unavailable';
            error = e instanceof Error ? e.message : 'Unknown error';
        }
    });
</script>

<p>Backend status: {status}</p>

{#if error}
    <p>{error}</p>
{/if}