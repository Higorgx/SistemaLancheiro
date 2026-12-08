import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Aviso, Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { quantidade, quantidadeNoCampo } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';
import { quando, type Inventario } from '@/pages/Inventarios/Index';

interface Item {
    id: number;
    insumo: string;
    unidade: string;
    saldo_milesimos: number;
    contado_milesimos: number | null;
    diferenca_milesimos: number | null;
}

/** Quantidade digitada em milésimos, para a prévia da diferença; inválida fica de fora. */
function milesimos(texto: string): number | null {
    const limpo = texto.trim().replace(',', '.');
    if (!/^\d+(\.\d{1,3})?$/.test(limpo)) return null;
    return Math.round(Number(limpo) * 1000);
}

function comSinal(milesimos: number, unidade: string): string {
    return `${milesimos > 0 ? '+' : ''}${quantidade(milesimos, unidade)}`;
}

function Contagem({ inventario, itens }: { inventario: Inventario; itens: Item[] }) {
    const formulario = useForm({
        itens: itens.map((item) => ({
            item_id: item.id,
            contado: item.contado_milesimos === null ? '' : quantidadeNoCampo(item.contado_milesimos),
        })),
    });
    const erros = formulario.errors as Record<string, string>;
    const salvar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.put(`/inventarios/${inventario.id}`, { preserveScroll: true });
    };
    const concluir = () => router.post(`/inventarios/${inventario.id}/conclusao`, {}, { preserveScroll: true });

    return (
        <form onSubmit={salvar} aria-label="Contagem" className="flex flex-col gap-4">
            <FocoNoPrimeiroErro erros={erros} />
            {(erros.itens || erros.inventario) && <Aviso tom="erro">{erros.itens ?? erros.inventario}</Aviso>}
            <ul className="flex flex-col bg-papel">
                {itens.map((item, indice) => {
                    const contado = milesimos(formulario.data.itens[indice]?.contado ?? '');
                    return (
                        <li
                            key={item.id}
                            className="flex flex-wrap items-end justify-between gap-3 border-b border-linha px-4 py-3 last:border-b-0"
                        >
                            <div className="flex min-w-40 flex-1 flex-col">
                                <span className="font-semibold">{item.insumo}</span>
                                <span className="numeros text-apoio text-chapa-suave">
                                    {`No sistema: ${quantidade(item.saldo_milesimos, item.unidade)}`}
                                    {contado !== null &&
                                        `. Diferença: ${comSinal(contado - item.saldo_milesimos, item.unidade)}`}
                                </span>
                            </div>
                            <Campo
                                rotulo={`Contado de ${item.insumo} (${item.unidade})`}
                                className="w-44"
                                inputMode="decimal"
                                autoComplete="off"
                                value={formulario.data.itens[indice]?.contado ?? ''}
                                onChange={(evento) =>
                                    formulario.setData(
                                        'itens',
                                        formulario.data.itens.map((outro, posicao) =>
                                            posicao === indice ? { ...outro, contado: evento.target.value } : outro,
                                        ),
                                    )
                                }
                            />
                        </li>
                    );
                })}
            </ul>
            <p className="text-apoio text-chapa-suave">Insumo sem contagem não muda ao concluir.</p>
            <div className="flex flex-wrap gap-3">
                <Botao type="submit" disabled={formulario.processing}>
                    Salvar contagem
                </Botao>
                <Botao
                    variante="principal"
                    disabled={formulario.isDirty || formulario.processing}
                    title={formulario.isDirty ? 'Salve a contagem antes de concluir.' : undefined}
                    onClick={concluir}
                >
                    Concluir inventário
                </Botao>
            </div>
            {formulario.isDirty && <p className="text-apoio text-chapa-suave">Salve a contagem antes de concluir.</p>}
        </form>
    );
}

export default function MostrarInventario({
    inventario,
    itens,
    pode_editar: podeEditar,
}: {
    inventario: Inventario;
    itens: Item[];
    pode_editar: boolean;
}) {
    const concluido = inventario.concluido_em !== null;
    return (
        <>
            <Head title={`Inventário ${inventario.id}`} />
            <CabecalhoPagina
                titulo={`Inventário ${inventario.id}`}
                apoio={
                    inventario.concluido_em && inventario.concluido_por
                        ? `Concluído em ${quando(inventario.concluido_em)} por ${inventario.concluido_por}.`
                        : `Aberto em ${quando(inventario.aberto_em)} por ${inventario.usuario}.`
                }
            />
            <p>
                <Link href="/inventarios" className="underline underline-offset-4">
                    Voltar para Inventário
                </Link>
            </p>
            <section aria-labelledby="itens-do-inventario" className="flex max-w-3xl flex-col gap-3">
                <h2 id="itens-do-inventario" className="placa text-secao">
                    {concluido ? 'Diferenças' : 'Contagem'}
                </h2>
                {itens.length === 0 ? (
                    <Vazio titulo="Nenhum insumo neste inventário.">Cadastre os insumos antes de contar.</Vazio>
                ) : concluido || !podeEditar ? (
                    <ul className="flex flex-col bg-papel">
                        {itens.map((item) => (
                            <li
                                key={item.id}
                                className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 border-b border-linha px-4 py-3 last:border-b-0"
                            >
                                <span className="font-semibold">{item.insumo}</span>
                                <span className="numeros text-apoio">
                                    {item.contado_milesimos === null
                                        ? 'Não contado'
                                        : item.diferenca_milesimos === null
                                          ? `Contado ${quantidade(item.contado_milesimos, item.unidade)}`
                                          : `Sistema ${quantidade(item.saldo_milesimos, item.unidade)}, contado ${quantidade(item.contado_milesimos, item.unidade)}, diferença ${comSinal(item.diferenca_milesimos, item.unidade)}`}
                                </span>
                            </li>
                        ))}
                    </ul>
                ) : (
                    <Contagem inventario={inventario} itens={itens} />
                )}
            </section>
        </>
    );
}

MostrarInventario.layout = naRetaguarda;
