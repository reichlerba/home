<script lang="ts">
    import DeviceEnrollment from '#lib/shared/components/DeviceEnrollment.svelte';
</script>

<svelte:head>
    <title>Settings | Home</title>
    <meta
        name="description"
        content="Manage devices and application settings."
    />
</svelte:head>

<section class="settings">
    <h1>Settings</h1>

    <DeviceEnrollment />
</section>

<style>
    .settings {
        width: 100%;
        max-width: 42rem;
        margin: 0 auto;
    }

    h1 {
        margin-bottom: 1.25rem;
    }
</style>
