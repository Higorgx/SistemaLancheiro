import { useState, useSyncExternalStore } from 'react';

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

/** Verdadeiro depois que a conexão mudou uma vez: a mudança ganha um único pulso de cor. */
export function useMudouDeConexao(online: boolean): boolean {
    const [ultima, setUltima] = useState(online);
    const [mudou, setMudou] = useState(false);
    if (ultima !== online) {
        setUltima(online);
        setMudou(true);
    }
    return mudou;
}
