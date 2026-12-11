
<script lang="ts">
    import { enrollDevice } from '../api/devices';
    import { saveDeviceToken } from '../api/device-token';

    let enrollmentSecret = $state('');
    let deviceName = $state('');
    let enrolling = $state(false);
    let error = $state('');
    let success = $state('');

    async function handleSubmit(event: SubmitEvent): Promise<void> {
        event.preventDefault();

        enrolling = true;
        error = '';
        success = '';

        try {
            if (!enrollmentSecret.trim() || !deviceName.trim()) {
                throw new Error('Enter both the enrollment secret and device name.');
            }

            const result = await enrollDevice(
                enrollmentSecret.trim(),
                deviceName.trim()
            );

            // Save this device's authentication token in localStorage.
            saveDeviceToken(result.token);

            enrollmentSecret = '';

            success = `Enrolled as "${result.device_name}" (device ID ${result.device_id}).`;
        } catch (e) {
            error = e instanceof Error
                ? e.message
                : 'Unable to enroll this device.';
        } finally {
            enrolling = false;
        }
    }
</script>

<section class="panel">
    <h2>Enroll this device</h2>

    <p>
        Each phone or browser must be enrolled separately to access shared data.
    </p>

    <form onsubmit={handleSubmit}>
        <label>
            Device name
            <input
                type="text"
                bind:value={deviceName}
                placeholder="e.g. iPhone"
                maxlength="80"
                required
            />
        </label>

        <label>
            Enrollment secret
            <input
                type="password"
                bind:value={enrollmentSecret}
                autocomplete="off"
                required
            />
        </label>

        <button type="submit" disabled={enrolling}>
            {enrolling ? 'Enrolling…' : 'Enroll device'}
        </button>
    </form>

    {#if success}
        <p role="status" class="success">{success}</p>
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

    label {
        display: grid;
        gap: 0.4rem;
        margin: 0.9rem 0;
        font-weight: 600;
    }

    input {
        width: 100%;
        min-height: 2.7rem;
        padding: 0.5rem;
        border: 1px solid #bbb;
        border-radius: 0.5rem;
        font: inherit;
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

    .success {
        color: #176b38;
    }

    .error {
        color: #a32020;
    }
</style>
