import { Head, router, usePage, usePoll } from '@inertiajs/react';

import { naOperacao } from '@/layouts/Operacao';
import { tempoRealLigado, useCozinha } from '@/tempo-real';

interface Senha {
    numero: string;
    nome: string | null;
}

const SO_AS_SENHAS = { only: ['preparando', 'prontos'] };
const recarregar = () => router.reload(SO_AS_SENHAS);

function OuvirCozinha({ loja }: { loja: number }) {
    useCozinha(loja, recarregar);
    return null;
}

function Coluna({ titulo, senhas, destaque }: { titulo: string; senhas: Senha[]; destaque?: boolean }) {
    return (
        <section aria-label={titulo} className="flex flex-col gap-4">
            <h2 className={`placa text-placa ${destaque ? 'text-mostarda' : ''}`}>{titulo}</h2>
            <ul className="flex flex-col gap-3">
                {senhas.map((senha) => (
                    <li
                        key={senha.numero}
                        className={`flex flex-wrap items-baseline gap-x-4 rounded-ui px-4 py-3 ${
                            destaque ? 'bg-mostarda text-sobre-mostarda' : 'bg-papel'
                        }`}
                    >
                        <span className="numeros text-[clamp(2rem,6vw,5rem)] leading-none font-bold">
                            {senha.numero}
                        </span>
                        {senha.nome && <span className="text-[clamp(1.25rem,3vw,2.5rem)]">{senha.nome}</span>}
                    </li>
                ))}
            </ul>
        </section>
    );
}

/** Painel de senha para a TV do balcão (H141). Relê sozinho; com tempo real, também a cada pedido. */
export default function Senhas({ preparando, prontos }: { preparando: Senha[]; prontos: Senha[] }) {
    const { props } = usePage();
    usePoll(10_000, SO_AS_SENHAS);
    return (
        <>
            <Head title="Senhas" />
            {tempoRealLigado() && props.auth.loja && <OuvirCozinha loja={props.auth.loja.id} />}
            <div data-tema="escuro" className="grid flex-1 gap-8 bg-balcao p-6 text-chapa md:grid-cols-2 md:p-10">
                <Coluna titulo="Preparando" senhas={preparando} />
                <Coluna titulo="Pronto, pode retirar" senhas={prontos} destaque />
            </div>
        </>
    );
}

Senhas.layout = naOperacao;
