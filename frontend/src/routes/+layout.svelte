<script lang="ts">
    import BackendHealth from '#lib/shared/components/BackendHealth.svelte';
    import NavigationIsland from '#lib/shared/navigation/NavigationIsland.svelte';

    let { children } = $props();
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
