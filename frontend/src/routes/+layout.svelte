<!-- Persistent app shell and navigation, including persistent navigation bar -->
<script lang="ts">
    import BackendHealth from '#lib/shared/components/BackendHealth.svelte';

    let { children } = $props();
</script>

<BackendHealth />

{@render children()}