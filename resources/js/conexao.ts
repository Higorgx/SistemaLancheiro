import { useSyncExternalStore } from 'react';

function assinar(avisar: () => void) {
    window.addEventListener('online', avisar);
    window.addEventListener('offline', avisar);
    return () => {
        window.removeEventListener('online', avisar);
        window.removeEventListener('offline', avisar);
    };
}

/** Conexão do aparelho com a internet, para o trilho e para desativar o que depende de rede. */
export function useOnline(): boolean {
    return useSyncExternalStore(
        assinar,
        () => navigator.onLine,
        () => true,
    );
}
