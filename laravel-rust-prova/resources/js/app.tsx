import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { applyUpdate, isUpdateAvailable, setPendingSalesCheck, setupPwa } from './pwa';

const reloadDelayMs = Number(import.meta.env.VITE_INERTIA_RELOAD_DELAY_MS ?? '0');

function scheduleInertiaReload() {
    const delay = Number.isFinite(reloadDelayMs) ? Math.max(reloadDelayMs, 0) : 0;
    window.setTimeout(() => {
        router.reload();
    }, delay);
}

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
});

if (typeof window !== 'undefined') {
    setupPwa();
    // Prova only: lets the browser test simulate pending sales and apply the update.
    Object.assign(window, { lancheiroPwa: { setPendingSalesCheck, applyUpdate, isUpdateAvailable, router } });
}

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        scheduleInertiaReload();
    });
}
