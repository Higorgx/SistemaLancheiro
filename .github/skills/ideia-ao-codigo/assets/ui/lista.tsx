// Lista da retaguarda: busca, ordenação por coluna, paginação "1–20 de 134" e vazio com próximo passo.
// Foi a regra de interface mais ignorada no piloto (busca em 3 de 45 telas, ordenação em nenhuma).
//
// A página vem pronta do servidor: o handler devolve o Paginator do Laravel Rust com
// `with_query_string()`, mais o filtro aplicado. Busca, ordem e página moram no endereço, então
// voltar, recarregar e mandar o link mostram a mesma lista. Receita do lado Rust em README.md.

import { Link, router } from '@inertiajs/react';
import { useState, type FormEvent, type ReactNode } from 'react';

import { Botao, Vazio } from '@/components/ui';

/** Campos do JSON do Paginator que a lista usa (pagination.md da versão instalada). */
export interface Pagina<T> {
    data: T[];
    from: number | null;
    to: number | null;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
}

export type Direcao = 'asc' | 'desc';

export interface Filtro {
    busca?: string | null;
    ordem?: string | null;
    direcao?: Direcao | null;
}

export interface Coluna<T> {
    titulo: string;
    celula: (item: T) => ReactNode;
    /** Nome que o servidor aceita em `ordem`. Sem ele, a coluna não ordena. */
    ordem?: string;
    /** Valor numérico: alinhado à direita. */
    numero?: boolean;
}

interface ListaProps<T> {
    /** Nome da lista para leitor de tela: "Clientes". */
    rotulo: string;
    rota: string;
    pagina: Pagina<T>;
    filtro: Filtro;
    colunas: Coluna<T>[];
    chave: (item: T) => string | number;
    /** Rótulo da busca, dizendo por onde busca: "Buscar por nome ou telefone". */
    rotuloDaBusca: string;
    /** Lista sem nenhum registro (não a busca sem resultado): o que falta e o próximo passo. */
    vazio: { titulo: string; texto?: ReactNode; acao?: ReactNode };
}

function visitar(rota: string, filtro: Filtro) {
    const consulta = Object.fromEntries(Object.entries(filtro).filter(([, valor]) => valor));
    router.get(rota, consulta, { preserveScroll: true, preserveState: true, replace: true });
}

export function Lista<T>({ rotulo, rota, pagina, filtro, colunas, chave, rotuloDaBusca, vazio }: ListaProps<T>) {
    const [busca, setBusca] = useState(filtro.busca ?? '');

    const buscar = (evento: FormEvent) => {
        evento.preventDefault();
        visitar(rota, { ...filtro, busca });
    };

    const ordenar = (ordem: string) => {
        const direcao: Direcao = filtro.ordem === ordem && filtro.direcao === 'asc' ? 'desc' : 'asc';
        visitar(rota, { ...filtro, ordem, direcao });
    };

    const ordemDaColuna = (coluna: Coluna<T>) =>
        coluna.ordem && filtro.ordem === coluna.ordem ? (filtro.direcao === 'desc' ? 'descending' : 'ascending') : undefined;

    if (pagina.total === 0 && !filtro.busca) {
        return <Vazio titulo={vazio.titulo} acao={vazio.acao}>{vazio.texto}</Vazio>;
    }

    return (
        <section aria-label={rotulo} className="flex flex-col gap-4">
            <form role="search" onSubmit={buscar} className="flex flex-wrap items-end gap-3">
                <label className="flex min-w-64 flex-1 flex-col gap-1">
                    <span className="font-semibold">{rotuloDaBusca}</span>
                    <input
                        type="search"
                        value={busca}
                        onChange={(evento) => setBusca(evento.target.value)}
                        className="min-h-11 rounded-ui border-[1.5px] border-suave bg-superficie px-3 text-corpo text-texto hover:border-texto"
                    />
                </label>
                <Botao type="submit">Buscar</Botao>
            </form>

            {pagina.total === 0 ? (
                <Vazio
                    titulo={`Nada encontrado para “${filtro.busca}”`}
                    acao={<Botao onClick={() => visitar(rota, { ...filtro, busca: null })}>Limpar busca</Botao>}
                >
                    Confira a grafia ou busque por outro dado.
                </Vazio>
            ) : (
                <>
                    <div className="overflow-x-auto">
                        <table className="w-full border-collapse text-left">
                            <thead>
                                <tr className="border-b-[1.5px] border-texto">
                                    {colunas.map((coluna) => (
                                        <th
                                            key={coluna.titulo}
                                            scope="col"
                                            aria-sort={coluna.ordem ? (ordemDaColuna(coluna) ?? 'none') : undefined}
                                            className={`px-3 py-2 text-apoio font-semibold ${coluna.numero ? 'text-right' : ''}`}
                                        >
                                            {coluna.ordem ? (
                                                <button type="button" onClick={() => ordenar(coluna.ordem!)} className="inline-flex min-h-11 items-center gap-1 underline-offset-4 hover:underline">
                                                    {coluna.titulo}
                                                    <span aria-hidden="true">
                                                        {ordemDaColuna(coluna) === 'ascending' ? '↑' : ordemDaColuna(coluna) === 'descending' ? '↓' : '↕'}
                                                    </span>
                                                </button>
                                            ) : (
                                                coluna.titulo
                                            )}
                                        </th>
                                    ))}
                                </tr>
                            </thead>
                            <tbody>
                                {pagina.data.map((item) => (
                                    <tr key={chave(item)} className="border-b border-linha">
                                        {colunas.map((coluna) => (
                                            <td key={coluna.titulo} className={`px-3 py-3 ${coluna.numero ? 'text-right tabular-nums' : ''}`}>
                                                {coluna.celula(item)}
                                            </td>
                                        ))}
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>

                    <nav aria-label={`Páginas de ${rotulo}`} className="flex flex-wrap items-center justify-between gap-3">
                        <p className="text-suave tabular-nums">
                            {pagina.from}–{pagina.to} de {pagina.total}
                        </p>
                        <div className="flex gap-2">
                            {pagina.prev_page_url && (
                                <Link href={pagina.prev_page_url} preserveScroll className="inline-flex min-h-11 items-center px-3 font-semibold underline underline-offset-4">
                                    Anterior
                                </Link>
                            )}
                            {pagina.next_page_url && (
                                <Link href={pagina.next_page_url} preserveScroll className="inline-flex min-h-11 items-center px-3 font-semibold underline underline-offset-4">
                                    Próxima
                                </Link>
                            )}
                        </div>
                    </nav>
                </>
            )}
        </section>
    );
}
