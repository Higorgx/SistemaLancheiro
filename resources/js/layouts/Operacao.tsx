import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AvisoAtualizacao from '@/components/AvisoAtualizacao';
import { PularParaConteudo } from '@/components/ui';
import { useOnline } from '@/conexao';
import { useEnvioDaFila, usePendentes } from '@/fila';

function vendasASincronizar(quantidade: number) {
    return quantidade === 1 ? '1 venda a sincronizar' : `${quantidade} vendas a sincronizar`;
}

/** O trilho (docs/design.md, 5.2): loja e caixa, conexão, vendas a sincronizar, operador. Sempre nesta ordem. */
export function Trilho({ pendentes }: { pendentes: number }) {
    const { auth } = usePage().props;
    const online = useOnline();

    const loja = auth.loja ? [auth.loja.nome, auth.caixa].filter(Boolean).join(', ') : 'Nenhuma loja escolhida';

    return (
        <header
            aria-label="Trilho"
            className="sticky top-0 z-10 flex flex-wrap items-stretch bg-chapa text-corpo text-papel"
        >
            <p className="min-w-0 px-4 py-3 font-bold break-words">{loja}</p>
            <p
                data-conexao={online ? 'online' : 'offline'}
                className={`border-l border-chapa-suave px-4 py-3 font-semibold ${online ? '' : 'bg-ketchup'}`}
            >
                {online ? 'Online' : 'Sem internet'}
            </p>
            <p
                data-pendentes={pendentes}
                className={`numeros border-l border-chapa-suave px-4 py-3 font-semibold ${pendentes > 0 ? 'bg-mostarda text-chapa' : ''}`}
            >
                {vendasASincronizar(pendentes)}
            </p>
            <p className="ml-auto border-l border-chapa-suave px-4 py-3">
                Operador: {auth.usuario?.nome ?? 'ninguém conectado'}
            </p>
        </header>
    );
}

export default function Operacao({ children }: { children: ReactNode }) {
    const pendentes = usePendentes();
    useEnvioDaFila(usePage().props.auth.loja?.id);

    return (
        <div className="flex min-h-dvh flex-col">
            <PularParaConteudo />
            <Trilho pendentes={pendentes} />
            <AvisoAtualizacao />
            <main id="conteudo" className="flex flex-1 flex-col">
                {children}
            </main>
        </div>
    );
}
