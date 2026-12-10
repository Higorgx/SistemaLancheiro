import { Form, Head, Link, useForm } from '@inertiajs/react';
import { useState } from 'react';

import { PainelDeAutorizacao, type DadosDaAutorizacao } from '@/components/painel-de-autorizacao';
import { Aviso, Botao, CabecalhoPagina, Comanda, Vazio } from '@/components/ui';
import { useOnline } from '@/conexao';
import { data, hora, reais } from '@/formatos';
import { naOperacao } from '@/layouts/Operacao';
import { CANAIS } from '@/pages/Relatorios/Vendas';

type Situacao = 'pendente' | 'paga' | 'cancelada' | 'estornada';
type Acao = 'cancelamento' | 'estorno' | 'devolucao' | 'reabertura';

interface VendaDaLista {
    id: number;
    numero: string;
    total_centavos: number;
    situacao: Situacao;
    vendedor: string;
    criada_no_aparelho_em: string;
    revisao: string | null;
    canal: string;
    cliente_id: number | null;
    cliente: string | null;
}

interface Filtro {
    busca: string | null;
    dia: string | null;
    /** Há mais vendas que as da lista: o filtro acha as outras. */
    mais: boolean;
}

interface Conflito {
    id: string;
    tipo: string;
    usuario: string;
    aparelho: string;
    criado_no_aparelho_em: string;
    motivo: string | null;
}

const EVENTO: Record<string, string> = {
    venda_criada: 'Venda',
    pagamento_registrado: 'Pagamento',
    movimento_caixa: 'Sangria ou suprimento',
    pix_confirmado: 'Confirmação de Pix',
};

interface VendaEscolhida extends VendaDaLista {
    itens: {
        id: number;
        nome: string;
        quantidade: number;
        devolvidos: number;
        preco_centavos: number;
    }[];
    pagamentos: {
        id: number;
        forma: string;
        valor_centavos: number;
        desfeito: boolean;
    }[];
    saidas: { id: number; acao: Acao; forma: string; valor_centavos: number }[];
}

export const SITUACAO: Record<Situacao, string> = {
    pendente: 'Em aberto',
    paga: 'Paga',
    cancelada: 'Cancelada',
    estornada: 'Estornada',
};

const FORMA: Record<string, string> = {
    dinheiro: 'Dinheiro',
    cartao: 'Cartão',
    pix_chave: 'Pix pela chave',
};

const ACOES: Record<Acao, { botao: string; titulo: string; descricao: string; confirmar: string }> = {
    cancelamento: {
        botao: 'Cancelar venda',
        titulo: 'Cancelar a venda',
        descricao: 'O que foi recebido sai do caixa, na forma em que entrou.',
        confirmar: 'Cancelar venda',
    },
    estorno: {
        botao: 'Estornar',
        titulo: 'Estornar a venda',
        descricao: 'Devolve ao cliente tudo o que ele pagou; o valor sai do caixa em cada forma.',
        confirmar: 'Estornar venda',
    },
    devolucao: {
        botao: 'Devolver itens',
        titulo: 'Devolver itens',
        descricao: 'Sai do caixa o valor dos itens devolvidos, dos pagamentos mais antigos primeiro.',
        confirmar: 'Registrar devolução',
    },
    reabertura: {
        botao: 'Reabrir',
        titulo: 'Reabrir a venda',
        descricao: 'A venda volta a ficar em aberto e o recebido sai do caixa; receba de novo no PDV.',
        confirmar: 'Reabrir venda',
    },
};

function acoesDe(venda: VendaEscolhida): Acao[] {
    if (venda.situacao === 'pendente') return ['cancelamento'];
    if (venda.situacao !== 'paga') return [];
    const teveDevolucao = venda.itens.some((item) => item.devolvidos > 0);
    const podeDevolver = venda.itens.some((item) => item.devolvidos < item.quantidade);
    return [
        'cancelamento',
        'estorno',
        ...(podeDevolver ? (['devolucao'] as const) : []),
        ...(teveDevolucao ? [] : (['reabertura'] as const)),
    ];
}

