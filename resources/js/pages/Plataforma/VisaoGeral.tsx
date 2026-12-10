import { Head, Link } from '@inertiajs/react';

import { ESTADOS } from '@/components/plataforma';
import { CabecalhoPagina } from '@/components/ui';
import { dinheiro } from '@/formatos';
import { naPlataforma } from '@/layouts/Plataforma';

interface Visao {
    lojas: number;
    por_estado: Record<string, number>;
    receita_mensal_centavos: number | null;
    pagantes: number;
    testes_sem_pagar: number;
    cancelamentos_no_mes: number;
    inadimplencia: { faixa: string; lojas: number; valor_centavos: number | null }[];
    paradas: { id: number; nome: string; dias: number }[];
    eventos_com_erro: number;
}

/** Número grande com o rótulo embaixo: a visão geral é para ler de relance. */
function Numero({ valor, rotulo, apoio }: { valor: string; rotulo: string; apoio?: string }) {
    return (
        <div className="flex flex-col gap-1 border-t-2 border-chapa pt-3">
            <span className="numeros text-placa leading-none font-bold">{valor}</span>
            <span className="font-semibold">{rotulo}</span>
            {apoio && <span className="text-apoio text-chapa-suave">{apoio}</span>}
        </div>
    );
}

const ORDEM = ['teste', 'ativa', 'em_atraso', 'restrita', 'suspensa', 'cancelada', 'sem_assinatura'];

/** Visão geral da plataforma (H157): lojas por estado, receita, conversão, paradas e inadimplência. */
export default function VisaoGeral({ visao, dias_parada }: { visao: Visao; dias_parada: number }) {
    const fimDeTeste = visao.pagantes + visao.testes_sem_pagar;
    const conversao = fimDeTeste === 0 ? '—' : `${Math.round((100 * visao.pagantes) / fimDeTeste)}%`;
    const comValores = visao.receita_mensal_centavos !== null;
    return (
        <>
            <Head title="Visão geral" />
            <CabecalhoPagina titulo="Visão geral" apoio={`${visao.lojas} lojas na plataforma.`} />

            <div className="grid max-w-5xl gap-6 sm:grid-cols-2 lg:grid-cols-4">
                {comValores && (
                    <Numero
                        valor={dinheiro(visao.receita_mensal_centavos ?? 0)}
                        rotulo="Receita mensal recorrente"
                        apoio="Planos das lojas ativas, em atraso ou restritas."
                    />
                )}
                <Numero
                    valor={conversao}
                    rotulo="Testes que viraram pagantes"
                    apoio={`${visao.pagantes} de ${fimDeTeste} que já passaram do teste ou pagaram.`}
                />
                <Numero
                    valor={String(visao.paradas.length)}
                    rotulo="Lojas paradas"
                    apoio={`Sem pedido há ${dias_parada} dias ou mais.`}
                />
                <Numero valor={String(visao.cancelamentos_no_mes)} rotulo="Cancelamentos no mês" />
            </div>

            <section aria-labelledby="estados" className="flex max-w-5xl flex-col gap-3">
                <h2 id="estados" className="text-produto font-bold">
                    Lojas por estado
                </h2>
                <ul className="flex flex-wrap gap-x-8 gap-y-3">
                    {ORDEM.filter((estado) => visao.por_estado[estado]).map((estado) => (
                        <li key={estado} className="flex flex-col">
                            {estado === 'sem_assinatura' ? (
                                <span className="numeros text-secao font-bold">{visao.por_estado[estado]}</span>
                            ) : (
                                <Link
                                    href={`/plataforma?estado=${estado}`}
                                    className="numeros text-secao font-bold underline"
                                >
                                    {visao.por_estado[estado]}
                                </Link>
                            )}
                            <span>{estado === 'sem_assinatura' ? 'Sem assinatura' : (ESTADOS[estado] ?? estado)}</span>
                        </li>
                    ))}
                </ul>
            </section>

            <section aria-labelledby="inadimplencia" className="flex max-w-5xl flex-col gap-3">
                <h2 id="inadimplencia" className="text-produto font-bold">
                    Inadimplência
                </h2>
                <table className="max-w-[60ch] text-left">
                    <thead>
                        <tr>
                            <th className="py-2 pr-6">Vencida há</th>
                            <th className="py-2 pr-6 text-right">Lojas</th>
                            {comValores && <th className="py-2 text-right">Valor parado</th>}
                        </tr>
                    </thead>
                    <tbody>
                        {visao.inadimplencia.map((faixa) => (
                            <tr key={faixa.faixa} className="border-t border-linha">
                                <td className="py-2 pr-6">{faixa.faixa}</td>
                                <td className="numeros py-2 pr-6 text-right">{faixa.lojas}</td>
                                {comValores && (
                                    <td className="numeros py-2 text-right">{dinheiro(faixa.valor_centavos ?? 0)}</td>
                                )}
                            </tr>
                        ))}
                    </tbody>
                </table>
                {visao.eventos_com_erro > 0 && (
                    <p className="text-ketchup">
                        {visao.eventos_com_erro === 1
                            ? '1 aviso do provedor de cobrança chegou com erro.'
                            : `${visao.eventos_com_erro} avisos do provedor de cobrança chegaram com erro.`}
                    </p>
                )}
            </section>

            <section aria-labelledby="paradas" className="flex max-w-5xl flex-col gap-3">
                <h2 id="paradas" className="text-produto font-bold">
                    Lojas paradas
                </h2>
                {visao.paradas.length === 0 ? (
                    <p className="text-chapa-suave">Todas as lojas tiveram pedido nos últimos {dias_parada} dias.</p>
                ) : (
                    <ul className="flex flex-col divide-y divide-linha">
                        {visao.paradas.map((loja) => (
                            <li key={loja.id} className="flex items-center gap-3 py-2">
                                <Link href={`/plataforma/lojas/${loja.id}`} className="font-semibold underline">
                                    {loja.nome}
                                </Link>
                                <span className="text-chapa-suave">sem pedido há {loja.dias} dias</span>
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </>
    );
}

VisaoGeral.layout = naPlataforma;
