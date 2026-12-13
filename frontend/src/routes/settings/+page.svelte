<script lang="ts">
    import DeviceEnrollment from '#lib/shared/components/DeviceEnrollment.svelte';
    import PushNotifications from '#lib/features/push/PushNotifications.svelte';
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

    <PushNotifications />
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
