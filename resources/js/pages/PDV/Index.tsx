import { Head, usePage } from '@inertiajs/react';
import { Search, X } from 'lucide-react';
import { useId, useMemo, useState } from 'react';

import { semAcento, useCatalogo, type Catalogo, type Produto } from '@/catalogo';
import { useTelaLarga } from '@/components/navegacao';
import { Botao, Carregando, Comanda, NumeroAnimado, Selo, Vazio } from '@/components/ui';
import { reais } from '@/formatos';
import { naOperacao } from '@/layouts/Operacao';

interface ItemDoPedido {
    produto_id: number;
    nome: string;
    preco_centavos: number;
    quantidade: number;
}

/** Produtos na ordem das categorias; a busca procura em todas, a categoria escolhida filtra a grade. */
function vitrine(catalogo: Catalogo, categoria: number | null, busca: string): Produto[] {
    const ordem = new Map(catalogo.categorias.map((cat) => [cat.id, cat.ordem]));
    const termo = semAcento(busca.trim());
    return catalogo.produtos
        .filter((produto) =>
            termo ? semAcento(produto.nome).includes(termo) : categoria === null || produto.categoria_id === categoria,
        )
        .sort(
            (a, b) =>
                (ordem.get(a.categoria_id) ?? 0) - (ordem.get(b.categoria_id) ?? 0) || a.nome.localeCompare(b.nome),
        );
}

function BotaoDoProduto({ produto, aoTocar }: { produto: Produto; aoTocar: () => void }) {
    return (
        <button
            type="button"
            onClick={aoTocar}
            disabled={!produto.disponivel}
            className="flex min-h-24 w-full flex-col items-start justify-between gap-2 rounded-ui border-2 border-linha bg-papel p-3 text-left transition-[border-color] duration-(--duracao-toque) ease-toque hover:border-chapa focus-visible:border-azulejo disabled:cursor-not-allowed disabled:opacity-60 disabled:hover:border-linha"
        >
            <span className="text-produto font-semibold">{produto.nome}</span>
            <span className="flex w-full flex-wrap items-center justify-between gap-2">
                <span className="numeros font-semibold">{reais(produto.preco_centavos)}</span>
                {!produto.disponivel && <Selo estado="bloqueada">Indisponível</Selo>}
            </span>
        </button>
    );
}

