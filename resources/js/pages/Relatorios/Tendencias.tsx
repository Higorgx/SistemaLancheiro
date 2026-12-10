import { Head, Link } from '@inertiajs/react';
import { ArrowDownRight, ArrowUpRight, MessageCircle } from 'lucide-react';

import { CabecalhoPagina, Vazio } from '@/components/ui';
import { reais, telefone } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

import { CANAIS, FORMAS } from './Vendas';

interface Mes {
    mes: string;
    vendas: number;
    total_centavos: number;
}

interface Fatia {
    nome: string;
    agora: number;
    antes: number;
}

interface Props {
    sacadas: string[];
    meses: Mes[];
    horarios: { dia: number; hora: number; vendas: number }[];
    produtos: { nome: string; quantidade: number; quantidade_antes: number; total_centavos: number }[];
    canais: Fatia[];
    formas: Fatia[];
    sumidos:
        | {
              id: number;
              nome: string;
              telefone: string | null;
              compras: number;
              total_centavos: number;
              dias_sem_comprar: number;
          }[]
        | null;
}

const MESES = ['jan', 'fev', 'mar', 'abr', 'mai', 'jun', 'jul', 'ago', 'set', 'out', 'nov', 'dez'];
const DIAS = ['Seg', 'Ter', 'Qua', 'Qui', 'Sex', 'Sáb', 'Dom'];
const DIAS_POR_EXTENSO = ['segunda', 'terça', 'quarta', 'quinta', 'sexta', 'sábado', 'domingo'];

function nomeDoMes(mes: string) {
    return MESES[Number(mes.slice(5, 7)) - 1] ?? mes;
}

function porcento(fracao: number) {
    return `${Math.round(fracao * 100)}%`;
}

/** Tendências (pedido do usuário): o ano, os horários, os produtos e os clientes, com as sacadas no topo. */
export default function Tendencias({ sacadas, meses, horarios, produtos, canais, formas, sumidos }: Props) {
    const semDados = meses.every((mes) => mes.vendas === 0);

    return (
        <>
            <Head title="Tendências" />
            <CabecalhoPagina
                titulo="Tendências"
                apoio="O que mudou na loja e o que fazer. Vendas canceladas e estornadas ficam de fora."
            />
            {semDados ? (
                <Vazio titulo="Ainda não há vendas para comparar.">
                    As tendências aparecem depois das primeiras semanas de vendas.
                </Vazio>
            ) : (
                <div className="flex flex-col gap-10">
                    {sacadas.length > 0 && (
                        <section aria-labelledby="sacadas" className="flex max-w-3xl flex-col gap-3">
                            <h2 id="sacadas" className="placa text-secao">
                                Sacadas
                            </h2>
                            <ul className="flex flex-col divide-y divide-linha rounded-ui bg-papel ring-1 ring-linha">
                                {sacadas.map((sacada) => (
                                    <li key={sacada} className="border-l-4 border-mostarda px-4 py-3 text-produto">
                                        {sacada}
                                    </li>
                                ))}
                            </ul>
                        </section>
                    )}

                    <AnoMesAMes meses={meses} />
                    <MapaDeHorarios horarios={horarios} />
                    <Produtos produtos={produtos} />

                    <div className="grid max-w-4xl gap-8 md:grid-cols-2">
                        <Participacao
                            titulo="Canais"
                            id="canais"
                            fatias={canais}
                            nomes={CANAIS}
                            unidade="dos pedidos"
                        />
                        <Participacao
                            titulo="Formas de pagamento"
                            id="formas"
                            fatias={formas}
                            nomes={{ ...FORMAS, cartao: 'Cartão' }}
                            unidade="do valor recebido"
                        />
                    </div>

                    {sumidos && <ClientesSumidos sumidos={sumidos} />}
                </div>
            )}
        </>
    );
}

