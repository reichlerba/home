<svelte:options runes={true} />

<script lang="ts">
    import type { ScorePlayer } from '../model/types';

    let {
        player,
        disabled,
        onSave,
        onCancel
    }: {
        player: ScorePlayer;
        disabled: boolean;
        onSave: (name: string) => void;
        onCancel: () => void;
    } = $props();

    let name = $state('');

    $effect(() => {
        name = player.name;
    });

    function submit(event: SubmitEvent): void {
        event.preventDefault();
        onSave(name);
    }
</script>

<form class="editor" onsubmit={submit}>
    <label>
        Player name
        <input
            bind:value={name}
            maxlength="40"
            autocomplete="off"
            required
            disabled={disabled}
        />
    </label>

    <div class="actions">
        <button type="submit" disabled={disabled || !name.trim()}>
            Save name
        </button>

        <button
            type="button"
            class="secondary-button"
            onclick={onCancel}
            disabled={disabled}
        >
            Cancel
        </button>
    </div>
</form>

<style>
    .editor {
        display: grid;
        gap: 0.5rem;
        padding: 0.75rem;
        border-radius: 0.75rem;
        background: #f4f6f9;
    }

    label {
        display: grid;
        gap: 0.4rem;
        font-weight: 600;
    }

    input {
        box-sizing: border-box;
        width: 100%;
        min-height: 2.7rem;
        padding: 0.5rem;
        border: 1px solid #bbb;
        border-radius: 0.5rem;
        background: white;
        font: inherit;
    }

    .actions {
        display: flex;
        flex-wrap: wrap;
        gap: 0.5rem;
    }

    button {
        min-height: 2.5rem;
        padding: 0.5rem 0.8rem;
        border: 0;
        border-radius: 0.6rem;
        background: #244c83;
        color: white;
        font: inherit;
        font-weight: 600;
        cursor: pointer;
    }

    button:disabled {
        opacity: 0.55;
        cursor: default;
    }

    .secondary-button {
        background: #e8edf4;
        color: #26364b;
    }
</style>
