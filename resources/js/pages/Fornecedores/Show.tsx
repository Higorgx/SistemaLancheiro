import { Head, Link } from '@inertiajs/react';

import { CabecalhoPagina, Vazio } from '@/components/ui';
import { data, dia, documento, reais } from '@/formatos';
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
interface ContaEmAberto {
    id: number;
    origem: string;
    vencimento: string;
    saldo_centavos: number;
}

/** O que a loja deve a este fornecedor (H148), com link para cada conta. */
function ContasEmAberto({ contas }: { contas: ContaEmAberto[] }) {
    const total = contas.reduce((soma, conta) => soma + conta.saldo_centavos, 0);
    return (
        <section aria-labelledby="contas-do-fornecedor" className="flex flex-col gap-3">
            <h2 id="contas-do-fornecedor" className="placa text-secao">
                Contas em aberto
            </h2>
            {contas.length === 0 ? (
                <Vazio titulo="Nada a pagar a este fornecedor." />
            ) : (
                <>
                    <p className="text-produto">
                        Total devido: <span className="numeros font-bold">{reais(total)}</span>
                    </p>
                    <ul className="flex flex-col bg-papel">
                        {contas.map((conta) => (
                            <li
                                key={conta.id}
                                className="flex flex-wrap justify-between gap-x-4 border-b border-linha px-4 py-3 last:border-b-0"
                            >
                                <Link href={`/contas#conta-${conta.id}`} className="font-semibold underline">
                                    {conta.origem}
                                </Link>
                                <span className="flex gap-x-4">
                                    <span className="numeros">Vence {dia(conta.vencimento)}</span>
                                    <span className="numeros font-semibold">{reais(conta.saldo_centavos)}</span>
                                </span>
                            </li>
                        ))}
                    </ul>
                </>
            )}
        </section>
    );
}

export default function FornecedorShow({
    fornecedor,
    compras,
    custos,
    contas,
}: {
    fornecedor: Fornecedor;
    compras: Compra[];
    custos: CustoDoInsumo[];
    /** Só para quem vê o financeiro. */
    contas: ContaEmAberto[] | null;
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
                {contas && <ContasEmAberto contas={contas} />}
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