function AnoMesAMes({ meses }: { meses: Mes[] }) {
    const maior = Math.max(...meses.map((mes) => mes.total_centavos), 1);
    const ultimo = meses.length - 1;

    return (
        <section aria-labelledby="ano" className="flex max-w-4xl flex-col gap-3">
            <h2 id="ano" className="placa text-secao">
                Faturamento mês a mês
            </h2>
            <div aria-hidden className="flex h-48 items-end gap-1.5 border-b border-linha">
                {meses.map((mes, indice) => {
                    const destaque = mes.total_centavos === maior || indice === ultimo - 1;
                    return (
                        <div
                            key={mes.mes}
                            title={`${nomeDoMes(mes.mes)}: ${reais(mes.total_centavos)} em ${mes.vendas} vendas${indice === ultimo ? ' (até hoje)' : ''}`}
                            className="relative flex h-full flex-1 flex-col justify-end"
                        >
                            {destaque && (
                                <span className="numeros pb-1 text-center text-apoio font-semibold whitespace-nowrap">
                                    {reais(mes.total_centavos).replace(/,\d+$/, '')}
                                </span>
                            )}
                            <div
                                className={`rounded-t-sm bg-mostarda ${indice === ultimo ? 'opacity-45' : ''}`}
                                style={{ height: `${(mes.total_centavos / maior) * 100}%` }}
                            />
                        </div>
                    );
                })}
            </div>
            <div aria-hidden className="flex gap-1.5">
                {meses.map((mes, indice) => (
                    <span key={mes.mes} className="flex-1 text-center text-apoio text-chapa-suave">
                        {nomeDoMes(mes.mes)}
                        {indice === meses.length - 1 && '*'}
                    </span>
                ))}
            </div>
            <p className="text-apoio text-chapa-suave">* Mês atual, até hoje.</p>
            <table className="sr-only">
                <caption>Faturamento por mês</caption>
                <thead>
                    <tr>
                        <th>Mês</th>
                        <th>Vendas</th>
                        <th>Faturamento</th>
                    </tr>
                </thead>
                <tbody>
                    {meses.map((mes) => (
                        <tr key={mes.mes}>
                            <th scope="row">{mes.mes}</th>
                            <td>{mes.vendas}</td>
                            <td>{reais(mes.total_centavos)}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </section>
    );
}

function MapaDeHorarios({ horarios }: { horarios: Props['horarios'] }) {
    const comVenda = horarios.filter((horario) => horario.vendas > 0).map((horario) => horario.hora);
    if (comVenda.length === 0) return null;
    const horas = Array.from(
        { length: Math.max(...comVenda) - Math.min(...comVenda) + 1 },
        (_, indice) => Math.min(...comVenda) + indice,
    );
    const contagem = new Map(horarios.map((horario) => [`${horario.dia}-${horario.hora}`, horario.vendas]));
    const maior = Math.max(...horarios.map((horario) => horario.vendas), 1);
    // 13 semanas no período: a média por dia é o total dividido por 13.
    const media = (vendas: number) => (vendas / 13).toLocaleString('pt-BR', { maximumFractionDigits: 1 });

    return (
        <section aria-labelledby="horarios" className="flex flex-col gap-3">
            <h2 id="horarios" className="placa text-secao">
                Dia e hora de movimento
            </h2>
            <p className="text-apoio text-chapa-suave">
                Média de vendas por hora nos últimos três meses. Quanto mais escuro, mais movimento.
            </p>
            <div className="overflow-x-auto">
                <table className="numeros border-separate border-spacing-0.5 text-apoio">
                    <thead>
                        <tr>
                            <th>
                                <span className="sr-only">Dia</span>
                            </th>
                            {horas.map((hora) => (
                                <th key={hora} scope="col" className="min-w-9 font-normal text-chapa-suave">
                                    {hora}h
                                </th>
                            ))}
                        </tr>
                    </thead>
                    <tbody>
                        {DIAS.map((dia, indice) => (
                            <tr key={dia}>
                                <th scope="row" className="pr-2 text-left font-semibold">
                                    {dia}
                                </th>
                                {horas.map((hora) => {
                                    const vendas = contagem.get(`${indice + 1}-${hora}`) ?? 0;
                                    const forca = Math.round((vendas / maior) * 100);
                                    return (
                                        <td
                                            key={hora}
                                            title={`${DIAS_POR_EXTENSO[indice]}, ${hora}h: ${media(vendas)} vendas em média`}
                                            className="relative h-9 rounded-sm ring-1 ring-linha/60"
                                        >
                                            <span
                                                aria-hidden
                                                className="absolute inset-0 rounded-sm bg-mostarda"
                                                style={{ opacity: forca / 100 }}
                                            />
                                            <span className="sr-only">{media(vendas)} vendas em média</span>
                                        </td>
                                    );
                                })}
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </section>
    );
}

function Variacao({ agora, antes }: { agora: number; antes: number }) {
    if (antes === 0) return <span className="text-chapa-suave">novo</span>;
    const variacao = Math.round(((agora - antes) / antes) * 100);
    if (Math.abs(variacao) < 5) return <span className="text-chapa-suave">estável</span>;
    const Seta = variacao > 0 ? ArrowUpRight : ArrowDownRight;
    return (
        <span
            className={`inline-flex items-center gap-1 font-semibold ${variacao > 0 ? 'text-alface' : 'text-ketchup'}`}
        >
            <Seta aria-hidden className="size-4" />
            {variacao > 0 ? '+' : ''}
            {variacao}%
        </span>
    );
}

function Produtos({ produtos }: { produtos: Props['produtos'] }) {
    return (
        <section aria-labelledby="produtos" className="flex max-w-4xl flex-col gap-3">
            <h2 id="produtos" className="placa text-secao">
                Produtos nos últimos 30 dias
            </h2>
            {produtos.length === 0 ? (
                <Vazio titulo="Nenhum produto vendido nos últimos 60 dias." />
            ) : (
                <div className="overflow-x-auto">
                    <table className="numeros w-full text-right">
                        <thead>
                            <tr className="border-b border-linha">
                                <th className="py-2 text-left">Produto</th>
                                <th>Vendidos</th>
                                <th>Contra os 30 dias antes</th>
                                <th>Receita</th>
                            </tr>
                        </thead>
                        <tbody>
                            {produtos.map((produto) => (
                                <tr key={produto.nome} className="border-b border-linha">
                                    <th scope="row" className="py-2 text-left font-semibold">
                                        {produto.nome}
                                    </th>
                                    <td>{produto.quantidade}</td>
                                    <td>
                                        <Variacao agora={produto.quantidade} antes={produto.quantidade_antes} />
                                    </td>
                                    <td>{reais(produto.total_centavos)}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </section>
    );
}

function Participacao({
    titulo,
    id,
    fatias,
    nomes,
    unidade,
}: {
    titulo: string;
    id: string;
    fatias: Fatia[];
    nomes: Record<string, string>;
    unidade: string;
}) {
    return (
        <section aria-labelledby={id} className="flex flex-col gap-3">
            <h2 id={id} className="placa text-secao">
                {titulo}
            </h2>
            <p className="text-apoio text-chapa-suave">Parte {unidade} nos últimos 30 dias, contra seis meses atrás.</p>
            <ul className="flex flex-col gap-3">
                {fatias.map((fatia) => (
                    <li key={fatia.nome} className="flex flex-col gap-1">
                        <div className="flex items-baseline justify-between gap-2">
                            <span className="font-semibold">{nomes[fatia.nome] ?? fatia.nome}</span>
                            <span className="numeros">
                                {porcento(fatia.agora)}{' '}
                                <span className="text-apoio text-chapa-suave">(era {porcento(fatia.antes)})</span>
                            </span>
                        </div>
                        <div aria-hidden className="relative h-2 rounded-full bg-balcao">
                            <div
                                className="absolute inset-y-0 left-0 rounded-full bg-mostarda"
                                style={{ width: porcento(fatia.agora) }}
                            />
                            <div
                                className="absolute -inset-y-1 w-0.5 bg-chapa"
                                style={{ left: porcento(fatia.antes) }}
                            />
                        </div>
                    </li>
                ))}
            </ul>
            <p className="text-apoio text-chapa-suave">A barra é agora; o traço marca seis meses atrás.</p>
        </section>
    );
}

function ClientesSumidos({ sumidos }: { sumidos: NonNullable<Props['sumidos']> }) {
    return (
        <section aria-labelledby="sumidos" className="flex max-w-3xl flex-col gap-3">
            <h2 id="sumidos" className="placa text-secao">
                Clientes frequentes que sumiram
            </h2>
            {sumidos.length === 0 ? (
                <p className="text-chapa-suave">Nenhum cliente frequente parado há mais de um mês.</p>
            ) : (
                <ul className="flex flex-col divide-y divide-linha rounded-ui bg-papel ring-1 ring-linha">
                    {sumidos.map((cliente) => (
                        <li key={cliente.id} className="flex flex-wrap items-center gap-x-4 gap-y-1 px-4 py-3">
                            <Link
                                href={`/clientes/${cliente.id}`}
                                className="font-semibold underline-offset-4 hover:underline"
                            >
                                {cliente.nome}
                            </Link>
                            <span className="numeros text-apoio text-chapa-suave">
                                {cliente.compras} compras · {reais(cliente.total_centavos)} · última há{' '}
                                {cliente.dias_sem_comprar} dias
                            </span>
                            {cliente.telefone && (
                                <a
                                    href={`https://wa.me/55${cliente.telefone}`}
                                    target="_blank"
                                    rel="noreferrer"
                                    className="ml-auto inline-flex min-h-11 items-center gap-2 font-semibold text-alface"
                                    aria-label={`WhatsApp de ${cliente.nome}: ${telefone(cliente.telefone)}`}
                                >
                                    <MessageCircle aria-hidden className="size-5" />
                                    Chamar
                                </a>
                            )}
                        </li>
                    ))}
                </ul>
            )}
        </section>
    );
}

Tendencias.layout = naRetaguarda;