export default function PDV() {
    const busca = useId();
    const larga = useTelaLarga();
    const { props } = usePage();
    const catalogo = useCatalogo(props.auth.loja?.id);
    const [termo, setTermo] = useState('');
    const [categoria, setCategoria] = useState<number | null>(null);
    const [itens, setItens] = useState<ItemDoPedido[]>([]);
    const total = itens.reduce((soma, item) => soma + item.preco_centavos * item.quantidade, 0);

    const produtos = useMemo(() => (catalogo ? vitrine(catalogo, categoria, termo) : []), [catalogo, categoria, termo]);
    const categoriasComProduto = useMemo(
        () =>
            catalogo
                ? [...catalogo.categorias]
                      .sort((a, b) => a.ordem - b.ordem)
                      .filter((cat) => catalogo.produtos.some((produto) => produto.categoria_id === cat.id))
                : [],
        [catalogo],
    );

    function adicionar(produto: Produto) {
        // ponytail: produto com grupo de opções abre o painel lateral na H32; até lá não entra.
        if (catalogo?.grupos.some((grupo) => grupo.produto_id === produto.id)) return;
        setItens((atuais) => {
            const igual = atuais.find((item) => item.produto_id === produto.id);
            return igual
                ? atuais.map((item) => (item === igual ? { ...item, quantidade: item.quantidade + 1 } : item))
                : [
                      ...atuais,
                      {
                          produto_id: produto.id,
                          nome: produto.nome,
                          preco_centavos: produto.preco_centavos,
                          quantidade: 1,
                      },
                  ];
        });
    }

    return (
        <>
            <Head title="PDV" />
            <div className="grid flex-1 grid-cols-1 gap-6 p-4 md:p-6 lg:grid-cols-[1fr_24rem]">
                <section aria-label="Produtos" className="flex flex-col gap-4">
                    <div className="flex flex-col gap-1">
                        <label htmlFor={busca} className="font-semibold">
                            Buscar produto ou código
                        </label>
                        <div className="relative">
                            <Search
                                aria-hidden
                                className="pointer-events-none absolute top-1/2 left-3 size-5 -translate-y-1/2 text-chapa-suave"
                            />
                            <input
                                id={busca}
                                type="search"
                                name="busca"
                                autoComplete="off"
                                spellCheck={false}
                                // No caixa (tela larga, com teclado) o operador digita o código assim que a
                                // tela abre. No celular, não: o teclado virtual cobriria a tela.
                                // eslint-disable-next-line jsx-a11y/no-autofocus
                                autoFocus={larga}
                                placeholder="Nome ou código…"
                                value={termo}
                                onChange={(evento) => setTermo(evento.target.value)}
                                className="min-h-14 w-full rounded-ui border-2 border-chapa-suave bg-papel pr-3 pl-11 text-produto text-chapa transition-[border-color] duration-(--duracao-toque) ease-toque placeholder:text-chapa-suave hover:border-chapa focus-visible:border-azulejo"
                            />
                        </div>
                    </div>
                    {catalogo === null ? (
                        <Carregando texto="Carregando o cardápio" />
                    ) : catalogo.produtos.length === 0 ? (
                        <Vazio titulo="Nenhum produto cadastrado.">
                            Os produtos aparecem aqui em botões grandes, separados por categoria, assim que forem
                            cadastrados.
                        </Vazio>
                    ) : (
                        <>
                            <div role="group" aria-label="Categorias" className="flex flex-wrap gap-2">
                                {[{ id: null, nome: 'Todos' }, ...categoriasComProduto].map((cat) => (
                                    <Botao
                                        key={cat.id ?? 'todos'}
                                        aria-pressed={categoria === cat.id && !termo}
                                        className="aria-pressed:bg-chapa aria-pressed:text-papel"
                                        onClick={() => {
                                            setCategoria(cat.id);
                                            setTermo('');
                                        }}
                                    >
                                        {cat.nome}
                                    </Botao>
                                ))}
                            </div>
                            {produtos.length === 0 ? (
                                <Vazio titulo="Nenhum produto encontrado.">Confira o nome ou limpe a busca.</Vazio>
                            ) : (
                                <ul
                                    aria-label="Produtos"
                                    className="grid grid-cols-2 gap-3 sm:grid-cols-3 xl:grid-cols-4"
                                >
                                    {produtos.map((produto) => (
                                        <li key={produto.id} className="flex">
                                            <BotaoDoProduto produto={produto} aoTocar={() => adicionar(produto)} />
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </>
                    )}
                </section>
                <Comanda
                    numero="Pedido"
                    rotulo="Pedido em aberto"
                    rodape={
                        <p className="placa flex items-baseline justify-between text-preco">
                            <span>Total</span>
                            <span className="text-placa">
                                <NumeroAnimado valor={total} formato="dinheiro" />
                            </span>
                        </p>
                    }
                >
                    {itens.length === 0 ? (
                        <p className="text-chapa-suave">Nenhum item no pedido.</p>
                    ) : (
                        <ul aria-label="Itens do pedido" className="flex flex-col gap-2">
                            {itens.map((item) => (
                                <li key={item.produto_id} className="flex items-baseline gap-2">
                                    <span className="numeros w-6 font-semibold">{item.quantidade}</span>
                                    <span className="min-w-0 flex-1">{item.nome}</span>
                                    <span className="numeros">{reais(item.preco_centavos * item.quantidade)}</span>
                                    <button
                                        type="button"
                                        aria-label={`Tirar ${item.nome}`}
                                        onClick={() => setItens((atuais) => atuais.filter((outro) => outro !== item))}
                                        className="self-center rounded-ui p-1 text-chapa-suave hover:text-chapa"
                                    >
                                        <X aria-hidden className="size-4" />
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                </Comanda>
            </div>
            <footer className="sticky bottom-0 flex flex-wrap items-center gap-3 border-t border-linha bg-papel px-4 pt-3 pb-[max(0.75rem,env(safe-area-inset-bottom))] md:px-6">
                <Botao atalho="F2" className="min-h-14" disabled>
                    Dinheiro
                </Botao>
                <Botao atalho="F3" className="min-h-14" disabled>
                    Cartão
                </Botao>
                <Botao atalho="F4" className="min-h-14" disabled>
                    Pix
                </Botao>
                <Botao
                    variante="destrutivo"
                    className="min-h-14"
                    disabled={itens.length === 0}
                    onClick={() => setItens([])}
                >
                    Cancelar pedido
                </Botao>
                <Botao variante="principal" atalho="F9" className="min-h-14 md:ml-auto" disabled>
                    Receber {reais(total)}
                </Botao>
            </footer>
        </>
    );
}

PDV.layout = naOperacao;
