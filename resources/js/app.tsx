import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { avisar } from '@/components/retorno';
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
    // Aviso rápido do servidor (inertia::flash("aviso", ...)), uma vez por visita.
    router.on('flash', (evento) => {
        const aviso = evento.detail.flash.aviso;
        if (typeof aviso === 'string') avisar(aviso);
    });
    iniciarPwa();
    iniciarTempoReal();
}
