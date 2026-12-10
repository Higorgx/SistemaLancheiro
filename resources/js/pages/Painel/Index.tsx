import { Deferred, Head, Link, usePage } from '@inertiajs/react';
import { CircleCheck, Circle, Download, Package, Printer, ShoppingBasket, TriangleAlert } from 'lucide-react';
import type { ReactNode } from 'react';

import { usePodeAbrir } from '@/components/navegacao';
import { Aviso, Botao, CabecalhoPagina, classesDeBotao, Esqueleto, NumeroAnimado, Selo, Vazio } from '@/components/ui';
import { usePendentes } from '@/fila';
import { data, hora, reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';
import { CANAIS } from '@/pages/Relatorios/Vendas';
import { SITUACAO } from '@/pages/Vendas/Index';
import { instalar, usePodeInstalar } from '@/pwa';

interface Hoje {
    vendas: number;
    pedidos: number;
    vendas_semana_passada: number;
    pedidos_semana_passada: number;
    caixa_aberto: boolean;
    ja_vendeu: boolean;
}

interface Pedido {
    id: number;
    numero: string;
    total_centavos: number;
    situacao: keyof typeof SITUACAO;
    canal: string;
    cliente: string | null;
    criada_no_aparelho_em: string;
}

interface Situacao {
    produtos: number;
    impressora_configurada: boolean;
    falhas_de_impressao: number;
    estoque_baixo: number | null;
}

function Indicador({ rotulo, children, apoio }: { rotulo: string; children: ReactNode; apoio?: string }) {
    return (
        <div className="flex flex-col gap-1 border-l-4 border-linha py-1 pl-4">
            <dt className="text-apoio text-chapa-suave">{rotulo}</dt>
            <dd className="placa text-placa">{children}</dd>
            {apoio && <dd className="text-apoio text-chapa-suave">{apoio}</dd>}
        </div>
    );
}

/** "terça passada", "sábado passado": o mesmo dia da semana, há 7 dias. */
function diaPassado(hoje: Date): string {
    const dia = new Date(hoje.getTime() - 7 * 86_400_000)
        .toLocaleDateString('pt-BR', { weekday: 'long', timeZone: 'America/Sao_Paulo' })
        .replace('-feira', '');
    return `${dia} ${dia === 'sábado' || dia === 'domingo' ? 'passado' : 'passada'}`;
}

/** Hoje contra o mesmo dia da semana passada, até a mesma hora (H112). */
function comparacao(agora: number, antes: number, dia: string): string {
    if (antes === 0) return `Sem comparação: ${dia} não teve venda até esta hora.`;
    const variacao = Math.round(((agora - antes) / antes) * 100);
    if (variacao === 0) return `Igual a ${dia}, até esta hora.`;
    return `${variacao > 0 ? '+' : '−'}${Math.abs(variacao)}% que ${dia}, até esta hora.`;
}

function AbrirPdv({ principal = false }: { principal?: boolean }) {
    return (
        <Link href="/pdv" className={classesDeBotao(principal ? 'principal' : 'secundario')}>
            <ShoppingBasket aria-hidden className="size-5" />
            Abrir o PDV
        </Link>
    );
}

function InstalarLancheiro() {
    if (!usePodeInstalar()) return null;
    return (
        <Botao onClick={() => void instalar()}>
            <Download aria-hidden className="size-5" />
            Instalar o Lancheiro
        </Botao>
    );
}

/** Link do passo, só para quem pode abrir a tela. */
function IrPara({ href, children }: { href: string; children: ReactNode }) {
    if (!usePodeAbrir(href)) return null;
    return (
        <Link href={href} className={classesDeBotao('secundario')}>
            {children}
        </Link>
    );
}

function PrimeirosPassos({
    situacao,
    caixaAberto,
    vende,
}: {
    situacao: Situacao;
    caixaAberto: boolean;
    vende: boolean;
}) {
    // A venda conta como feita quando existir: aí a loja já vendeu e os passos somem (H110 CA2).
    const passos = [
        {
            rotulo: 'Cadastrar o primeiro produto',
            feito: situacao.produtos > 0,
            acao: <IrPara href="/produtos">Cadastrar produto</IrPara>,
        },
        { rotulo: 'Abrir o caixa', feito: caixaAberto, acao: <IrPara href="/caixa">Abrir o caixa</IrPara> },
        {
            rotulo: 'Configurar a impressora',
            feito: situacao.impressora_configurada,
            acao: <IrPara href="/impressoras">Configurar a impressora</IrPara>,
        },
        { rotulo: 'Fazer a primeira venda', feito: false, acao: vende ? <AbrirPdv /> : null },
    ];
    const feitos = passos.filter((passo) => passo.feito).length;
    const proximo = passos.find((passo) => !passo.feito);

    return (
        <section aria-labelledby="primeiros-passos" className="flex flex-col gap-4 bg-papel p-5">
            <div className="flex flex-wrap items-baseline justify-between gap-2">
                <h2 id="primeiros-passos" className="placa text-secao">
                    Primeiros passos
                </h2>
                <p className="numeros text-apoio text-chapa-suave">
                    {feitos} de {passos.length} feitos
                </p>
            </div>
            <progress
                value={feitos}
                max={passos.length}
                aria-label="Primeiros passos feitos"
                className="h-2 w-full appearance-none overflow-hidden rounded-ui bg-linha [&::-moz-progress-bar]:bg-alface [&::-webkit-progress-bar]:bg-linha [&::-webkit-progress-value]:bg-alface"
            />
            <ol className="flex flex-col">
                {passos.map((passo) => (
                    <li
                        key={passo.rotulo}
                        data-feito={passo.feito || undefined}
                        className="flex min-h-12 flex-wrap items-center gap-3 border-b border-linha py-2 last:border-b-0"
                    >
                        {passo.feito ? (
                            <CircleCheck aria-hidden className="size-5 text-alface" />
                        ) : (
                            <Circle aria-hidden className="size-5 text-chapa-suave" />
                        )}
                        <span className={passo.feito ? 'text-chapa-suave line-through' : 'font-semibold'}>
                            {passo.rotulo}
                        </span>
                        {passo.feito ? (
                            <Selo estado="feita">Feito</Selo>
                        ) : passo === proximo ? (
                            <Selo estado="andamento">Próximo passo</Selo>
                        ) : (
                            <Selo estado="pendente">Por fazer</Selo>
                        )}
                        {passo.acao && !passo.feito && <span className="ml-auto">{passo.acao}</span>}
                    </li>
                ))}
            </ol>
        </section>
    );
}

function Avisos({ situacao }: { situacao: Situacao }) {
    const pendentes = usePendentes();
    const compra = usePodeAbrir('/compras');
    const avisos: ReactNode[] = [];
    if (situacao.falhas_de_impressao > 0) {
        avisos.push(
            <Aviso key="impressao" tom="erro">
                <p className="flex items-center gap-2 font-bold">
                    <Printer aria-hidden className="size-5" />
                    {situacao.falhas_de_impressao === 1
                        ? '1 comanda não foi impressa.'
                        : `${situacao.falhas_de_impressao} comandas não foram impressas.`}
                </p>
                <p>Elas continuam na fila e são impressas de novo quando a impressora responder.</p>
            </Aviso>,
        );
    }
    if (situacao.estoque_baixo) {
        avisos.push(
            <Aviso key="estoque" tom="atencao">
                <p className="flex items-center gap-2 font-bold">
                    <Package aria-hidden className="size-5" />
                    {situacao.estoque_baixo === 1
                        ? '1 insumo abaixo do mínimo.'
                        : `${situacao.estoque_baixo} insumos abaixo do mínimo.`}
                </p>
                <p>
                    {compra ? (
                        <Link href="/compras?repor=1" className="font-semibold underline">
                            Comprar o que falta
                        </Link>
                    ) : (
                        <>
                            <Link href="/insumos" className="font-semibold underline">
                                Ver os insumos
                            </Link>{' '}
                            e avisar quem compra.
                        </>
                    )}
                </p>
            </Aviso>,
        );
    }
    if (pendentes > 0) {
        avisos.push(
            <Aviso key="sincronizar" tom="atencao">
                <p className="flex items-center gap-2 font-bold">
                    <TriangleAlert aria-hidden className="size-5" />
                    {pendentes === 1 ? '1 venda a sincronizar' : `${pendentes} vendas a sincronizar`} neste aparelho.
                </p>
                <p>Elas são enviadas sozinhas assim que a internet voltar.</p>
            </Aviso>,
        );
    }

    return avisos.length > 0 ? (
        <div className="flex flex-col gap-3">{avisos}</div>
    ) : (
        <p className="text-chapa-suave">Nenhum aviso agora.</p>
    );
}

function UltimosPedidos({ pedidos, vende }: { pedidos: Pedido[]; vende: boolean }) {
    if (pedidos.length === 0) {
        return (
            <Vazio titulo="Nenhum pedido hoje." acao={vende ? <AbrirPdv /> : undefined}>
                Os pedidos do dia aparecem aqui, do mais recente para o mais antigo.
            </Vazio>
        );
    }
    return (
        <>
            <ul aria-label="Pedidos de hoje" className="flex flex-col gap-1">
                {pedidos.map((pedido) => (
                    <li key={pedido.id}>
                        <Link
                            href={`/vendas/${pedido.id}`}
                            className="flex min-h-12 items-center justify-between gap-3 rounded-ui bg-papel px-4 ring-1 ring-linha hover:bg-balcao"
                        >
                            <span className="flex flex-col">
                                <span className="font-semibold">{pedido.numero}</span>
                                <span className="text-apoio text-chapa-suave">
                                    <span className="numeros">{hora(pedido.criada_no_aparelho_em)}</span> ·{' '}
                                    {SITUACAO[pedido.situacao]} · {CANAIS[pedido.canal] ?? pedido.canal}
                                    {pedido.cliente && ` · ${pedido.cliente}`}
                                </span>
                            </span>
                            <span className="numeros font-semibold">{reais(pedido.total_centavos)}</span>
                        </Link>
                    </li>
                ))}
            </ul>
            <Link href="/vendas" className="self-start font-semibold underline">
                Ver todas as vendas
            </Link>
        </>
    );
}

export default function Painel({
    hoje,
    ultimos,
    situacao,
}: {
    hoje: Hoje;
    ultimos: Pedido[] | null;
    situacao?: Situacao;
}) {
    const vende = usePodeAbrir('/pdv');
    const ticket = hoje.pedidos > 0 ? Math.round(hoje.vendas / hoje.pedidos) : null;
    const dia = diaPassado(new Date());
    const loja = usePage().props.auth.loja;

    return (
        <>
            <Head title="Painel" />
            <CabecalhoPagina
                titulo="Painel"
                apoio={loja?.nome}
                acao={
                    <div className="flex flex-wrap gap-3">
                        <InstalarLancheiro />
                        {vende && <AbrirPdv principal />}
                    </div>
                }
            />
            <section aria-labelledby="resumo-de-hoje" className="flex flex-col gap-4">
                <h2 id="resumo-de-hoje" className="text-produto font-bold">
                    Hoje, {data(new Date())}
                </h2>
                <dl className="grid grid-cols-2 gap-x-6 gap-y-5 lg:grid-cols-4">
                    <Indicador rotulo="Vendas" apoio={comparacao(hoje.vendas, hoje.vendas_semana_passada, dia)}>
                        <NumeroAnimado valor={hoje.vendas} formato="dinheiro" subirUmaVez="lancheiro.painel-vendas" />
                    </Indicador>
                    <Indicador
                        rotulo="Pedidos"
                        apoio={
                            hoje.pedidos_semana_passada > 0
                                ? comparacao(hoje.pedidos, hoje.pedidos_semana_passada, dia)
                                : undefined
                        }
                    >
                        <NumeroAnimado valor={hoje.pedidos} subirUmaVez="lancheiro.painel-pedidos" />
                    </Indicador>
                    <Indicador rotulo="Ticket médio">
                        {ticket === null ? (
                            <span aria-label="sem pedidos">—</span>
                        ) : (
                            <NumeroAnimado valor={ticket} formato="dinheiro" />
                        )}
                    </Indicador>
                    <Indicador rotulo="Caixa">{hoje.caixa_aberto ? 'Aberto' : 'Fechado'}</Indicador>
                </dl>
            </section>
            <div className="grid grid-cols-1 gap-6 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <div className="flex flex-col gap-6">
                    {!hoje.ja_vendeu && (
                        <Deferred
                            data="situacao"
                            fallback={<Esqueleto linhas={5} rotulo="Carregando os primeiros passos" />}
                        >
                            {situacao && (
                                <PrimeirosPassos situacao={situacao} caixaAberto={hoje.caixa_aberto} vende={vende} />
                            )}
                        </Deferred>
                    )}
                    {ultimos && (
                        <section aria-labelledby="ultimos-pedidos" className="flex flex-col gap-2">
                            <h2 id="ultimos-pedidos" className="placa text-secao">
                                Últimos pedidos
                            </h2>
                            <UltimosPedidos pedidos={ultimos} vende={vende && hoje.ja_vendeu} />
                        </section>
                    )}
                </div>
                <section aria-labelledby="avisos" className="flex flex-col gap-3">
                    <h2 id="avisos" className="placa text-secao">
                        Avisos
                    </h2>
                    <Deferred data="situacao" fallback={<Esqueleto linhas={2} rotulo="Carregando os avisos" />}>
                        {situacao && <Avisos situacao={situacao} />}
                    </Deferred>
                </section>
            </div>
        </>
    );
}

Painel.layout = naRetaguarda;