/** Correção com motivo e autorização na hora, no painel ao lado da venda (H51, RF-24, C-008). */
function Corrigir({
    venda,
    acao,
    autorizaSozinho,
    aoFechar,
}: {
    venda: VendaEscolhida;
    acao: Acao;
    autorizaSozinho: boolean;
    aoFechar: () => void;
}) {
    const online = useOnline();
    const formulario = useForm({
        acao: acao as string,
        motivo: '',
        email: '',
        senha: '',
        itens: venda.itens.map((item) => ({ item_id: item.id, quantidade: 0 })),
    });
    const texto = ACOES[acao];
    const devolvido = formulario.data.itens.reduce(
        (soma, escolha) =>
            soma + escolha.quantidade * (venda.itens.find((item) => item.id === escolha.item_id)?.preco_centavos ?? 0),
        0,
    );
    return (
        <PainelDeAutorizacao
            titulo={texto.titulo}
            descricao={texto.descricao}
            pedeAutorizador={!autorizaSozinho}
            dados={formulario.data}
            erros={formulario.errors}
            mudar={(campo: keyof DadosDaAutorizacao, valor) => formulario.setData(campo, valor)}
            confirmar={acao === 'devolucao' ? `${texto.confirmar} de ${reais(devolvido)}` : texto.confirmar}
            destrutivo={acao !== 'reabertura'}
            ocupado={formulario.processing}
            desligado={!online}
            cancelar="Voltar"
            aoCancelar={aoFechar}
            aoEnviar={() =>
                formulario.post(`/vendas/${venda.id}/correcoes`, {
                    preserveScroll: true,
                    onSuccess: aoFechar,
                })
            }
        >
            {acao === 'devolucao' && (
                <fieldset className="flex flex-col gap-2">
                    <legend className="mb-2 font-semibold">Itens devolvidos</legend>
                    {venda.itens.map((item, indice) => {
                        const resta = item.quantidade - item.devolvidos;
                        return (
                            <label key={item.id} className="flex min-h-11 items-center justify-between gap-3">
                                <span>
                                    {item.nome}{' '}
                                    <span className="text-chapa-suave">
                                        (pode devolver {resta}, {reais(item.preco_centavos)} cada)
                                    </span>
                                </span>
                                <input
                                    type="number"
                                    min={0}
                                    max={resta}
                                    disabled={resta === 0}
                                    aria-label={`Quantidade devolvida de ${item.nome}`}
                                    value={formulario.data.itens[indice].quantidade}
                                    onChange={(evento) =>
                                        formulario.setData(
                                            'itens',
                                            formulario.data.itens.map((escolha, outro) =>
                                                outro === indice
                                                    ? {
                                                          ...escolha,
                                                          quantidade: Number(evento.target.value) || 0,
                                                      }
                                                    : escolha,
                                            ),
                                        )
                                    }
                                    className="numeros min-h-11 w-20 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3"
                                />
                            </label>
                        );
                    })}
                </fieldset>
            )}
        </PainelDeAutorizacao>
    );
}

