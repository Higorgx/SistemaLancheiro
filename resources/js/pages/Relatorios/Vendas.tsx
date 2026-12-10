import { Head, router } from '@inertiajs/react';

import { FiltroDePeriodo } from '@/components/filtro-de-periodo';
import { CabecalhoPagina, Vazio } from '@/components/ui';
import { reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

interface PorCanal {
    canal: string;
    vendas: number;
    total_centavos: number;
    canceladas: number;
    canceladas_centavos: number;
    estornadas: number;
    estornadas_centavos: number;
    devolvido_centavos: number;
}

interface Props {
    periodo: { de: string; ate: string };
    so_as_minhas: boolean;
    canais: PorCanal[];
    /** Como o pedido chegou ao cliente, seja qual for o canal. */
    modalidades: { modalidade: string; vendas: number; total_centavos: number }[];
    formas: { forma: string; pagamentos: number; total_centavos: number }[];
    /** Só vem para quem pode ver (H89, RN-13). */
    margem?: { receita_centavos: number; cmv_centavos: number; margem_centavos: number };
    /** Só vem para o Proprietário. */
    margem_liberada_ao_gerente?: boolean;
    /** Exportações em CSV que o usuário pode baixar (H90). */
    exportar: ('vendas' | 'caixa' | 'contas')[];
}

export const CANAIS: Record<string, string> = {
    balcao: 'Balcão',
    cardapio: 'Cardápio digital',
    delivery: 'Delivery',
    mesa: 'Mesa',
    whatsapp: 'WhatsApp',
};

const MODALIDADES: Record<string, string> = {
    balcao: 'Balcão',
    retirada: 'Retirada',
    levar_na_mesa: 'Levar na mesa',
    entrega: 'Entrega',
    mesa: 'Mesa e comanda',
};

export const FORMAS: Record<string, string> = {
    dinheiro: 'Dinheiro',
    cartao_credito: 'Cartão de crédito',
    cartao_debito: 'Cartão de débito',
    pix_chave: 'Pix',
};

/** Relatório de vendas (H87, RF-21 CA1): canais com correções e formas de pagamento do período. */
export default function RelatorioDeVendas({
    periodo,
    so_as_minhas,
    canais,
    modalidades,
    formas,
    margem,
    margem_liberada_ao_gerente,
    exportar,
}: Props) {
    return (
        <>
            <Head title="Vendas por canal" />
            <CabecalhoPagina
                titulo="Vendas por canal"
                apoio={so_as_minhas ? 'Só as vendas que você fez.' : 'Todas as vendas da loja no período.'}
            />
            <div className="flex flex-col gap-8">
                <FiltroDePeriodo rota="/relatorios/vendas" periodo={periodo} />

                {exportar.length > 0 && (
                    <nav aria-label="Exportar para o contador" className="flex flex-wrap items-center gap-x-4 gap-y-2">
                        <span className="font-semibold">Exportar em CSV:</span>
                        {exportar.map((tipo) => (
                            <a
                                key={tipo}
                                href={`/relatorios/exportacoes/${tipo}?de=${periodo.de}&ate=${periodo.ate}`}
                                download
                                className="inline-flex min-h-11 items-center underline underline-offset-4"
                            >
                                {{ vendas: 'Vendas', caixa: 'Fechamentos de caixa', contas: 'Contas' }[tipo]}
                            </a>
                        ))}
                    </nav>
                )}

                <section aria-labelledby="canais" className="flex flex-col gap-3">
                    <h2 id="canais" className="placa text-secao">
                        Por canal
                    </h2>
                    {canais.length === 0 ? (
                        <Vazio titulo="Nenhuma venda no período." />
                    ) : (
                        <div className="overflow-x-auto">
                            <table className="numeros w-full max-w-4xl text-right">
                                <thead>
                                    <tr className="border-b border-linha">
                                        <th className="py-2 text-left">Canal</th>
                                        <th>Vendas</th>
                                        <th>Total</th>
                                        <th>Canceladas</th>
                                        <th>Estornadas</th>
                                        <th>Devolvido</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {canais.map((linha) => (
                                        <tr key={linha.canal} className="border-b border-linha">
                                            <th scope="row" className="py-2 text-left font-normal">
                                                {CANAIS[linha.canal] ?? linha.canal}
                                            </th>
                                            <td>{linha.vendas}</td>
                                            <td>{reais(linha.total_centavos)}</td>
                                            <td>
                                                {linha.canceladas} ({reais(linha.canceladas_centavos)})
                                            </td>
                                            <td>
                                                {linha.estornadas} ({reais(linha.estornadas_centavos)})
                                            </td>
                                            <td>{reais(linha.devolvido_centavos)}</td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    )}
                </section>

                {modalidades.length > 0 && (
                    <section aria-labelledby="modalidades" className="flex flex-col gap-3">
                        <h2 id="modalidades" className="placa text-secao">
                            Por modalidade
                        </h2>
                        <p className="text-chapa-suave">
                            Como o pedido chegou ao cliente, de qualquer canal. Sem canceladas e estornadas.
                        </p>
                        <table className="numeros w-full max-w-xl text-right">
                            <thead>
                                <tr className="border-b border-linha">
                                    <th className="py-2 text-left">Modalidade</th>
                                    <th>Vendas</th>
                                    <th>Total</th>
                                </tr>
                            </thead>
                            <tbody>
                                {modalidades.map((linha) => (
                                    <tr key={linha.modalidade} className="border-b border-linha">
                                        <th scope="row" className="py-2 text-left font-normal">
                                            {MODALIDADES[linha.modalidade] ?? linha.modalidade}
                                        </th>
                                        <td>{linha.vendas}</td>
                                        <td>{reais(linha.total_centavos)}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </section>
                )}

                {margem && (
                    <section aria-labelledby="margem" className="flex flex-col gap-3">
                        <h2 id="margem" className="placa text-secao">
                            CMV e margem
                        </h2>
                        <dl className="grid max-w-2xl grid-cols-3 gap-4">
                            {(
                                [
                                    ['Receita', margem.receita_centavos],
                                    ['CMV', margem.cmv_centavos],
                                    ['Margem', margem.margem_centavos],
                                ] as const
                            ).map(([rotulo, valor]) => (
                                <div key={rotulo} className="flex flex-col">
                                    <dt className="text-chapa-suave">{rotulo}</dt>
                                    <dd className="numeros text-lg font-bold">{reais(valor)}</dd>
                                </div>
                            ))}
                        </dl>
                        {margem.receita_centavos > 0 && (
                            <p className="numeros">
                                Margem de {((margem.margem_centavos / margem.receita_centavos) * 100).toFixed(1)}% da
                                receita.
                            </p>
                        )}
                        {margem_liberada_ao_gerente !== undefined && (
                            <label className="flex min-h-11 items-center gap-2">
                                <input
                                    type="checkbox"
                                    checked={margem_liberada_ao_gerente}
                                    onChange={(evento) =>
                                        router.put(
                                            '/relatorios/margem-do-gerente',
                                            { liberada: evento.target.checked },
                                            { preserveScroll: true },
                                        )
                                    }
                                />
                                O Gerente também vê CMV e margem
                            </label>
                        )}
                    </section>
                )}

                <section aria-labelledby="formas" className="flex flex-col gap-3">
                    <h2 id="formas" className="placa text-secao">
                        Por forma de pagamento
                    </h2>
                    {formas.length === 0 ? (
                        <Vazio titulo="Nenhum pagamento no período." />
                    ) : (
                        <table className="numeros w-full max-w-xl text-right">
                            <thead>
                                <tr className="border-b border-linha">
                                    <th className="py-2 text-left">Forma</th>
                                    <th>Pagamentos</th>
                                    <th>Total</th>
                                </tr>
                            </thead>
                            <tbody>
                                {formas.map((linha) => (
                                    <tr key={linha.forma} className="border-b border-linha">
                                        <th scope="row" className="py-2 text-left font-normal">
                                            {FORMAS[linha.forma] ?? linha.forma}
                                        </th>
                                        <td>{linha.pagamentos}</td>
                                        <td>{reais(linha.total_centavos)}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    )}
                </section>
            </div>
        </>
    );
}

RelatorioDeVendas.layout = naRetaguarda;
