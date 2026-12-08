import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { iniciarPwa } from '@/pwa';
import { iniciarTempoReal } from '@/tempo-real';

void createInertiaApp({
    serverHead: true,
    title: (titulo) => (titulo ? `${titulo} - Lancheiro` : 'Lancheiro'),
    progress: {
        color: 'var(--color-mostarda)',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}

if (typeof window !== 'undefined') {
    iniciarPwa();
    iniciarTempoReal();
}