function Detalhe({ venda, autorizaSozinho }: { venda: VendaEscolhida; autorizaSozinho: boolean }) {
    const [acao, setAcao] = useState<Acao | null>(null);
    const acoes = acoesDe(venda);
    if (acao) {
        return (
            <Corrigir
                key={acao}
                venda={venda}
                acao={acao}
                autorizaSozinho={autorizaSozinho}
                aoFechar={() => setAcao(null)}
            />
        );
    }
    return (
        <Comanda
            numero={`Pedido ${venda.numero}`}
            rotulo={`Venda ${venda.numero}`}
            cabecalho={
                <div className="flex flex-col gap-1 text-chapa-suave">
                    <p>
                        {SITUACAO[venda.situacao]} · {CANAIS[venda.canal] ?? venda.canal} · {venda.vendedor},{' '}
                        {data(venda.criada_no_aparelho_em)} {hora(venda.criada_no_aparelho_em)}
                    </p>
                    {venda.cliente_id !== null && (
                        <p>
                            Cliente:{' '}
                            <Link href={`/clientes/${venda.cliente_id}`} className="font-semibold text-chapa underline">
                                {venda.cliente}
                            </Link>
                        </p>
                    )}
                </div>
            }
            rodape={
                <div className="flex flex-col gap-3">
                    <p className="flex justify-between text-produto font-bold">
                        <span>Total</span>
                        <span className="numeros">{reais(venda.total_centavos)}</span>
                    </p>
                    {acoes.length > 0 ? (
                        <div className="flex flex-wrap gap-2">
                            {acoes.map((opcao) => (
                                <Botao
                                    key={opcao}
                                    variante={opcao === 'reabertura' ? 'secundario' : 'destrutivo'}
                                    onClick={() => setAcao(opcao)}
                                >
                                    {ACOES[opcao].botao}
                                </Botao>
                            ))}
                        </div>
                    ) : (
                        <p className="text-chapa-suave">Venda revertida: não há mais correção.</p>
                    )}
                </div>
            }
        >
            {venda.revisao && (
                <Aviso tom="atencao">
                    <p className="font-bold">Para revisar: o catálogo mudou durante a queda.</p>
                    <p>{venda.revisao} A venda vale pelo catálogo usado no aparelho.</p>
                </Aviso>
            )}
            <ul aria-label="Itens" className="flex flex-col gap-1">
                {venda.itens.map((item) => (
                    <li key={item.id} className="flex justify-between gap-3">
                        <span>
                            {item.quantidade} {item.nome}
                            {item.devolvidos > 0 && (
                                <span className="text-chapa-suave">
                                    {' '}
                                    ({item.devolvidos} devolvido{item.devolvidos > 1 ? 's' : ''})
                                </span>
                            )}
                        </span>
                        <span className="numeros">{reais(item.quantidade * item.preco_centavos)}</span>
                    </li>
                ))}
            </ul>
            {venda.pagamentos.length > 0 && (
                <ul aria-label="Pagamentos" className="flex flex-col gap-1 text-chapa-suave">
                    {venda.pagamentos.map((pagamento) => (
                        <li key={pagamento.id} className="flex justify-between gap-3">
                            <span>
                                {FORMA[pagamento.forma] ?? pagamento.forma}
                                {pagamento.desfeito && ' (desfeito)'}
                            </span>
                            <span className="numeros">{reais(pagamento.valor_centavos)}</span>
                        </li>
                    ))}
                </ul>
            )}
            {venda.saidas.length > 0 && (
                <ul aria-label="Saídas do caixa" className="flex flex-col gap-1">
                    {venda.saidas.map((saida) => (
                        <li key={saida.id} className="flex justify-between gap-3 text-ketchup">
                            <span>
                                Saída por {ACOES[saida.acao].botao.toLowerCase()}, {FORMA[saida.forma] ?? saida.forma}
                            </span>
                            <span className="numeros">− {reais(saida.valor_centavos)}</span>
                        </li>
                    ))}
                </ul>
            )}
        </Comanda>
    );
}

