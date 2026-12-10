import { Head, Link } from '@inertiajs/react';

import { CabecalhoPagina, Vazio } from '@/components/ui';
import { data, documento, reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';
import { ListaDeCompras, type Compra } from '@/pages/Compras/Index';
import type { Fornecedor } from '@/pages/Fornecedores/Index';

interface CustoDoInsumo {
    insumo: string;
    unidade: string;
    ultimo_centavos: number;
    anterior_centavos: number | null;
    ultima_em: string;
}

/** Quanto o último custo mudou contra a compra anterior, em texto: a cor só reforça. */
function Variacao({ custo }: { custo: CustoDoInsumo }) {
    if (custo.anterior_centavos === null) return <span className="text-chapa-suave">Primeira compra</span>;
    const diferenca = custo.ultimo_centavos - custo.anterior_centavos;
    if (diferenca === 0) return <span className="text-chapa-suave">Igual à anterior</span>;
    const percentual = Math.round((Math.abs(diferenca) / custo.anterior_centavos) * 100);
    return diferenca > 0 ? (
        <span className="font-semibold text-ketchup">
            Subiu {reais(diferenca)} ({percentual}%)
        </span>
    ) : (
        <span className="font-semibold text-alface">
            Caiu {reais(-diferenca)} ({percentual}%)
        </span>
    );
}

/** Página do fornecedor (H118): as compras dele e o custo de cada insumo, para negociar. */
export default function FornecedorShow({
    fornecedor,
    compras,
    custos,
}: {
    fornecedor: Fornecedor;
    compras: Compra[];
    custos: CustoDoInsumo[];
}) {
    return (
        <>
            <Head title={fornecedor.nome} />
            <CabecalhoPagina
                titulo={fornecedor.nome}
                apoio={[fornecedor.documento && documento(fornecedor.documento), fornecedor.contato]
                    .filter(Boolean)
                    .join(' · ')}
                acao={
                    <Link href="/fornecedores" className="font-semibold underline">
                        Todos os fornecedores
                    </Link>
                }
            />
            <div className="grid grid-cols-1 gap-8 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <section aria-labelledby="compras-do-fornecedor" className="flex flex-col gap-3">
                    <h2 id="compras-do-fornecedor" className="placa text-secao">
                        Compras
                    </h2>
                    {compras.length === 0 ? (
                        <Vazio titulo="Nenhuma compra deste fornecedor ainda." />
                    ) : (
                        <ListaDeCompras compras={compras} />
                    )}
                </section>
                <section aria-labelledby="custo-por-insumo" className="flex flex-col gap-3">
                    <h2 id="custo-por-insumo" className="placa text-secao">
                        Custo por insumo
                    </h2>
                    {custos.length === 0 ? (
                        <p className="text-chapa-suave">Aparece depois da primeira compra.</p>
                    ) : (
                        <table className="w-full bg-papel">
                            <thead>
                                <tr className="border-b border-linha text-left text-apoio text-chapa-suave">
                                    <th className="px-3 py-2 font-semibold">Insumo</th>
                                    <th className="px-3 py-2 text-right font-semibold">Último custo</th>
                                    <th className="px-3 py-2 font-semibold">Contra a anterior</th>
                                </tr>
                            </thead>
                            <tbody>
                                {custos.map((custo) => (
                                    <tr key={custo.insumo} className="border-b border-linha">
                                        <th scope="row" className="px-3 py-2 text-left font-semibold">
                                            {custo.insumo}
                                        </th>
                                        <td className="numeros px-3 py-2 text-right">
                                            {reais(custo.ultimo_centavos)}/{custo.unidade}
                                            <span className="block text-apoio text-chapa-suave">
                                                {data(custo.ultima_em)}
                                            </span>
                                        </td>
                                        <td className="px-3 py-2">
                                            <Variacao custo={custo} />
                                        </td>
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

FornecedorShow.layout = naRetaguarda;
