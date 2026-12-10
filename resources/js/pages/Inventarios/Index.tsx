import { Head, Link, router } from '@inertiajs/react';

import { Botao, CabecalhoPagina, classesDeBotao, Vazio } from '@/components/ui';
import { data, hora } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

export interface Inventario {
    id: number;
    usuario: string;
    aberto_em: string;
    concluido_por: string | null;
    concluido_em: string | null;
    contados: number;
    itens: number;
}

export function quando(momento: string): string {
    return `${data(momento)} às ${hora(momento)}`;
}

export default function Inventarios({
    inventarios,
    pode_editar: podeEditar,
    tem_insumos: temInsumos,
}: {
    inventarios: Inventario[];
    pode_editar: boolean;
    tem_insumos: boolean;
}) {
    const aberto = inventarios.find((inventario) => !inventario.concluido_em);
    return (
        <>
            <Head title="Inventário" />
            <CabecalhoPagina
                titulo="Inventário"
                apoio="Conte o que há na loja. Ao concluir, a diferença de cada insumo ajusta o saldo."
            />
            {podeEditar && !aberto && !temInsumos && (
                <Vazio
                    titulo="Nenhum insumo para contar."
                    acao={
                        <Link href="/insumos" className={classesDeBotao('principal')}>
                            Cadastrar insumos
                        </Link>
                    }
                >
                    O inventário conta os insumos cadastrados. Cadastre o que a loja usa e volte aqui.
                </Vazio>
            )}
            {podeEditar && !aberto && temInsumos && (
                <Botao variante="principal" className="self-start" onClick={() => router.post('/inventarios')}>
                    Começar inventário
                </Botao>
            )}
            <section aria-labelledby="inventarios" className="flex max-w-3xl flex-col gap-3">
                <h2 id="inventarios" className="placa text-secao">
                    Inventários
                </h2>
                {inventarios.length === 0 ? (
                    <Vazio titulo="Nenhum inventário ainda.">
                        O inventário traz todos os insumos para contar; dá para salvar e continuar depois.
                    </Vazio>
                ) : (
                    <ul className="flex flex-col bg-papel">
                        {inventarios.map((inventario) => (
                            <li
                                key={inventario.id}
                                className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 border-b border-linha px-4 py-3 last:border-b-0"
                            >
                                <Link
                                    href={`/inventarios/${inventario.id}`}
                                    className="font-semibold underline underline-offset-4"
                                >
                                    {`Inventário ${inventario.id}`}
                                </Link>
                                <span className="text-apoio text-chapa-suave">
                                    {inventario.concluido_em && inventario.concluido_por
                                        ? `Concluído em ${quando(inventario.concluido_em)} por ${inventario.concluido_por}`
                                        : `Aberto em ${quando(inventario.aberto_em)}: ${inventario.contados} de ${inventario.itens} contados`}
                                </span>
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </>
    );
}

Inventarios.layout = naRetaguarda;
