<script lang="ts">
    import { page } from '$app/state';
    import { resolve } from '$app/paths';

    const injectionHref = resolve('/inject');
    const groceryHref = resolve('/grocery');
    const settingsHref = resolve('/settings');

    let injectionActive = $derived(
        page.url.pathname === injectionHref ||
        page.url.pathname.startsWith(`${injectionHref}/`)
    );

    let groceryActive = $derived(
        page.url.pathname === groceryHref ||
        page.url.pathname.startsWith(`${groceryHref}/`)
    );

    let settingsActive = $derived(
        page.url.pathname === settingsHref ||
        page.url.pathname.startsWith(`${settingsHref}/`)
    );
</script>

<nav class="navigation-island" aria-label="Main navigation">
    <a
        class:active={injectionActive}
        href={injectionHref}
        aria-current={injectionActive ? 'page' : undefined}
    >
        <span class="nav-icon" aria-hidden="true">💉</span>
        <span>Injection</span>
    </a>

    <a
        class:active={groceryActive}
        href={groceryHref}
        aria-current={groceryActive ? 'page' : undefined}
    >
        <span class="nav-icon" aria-hidden="true">🛒</span>
        <span>Groceries</span>
    </a>

    <a
        class:active={settingsActive}
        href={settingsHref}
        aria-current={settingsActive ? 'page' : undefined}
    >
        <span class="nav-icon" aria-hidden="true">⚙️</span>
        <span>Settings</span>
    </a>
</nav>

<style>
    .navigation-island {
        position: fixed;
        z-index: 20;
        left: 50%;
        bottom: max(1rem, env(safe-area-inset-bottom));
        transform: translateX(-50%);

        display: flex;
        align-items: center;
        justify-content: center;

        padding: 0.4rem;
        border: 1px solid #d8d8d8;
        border-radius: 999px;
        background: rgba(255, 255, 255, 0.94);
        box-shadow: 0 4px 18px rgba(0, 0, 0, 0.14);
        backdrop-filter: blur(12px);
    }

    a {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        padding: 0.65rem 1rem;
        border-radius: 999px;
        color: #333;
        text-decoration: none;
        font-size: 0.9rem;
        font-weight: 600;
    }

    a.active {
        background: #e8edf8;
        color: #183b72;
    }

    .nav-icon {
        font-size: 1rem;
    }

    @media (max-width: 390px) {
        a {
            gap: 0.3rem;
            padding: 0.6rem 0.65rem;
            font-size: 0.8rem;
        }
    }
</style>
