import { Head, router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { Botao, Comanda, Vazio } from '@/components/ui';
import { naOperacao } from '@/layouts/Operacao';
import { tempoRealLigado, useCozinha } from '@/tempo-real';

interface ItemNaCozinha {
    nome: string;
    quantidade: number;
    observacao: string | null;
    opcoes: { nome: string; preco_centavos: number }[];
    inclui: string[];
    /** Ingredientes atuais do produto, para conferir a montagem. */
    ingredientes: string | null;
}

interface PedidoNaCozinha {
    id: number;
    numero: string;
    situacao: string;
    criada_no_aparelho_em: string;
    itens: ItemNaCozinha[];
}

const recarregar = () => router.reload({ only: ['pedidos'] });

/** Pedido confirmado no canal da loja: a lista vem de novo do servidor, nunca do canal. */
function OuvirCozinha({ loja }: { loja: number }) {
    useCozinha(loja, recarregar);
    return null;
}

function espera(desde: string, agora: number): string {
    const minutos = Math.max(0, Math.floor((agora - new Date(desde).getTime()) / 60_000));
    return minutos === 0 ? 'agora' : `há ${minutos} min`;
}

export default function Cozinha({ pedidos }: { pedidos: PedidoNaCozinha[] }) {
    const { props } = usePage();
    const [agora, setAgora] = useState(() => Date.now());

    useEffect(() => {
        // ponytail: sem tempo real ligado, a fila é relida a cada 15 s; com ele, também, por garantia.
        const relogio = window.setInterval(() => setAgora(Date.now()), 30_000);
        const leitura = window.setInterval(recarregar, 15_000);
        return () => {
            window.clearInterval(relogio);
            window.clearInterval(leitura);
        };
    }, []);

    return (
        <>
            <Head title="Cozinha" />
            {tempoRealLigado() && props.auth.loja && <OuvirCozinha loja={props.auth.loja.id} />}
            {/* A cozinha é lida de longe: sempre no tema escuro (docs/design.md, 6.2). */}
            <div data-tema="escuro" className="flex flex-1 flex-col gap-4 bg-balcao p-4 text-chapa md:p-6">
                <header className="flex flex-wrap items-baseline justify-between gap-2">
                    <h1 className="placa text-placa">Cozinha</h1>
                    <p className="text-produto font-semibold" role="status">
                        {pedidos.length === 1 ? '1 pedido na fila' : `${pedidos.length} pedidos na fila`}
                    </p>
                </header>
                {pedidos.length === 0 ? (
                    <Vazio titulo="Nenhum pedido na fila.">Os pedidos confirmados no PDV aparecem aqui.</Vazio>
                ) : (
                    <ol aria-label="Fila da cozinha" className="flex gap-4 overflow-x-auto pb-2">
                        {pedidos.map((pedido) => {
                            // Cancelada ou estornada depois de chegar: fica na fila, riscada, até a cozinha tirar (D-58).
                            const desfeita =
                                pedido.situacao === 'cancelada'
                                    ? 'Cancelada'
                                    : pedido.situacao === 'estornada'
                                      ? 'Estornada'
                                      : null;
                            return (
                                <li key={pedido.id} className="flex w-72 shrink-0 *:w-full">
                                    <Comanda
                                        numero={pedido.numero}
                                        rotulo={`Pedido ${pedido.numero}`}
                                        cabecalho={
                                            <>
                                                <p className="text-chapa-suave">
                                                    {espera(pedido.criada_no_aparelho_em, agora)}
                                                </p>
                                                {desfeita && (
                                                    <p className="text-produto font-bold text-ketchup">
                                                        {desfeita}: não preparar
                                                    </p>
                                                )}
                                            </>
                                        }
                                        rodape={
                                            <Botao
                                                className="min-h-14 w-full"
                                                onClick={() =>
                                                    router.put(
                                                        `/cozinha/${pedido.id}/pronto`,
                                                        {},
                                                        { preserveScroll: true },
                                                    )
                                                }
                                            >
                                                {desfeita ? 'Tirar da fila' : 'Pronto'}
                                            </Botao>
                                        }
                                    >
                                        <ul
                                            className={`flex flex-col gap-3 ${desfeita ? 'line-through opacity-70' : ''}`}
                                        >
                                            {pedido.itens.map((item, posicao) => (
                                                <li key={posicao} className="flex flex-col gap-1">
                                                    <p className="text-produto font-bold">
                                                        <span className="numeros">{item.quantidade}</span> {item.nome}
                                                    </p>
                                                    <ul className="flex flex-col pl-6">
                                                        {item.inclui.length > 0 && (
                                                            <li>Inclui {item.inclui.join(', ')}</li>
                                                        )}
                                                        {item.opcoes.map((opcao) => (
                                                            <li key={opcao.nome}>
                                                                {opcao.preco_centavos > 0 ? '+ ' : ''}
                                                                {opcao.nome}
                                                            </li>
                                                        ))}
                                                        {item.observacao && (
                                                            <li className="font-semibold">Obs.: {item.observacao}</li>
                                                        )}
                                                    </ul>
                                                    {item.ingredientes && (
                                                        <details className="pl-6">
                                                            <summary className="flex min-h-11 cursor-pointer items-center font-semibold text-azulejo">
                                                                O que vai
                                                            </summary>
                                                            <ul className="flex list-disc flex-col pl-5">
                                                                {item.ingredientes
                                                                    .split(/[,\n]/)
                                                                    .map((parte) => parte.trim())
                                                                    .filter(Boolean)
                                                                    .map((parte) => (
                                                                        <li key={parte}>{parte}</li>
                                                                    ))}
                                                            </ul>
                                                        </details>
                                                    )}
                                                </li>
                                            ))}
                                        </ul>
                                    </Comanda>
                                </li>
                            );
                        })}
                    </ol>
                )}
            </div>
        </>
    );
}

Cozinha.layout = naOperacao;
