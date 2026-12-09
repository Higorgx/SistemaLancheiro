import { Head } from '@inertiajs/react';

import { Vazio } from '@/components/ui';
import { dinheiro } from '@/formatos';

interface Categoria {
    id: number;
    nome: string;
}

interface Produto {
    id: number;
    categoria_id: number;
    nome: string;
    preco_centavos: number;
}

interface Props {
    loja: string;
    catalogo: { categorias: Categoria[]; produtos: Produto[] };
}

/** Cardápio digital no celular do cliente, sem login (H64, docs/design.md 6.4). */
export default function Cardapio({ loja, catalogo }: Props) {
    const { categorias, produtos } = catalogo;
    return (
        <div className="mx-auto flex min-h-dvh max-w-xl flex-col bg-papel">
            <Head title={`Cardápio — ${loja}`} />
            <header className="border-b border-linha px-4 py-4">
                <h1 className="placa text-2xl">{loja}</h1>
            </header>
            {categorias.length > 0 && (
                <nav aria-label="Categorias" className="sticky top-0 z-10 flex gap-4 overflow-x-auto border-b border-linha bg-papel px-4 py-3">
                    {categorias.map((categoria) => (
                        <a key={categoria.id} href={`#categoria-${categoria.id}`} className="shrink-0 font-semibold whitespace-nowrap">
                            {categoria.nome}
                        </a>
                    ))}
                </nav>
            )}
            <main id="conteudo" className="flex flex-1 flex-col px-4 pb-8">
                {categorias.length === 0 && <Vazio titulo="Nenhum produto disponível agora." />}
                {categorias.map((categoria) => (
                    <section key={categoria.id} id={`categoria-${categoria.id}`} aria-labelledby={`titulo-${categoria.id}`} className="scroll-mt-14 pt-6">
                        <h2 id={`titulo-${categoria.id}`} className="text-lg font-bold">
                            {categoria.nome}
                        </h2>
                        <ul className="divide-y divide-linha">
                            {produtos
                                .filter((produto) => produto.categoria_id === categoria.id)
                                .map((produto) => (
                                    <li key={produto.id} className="flex items-center justify-between gap-4 py-3">
                                        <span className="font-semibold">{produto.nome}</span>
                                        <span className="numeros">{dinheiro(produto.preco_centavos)}</span>
                                    </li>
                                ))}
                        </ul>
                    </section>
                ))}
            </main>
        </div>
    );
}
