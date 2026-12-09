import { Head } from '@inertiajs/react';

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
    formas: { forma: string; pagamentos: number; total_centavos: number }[];
}

export const CANAIS: Record<string, string> = {
    balcao: 'Balcão',
    cardapio: 'Cardápio digital',
    delivery: 'Delivery',
    mesa: 'Mesa',
    whatsapp: 'WhatsApp',
};

export const FORMAS: Record<string, string> = {
    dinheiro: 'Dinheiro',
    cartao_credito: 'Cartão de crédito',
    cartao_debito: 'Cartão de débito',
    pix_chave: 'Pix',
};

/** Relatório de vendas (H87, RF-21 CA1): canais com correções e formas de pagamento do período. */
export default function RelatorioDeVendas({ periodo, so_as_minhas, canais, formas }: Props) {
    return (
        <>
            <Head title="Vendas por canal" />
            <CabecalhoPagina
                titulo="Vendas por canal"
                apoio={so_as_minhas ? 'Só as vendas que você fez.' : 'Todas as vendas da loja no período.'}
            />
            <div className="flex flex-col gap-8">
                <FiltroDePeriodo rota="/relatorios/vendas" periodo={periodo} />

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
