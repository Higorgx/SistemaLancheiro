import { useEffect } from 'react';

import { useOnline } from '@/conexao';

/**
 * Faixa amarela fina no pé da tela enquanto o aparelho está sem internet. A classe no `html` sobe o
 * rodapé fixo do PDV acima dela (`--barra-sem-internet`).
 */
export function BarraSemInternet() {
    const online = useOnline();
    useEffect(() => {
        document.documentElement.classList.toggle('sem-internet', !online);
    }, [online]);
    if (online) return null;
    return (
        <>
            <div aria-hidden className="h-(--barra-sem-internet)" />
            <p
                role="status"
                className="fixed inset-x-0 bottom-0 z-40 flex h-(--barra-sem-internet) items-start justify-center truncate bg-mostarda px-4 pt-1 pb-[env(safe-area-inset-bottom)] text-center text-apoio font-semibold text-sobre-mostarda"
            >
                Sem internet. As vendas sobem quando a conexão voltar.
            </p>
        </>
    );
}
