import { Head, router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { Botao, Comanda, Vazio } from '@/components/ui';
import { naOperacao } from '@/layouts/Operacao';
import { BotaoDoSom, usePedidoNovo } from '@/pedido-novo';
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
    saida: 'balcao' | 'entrega' | 'retirada' | 'mesa';
    para: string | null;
    itens: ItemNaCozinha[];
}

const SAIDA: Record<PedidoNaCozinha['saida'], string> = {
    balcao: 'Balcão',
    entrega: 'Entrega',
    retirada: 'Retirada',
    mesa: 'Mesa',
};

/** Espera que pede atenção (mostarda) e que já é atraso (ketchup), em minutos. */
const ATENCAO_MIN = 10;
const ATRASO_MIN = 20;

const recarregar = () => router.reload({ only: ['pedidos', 'recentes'] });

/** Pedido confirmado no canal da loja: a lista vem de novo do servidor, nunca do canal. */
function OuvirCozinha({ loja }: { loja: number }) {
    useCozinha(loja, recarregar);
    return null;
}

function minutosDesde(desde: string, agora: number): number {
    return Math.max(0, Math.floor((agora - new Date(desde).getTime()) / 60_000));
}

function Espera({ minutos }: { minutos: number }) {
    const cor = minutos >= ATRASO_MIN ? 'text-ketchup' : minutos >= ATENCAO_MIN ? 'text-mostarda-escura' : 'text-chapa';
    return (
        <p className={`numeros text-placa font-bold ${cor}`}>
            {minutos === 0 ? 'agora' : `${minutos} min`}
            {minutos >= ATRASO_MIN && <span className="text-produto"> · atrasado</span>}
        </p>
    );
}

interface AcabouDeSair {
    id: number;
    numero: string;
    para: string | null;
    pronta_em: string;
}

/** Pronto por engano (H140): volta para a fila nos primeiros 5 minutos. */
function AcabaramDeSair({ recentes }: { recentes: AcabouDeSair[] }) {
    const [voltando, setVoltando] = useState<number | null>(null);
    if (recentes.length === 0) return null;
    return (
        <section aria-labelledby="acabaram-de-sair" className="flex flex-col gap-2">
            <h2 id="acabaram-de-sair" className="text-produto font-bold">
                Acabaram de sair
            </h2>
            <ul className="flex flex-wrap gap-3">
                {recentes.map((pedido) => (
                    <li
                        key={pedido.id}
                        className="flex items-center gap-3 rounded-ui bg-papel px-3 py-2 ring-1 ring-linha"
                    >
                        <span className="font-semibold">
                            {pedido.numero}
                            {pedido.para && ` · ${pedido.para}`}
                        </span>
                        <Botao
                            aria-label={`Voltar o pedido ${pedido.numero} para a fila`}
                            disabled={voltando === pedido.id}
                            onClick={() => {
                                setVoltando(pedido.id);
                                router.delete(`/cozinha/${pedido.id}/pronto`, {
                                    preserveScroll: true,
                                    onFinish: () => setVoltando(null),
                                });
                            }}
                        >
                            Voltar para a fila
                        </Botao>
                    </li>
                ))}
            </ul>
        </section>
    );
}

export default function Cozinha({ pedidos, recentes }: { pedidos: PedidoNaCozinha[]; recentes: AcabouDeSair[] }) {
    const { props } = usePage();
    const [agora, setAgora] = useState(() => Date.now());
    const { novos, som, alternarSom } = usePedidoNovo(pedidos.map((pedido) => pedido.id));
    const [enviando, setEnviando] = useState<number | null>(null);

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
                    <div className="flex flex-wrap items-center gap-3">
                        <p className="text-produto font-semibold" role="status">
                            {pedidos.length === 1 ? '1 pedido na fila' : `${pedidos.length} pedidos na fila`}
                        </p>
                        <BotaoDoSom som={som} aoAlternar={alternarSom} />
                    </div>
                </header>
                {pedidos.length === 0 ? (
                    <Vazio titulo="Nenhum pedido na fila.">
                        Os pedidos do PDV, do cardápio digital e das mesas aparecem aqui assim que são confirmados.
                    </Vazio>
                ) : (
                    <ol
                        aria-label="Fila da cozinha"
                        className="grid grid-cols-[repeat(auto-fill,minmax(18rem,1fr))] gap-4"
                    >
                        {pedidos.map((pedido) => {
                            // Cancelada ou estornada depois de chegar: fica na fila, riscada, até a cozinha tirar (D-58).
                            const desfeita =
                                pedido.situacao === 'cancelada'
                                    ? 'Cancelada'
                                    : pedido.situacao === 'estornada'
                                      ? 'Estornada'
                                      : null;
                            return (
                                <li
                                    key={pedido.id}
                                    data-novo={novos.has(pedido.id) || undefined}
                                    className="flex rounded-ui *:w-full data-novo:animate-pulso data-novo:ring-4 data-novo:ring-mostarda"
                                >
                                    <Comanda
                                        numero={pedido.numero}
                                        rotulo={`Pedido ${pedido.numero}`}
                                        cabecalho={
                                            <>
                                                <p className="text-produto font-bold">
                                                    {SAIDA[pedido.saida]}
                                                    {pedido.para && `: ${pedido.para}`}
                                                </p>
                                                <Espera minutos={minutosDesde(pedido.criada_no_aparelho_em, agora)} />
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
                                                disabled={enviando === pedido.id}
                                                onClick={() => {
                                                    setEnviando(pedido.id);
                                                    router.put(
                                                        `/cozinha/${pedido.id}/pronto`,
                                                        {},
                                                        { preserveScroll: true, onFinish: () => setEnviando(null) },
                                                    );
                                                }}
                                            >
                                                {enviando === pedido.id
                                                    ? 'Enviando…'
                                                    : desfeita
                                                      ? 'Tirar da fila'
                                                      : 'Pronto'}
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
                <AcabaramDeSair recentes={recentes} />
            </div>
        </>
    );
}

Cozinha.layout = naOperacao;