export default function Vendas({
    vendas,
    venda,
    autoriza_sozinho: autorizaSozinho,
    conflitos,
    filtro,
}: {
    vendas: VendaDaLista[];
    venda: VendaEscolhida | null;
    autoriza_sozinho: boolean;
    conflitos: Conflito[] | null;
    filtro: Filtro;
}) {
    // A venda escolhida mantém a busca no endereço, para a lista continuar filtrada.
    const consulta = new URLSearchParams(
        Object.entries({ busca: filtro.busca ?? '', dia: filtro.dia ?? '' }).filter(([, valor]) => valor),
    ).toString();
    const filtrada = Boolean(filtro.busca || filtro.dia);
    return (
        <>
            <Head title="Vendas" />
            <div className="flex flex-1 flex-col gap-6 p-4 md:p-6">
                <CabecalhoPagina
                    titulo="Vendas"
                    apoio="Cancelar, estornar, devolver ou reabrir: com motivo e autorização na hora."
                />
                {conflitos && conflitos.length > 0 && (
                    <section aria-label="Conflitos de sincronização">
                        <Aviso tom="erro">
                            <p className="font-bold">
                                {conflitos.length === 1
                                    ? '1 ação do aparelho recusada por permissão.'
                                    : `${conflitos.length} ações do aparelho recusadas por permissão.`}{' '}
                                Confira com quem fez antes de retomar.
                            </p>
                            <ul className="mt-2 flex flex-col gap-1">
                                {conflitos.map((conflito) => (
                                    <li key={conflito.id}>
                                        {EVENTO[conflito.tipo] ?? conflito.tipo} de {conflito.usuario}, aparelho{' '}
                                        {conflito.aparelho}, {data(conflito.criado_no_aparelho_em)}{' '}
                                        {hora(conflito.criado_no_aparelho_em)}: {conflito.motivo}
                                    </li>
                                ))}
                            </ul>
                        </Aviso>
                    </section>
                )}
                <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_minmax(22rem,28rem)]">
                    <section aria-label="Últimas vendas" className="flex flex-col gap-2">
                        <Form
                            action="/vendas"
                            method="get"
                            role="search"
                            aria-label="Buscar vendas"
                            options={{ preserveScroll: true }}
                            className="flex flex-wrap items-end gap-2"
                        >
                            <label className="flex min-w-48 flex-1 flex-col gap-1">
                                <span className="font-semibold">Número, cliente ou telefone</span>
                                <input
                                    type="search"
                                    name="busca"
                                    defaultValue={filtro.busca ?? ''}
                                    autoComplete="off"
                                    className="min-h-12 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa hover:border-chapa focus-visible:border-azulejo"
                                />
                            </label>
                            <label className="flex flex-col gap-1">
                                <span className="font-semibold">Dia</span>
                                <input
                                    type="date"
                                    name="dia"
                                    defaultValue={filtro.dia ?? ''}
                                    className="min-h-12 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa hover:border-chapa focus-visible:border-azulejo"
                                />
                            </label>
                            <Botao type="submit" className="min-h-12">
                                Buscar
                            </Botao>
                            {filtrada && (
                                <Link href="/vendas" className="flex min-h-12 items-center font-semibold underline">
                                    Limpar
                                </Link>
                            )}
                        </Form>
                        {vendas.length === 0 ? (
                            <Vazio titulo={filtrada ? 'Nenhuma venda encontrada.' : 'Nenhuma venda ainda.'}>
                                {filtrada && 'Confira o número, o nome ou o dia.'}
                            </Vazio>
                        ) : (
                            <ul className="flex flex-col gap-1">
                                {vendas.map((item) => (
                                    <li key={item.id}>
                                        <Link
                                            href={`/vendas/${item.id}${consulta ? `?${consulta}` : ''}`}
                                            preserveScroll
                                            aria-current={venda?.id === item.id ? 'true' : undefined}
                                            className="flex min-h-12 items-center justify-between gap-3 rounded-ui bg-papel px-4 ring-1 ring-linha hover:bg-balcao aria-[current]:ring-2 aria-[current]:ring-chapa"
                                        >
                                            <span className="flex flex-col">
                                                <span className="font-semibold">{item.numero}</span>
                                                <span className="text-apoio text-chapa-suave">
                                                    {SITUACAO[item.situacao]} · {CANAIS[item.canal] ?? item.canal}
                                                    {item.cliente && ` · ${item.cliente}`} · {item.vendedor},{' '}
                                                    {data(item.criada_no_aparelho_em)}{' '}
                                                    {hora(item.criada_no_aparelho_em)}
                                                    {item.revisao && (
                                                        <span className="font-semibold text-chapa">
                                                            {' '}
                                                            · Para revisar
                                                        </span>
                                                    )}
                                                </span>
                                            </span>
                                            <span className="numeros font-semibold">{reais(item.total_centavos)}</span>
                                        </Link>
                                    </li>
                                ))}
                            </ul>
                        )}
                        {filtro.mais && (
                            <p className="text-chapa-suave">
                                Mostrando as {vendas.length} mais recentes. Busque pelo número, pelo cliente ou pelo dia
                                para achar as outras.
                            </p>
                        )}
                    </section>
                    <div className="flex flex-col gap-4">
                        {venda ? (
                            <Detalhe key={venda.id} venda={venda} autorizaSozinho={autorizaSozinho} />
                        ) : (
                            vendas.length > 0 && (
                                <p className="text-chapa-suave">Escolha uma venda para ver e corrigir.</p>
                            )
                        )}
                    </div>
                </div>
            </div>
        </>
    );
}

Vendas.layout = naOperacao;
