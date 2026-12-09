import { Head, router } from '@inertiajs/react';
import { useState } from 'react';

import type { Catalogo, Produto } from '@/catalogo';
import { EntregaDoPedido, type EscolhaDeEntrega, type RegraDeEntrega } from '@/components/entrega-do-pedido';
import { gruposDe, PainelDeOpcoes, type Escolha, type ItemMontado } from '@/components/painel-de-opcoes';
import { Aviso, Botao, Comanda, Vazio } from '@/components/ui';
import { dinheiro, reais } from '@/formatos';

interface Props {
    loja: string;
    catalogo: Catalogo;
    entrega: RegraDeEntrega;
}

interface ItemDoPedido {
    chave: number;
    produto_id: number;
    nome: string;
    preco_centavos: number;
    quantidade: number;
    escolhas: Escolha[];
    observacao: string;
    inclui: string[];
}

let proximaChave = 1;

/** Cardápio digital no celular do cliente, sem login (H64, H65, docs/design.md 6.4). */
export default function Cardapio({ loja, catalogo, entrega }: Props) {
    const { categorias, produtos } = catalogo;
    const [itens, setItens] = useState<ItemDoPedido[]>([]);
    const [montando, setMontando] = useState<Produto | null>(null);
    const [vendoPedido, setVendoPedido] = useState(false);
    const [enviando, setEnviando] = useState(false);
    const [erro, setErro] = useState<string | null>(null);
    const [escolha, setEscolha] = useState<EscolhaDeEntrega | null>(null);
    const taxa = escolha?.taxa_centavos ?? 0;
    const podeConfirmar = itens.length > 0 && escolha !== null && escolha.taxa_centavos !== null;
    const quantidade = itens.reduce((soma, item) => soma + item.quantidade, 0);
    const total = itens.reduce((soma, item) => soma + item.preco_centavos * item.quantidade, 0);

    const adicionar = (montado: ItemMontado) => {
        setItens((atuais) => [
            ...atuais,
            {
                chave: proximaChave++,
                produto_id: montado.produto.id,
                nome: montado.produto.nome,
                preco_centavos: montado.preco_centavos,
                quantidade: 1,
                escolhas: montado.escolhas,
                observacao: montado.observacao,
                inclui: montado.inclui,
            },
        ]);
        setMontando(null);
    };

    const escolher = (produto: Produto) => {
        if (produto.combo || gruposDe(catalogo, produto).length > 0) setMontando(produto);
        else
            adicionar({
                produto,
                escolhas: [],
                observacao: '',
                inclui: [],
                preco_centavos: produto.preco_centavos,
            });
    };

    const mudarQuantidade = (chave: number, diferenca: number) =>
        setItens((atuais) =>
            atuais
                .map((item) => (item.chave === chave ? { ...item, quantidade: item.quantidade + diferenca } : item))
                .filter((item) => item.quantidade > 0),
        );

    const confirmar = () =>
        router.post(
            `${window.location.pathname}/pedidos`,
            {
                catalogo_versao: catalogo.versao,
                total_centavos: total,
                itens: itens.map((item) => ({
                    produto_id: item.produto_id,
                    quantidade: item.quantidade,
                    preco_centavos: item.preco_centavos,
                    observacao: item.observacao || null,
                    opcoes: item.escolhas.map((escolha) => escolha.opcao_id),
                })),
                tipo_de_entrega: escolha?.tipo_de_entrega,
                endereco: escolha?.endereco,
                latitude: escolha?.latitude,
                longitude: escolha?.longitude,
                taxa_centavos: taxa,
                origem: new URLSearchParams(window.location.search).get('origem'),
            },
            {
                onStart: () => {
                    setEnviando(true);
                    setErro(null);
                },
                onFinish: () => setEnviando(false),
                onError: (erros) => {
                    setErro(Object.values(erros)[0] ?? 'Não foi possível enviar o pedido.');
                    router.reload({ only: ['catalogo'] });
                },
            },
        );

    if (montando) {
        return (
            <div className="mx-auto flex min-h-dvh max-w-xl flex-col bg-papel px-4 py-4">
                <Head title={`${montando.nome} — ${loja}`} />
                <PainelDeOpcoes
                    catalogo={catalogo}
                    produto={montando}
                    aoAdicionar={adicionar}
                    aoVoltar={() => setMontando(null)}
                />
            </div>
        );
    }

    if (vendoPedido) {
        return (
            <div className="mx-auto flex min-h-dvh max-w-xl flex-col gap-4 bg-papel px-4 py-4">
                <Head title={`Seu pedido — ${loja}`} />
                <Comanda
                    numero="Seu pedido"
                    rotulo="Seu pedido"
                    cabecalho={<p className="text-chapa-suave">{loja}</p>}
                    rodape={
                        <>
                            {taxa > 0 && (
                                <p className="flex justify-between">
                                    <span>Taxa de entrega</span>
                                    <span className="numeros">{dinheiro(taxa)}</span>
                                </p>
                            )}
                            <p className="flex justify-between text-lg font-bold">
                                <span>Total</span>
                                <span className="numeros">{reais(total + taxa)}</span>
                            </p>
                        </>
                    }
                >
                    {itens.length === 0 && <p>Nenhum item no pedido.</p>}
                    {itens.map((item) => (
                        <div key={item.chave} className="flex flex-col gap-1">
                            <p className="flex justify-between gap-3 font-semibold">
                                <span>{item.nome}</span>
                                <span className="numeros">{dinheiro(item.preco_centavos * item.quantidade)}</span>
                            </p>
                            {[...item.inclui, ...item.escolhas.map((escolha) => escolha.nome)].map((linha) => (
                                <p key={linha} className="text-sm text-chapa-suave">
                                    {linha}
                                </p>
                            ))}
                            {item.observacao && <p className="text-sm italic">{item.observacao}</p>}
                            <div className="flex items-center gap-3">
                                <Botao
                                    aria-label={`Tirar um ${item.nome}`}
                                    onClick={() => mudarQuantidade(item.chave, -1)}
                                >
                                    −
                                </Botao>
                                <span className="numeros" aria-live="polite">
                                    {item.quantidade}
                                </span>
                                <Botao
                                    aria-label={`Mais um ${item.nome}`}
                                    onClick={() => mudarQuantidade(item.chave, 1)}
                                >
                                    +
                                </Botao>
                            </div>
                        </div>
                    ))}
                </Comanda>
                <EntregaDoPedido regra={entrega} aoMudar={setEscolha} />
                {erro && (
                    <Aviso tom="erro">
                        <p>{erro}</p>
                    </Aviso>
                )}
                <div className="flex flex-wrap gap-3">
                    <Botao onClick={() => setVendoPedido(false)}>Continuar escolhendo</Botao>
                    <Botao
                        variante="principal"
                        className="flex-1"
                        disabled={!podeConfirmar || enviando}
                        onClick={confirmar}
                    >
                        {enviando ? 'Enviando…' : `Confirmar pedido ${reais(total + taxa)}`}
                    </Botao>
                </div>
            </div>
        );
    }

    return (
        <div className="mx-auto flex min-h-dvh max-w-xl flex-col bg-papel">
            <Head title={`Cardápio — ${loja}`} />
            <header className="border-b border-linha px-4 py-4">
                <h1 className="placa text-2xl">{loja}</h1>
            </header>
            {categorias.length > 0 && (
                <nav
                    aria-label="Categorias"
                    className="sticky top-0 z-10 flex gap-4 overflow-x-auto border-b border-linha bg-papel px-4 py-3"
                >
                    {categorias.map((categoria) => (
                        <a
                            key={categoria.id}
                            href={`#categoria-${categoria.id}`}
                            className="shrink-0 font-semibold whitespace-nowrap"
                        >
                            {categoria.nome}
                        </a>
                    ))}
                </nav>
            )}
            <main id="conteudo" className="flex flex-1 flex-col px-4 pb-24">
                {categorias.length === 0 && <Vazio titulo="Nenhum produto disponível agora." />}
                {categorias.map((categoria) => (
                    <section
                        key={categoria.id}
                        id={`categoria-${categoria.id}`}
                        aria-labelledby={`titulo-${categoria.id}`}
                        className="scroll-mt-14 pt-6"
                    >
                        <h2 id={`titulo-${categoria.id}`} className="text-lg font-bold">
                            {categoria.nome}
                        </h2>
                        <ul className="divide-y divide-linha">
                            {produtos
                                .filter((produto) => produto.categoria_id === categoria.id)
                                .map((produto) => (
                                    <li key={produto.id} className="flex items-center justify-between gap-4 py-3">
                                        <span className="flex flex-col">
                                            <span className="font-semibold">{produto.nome}</span>
                                            <span className="numeros">{dinheiro(produto.preco_centavos)}</span>
                                        </span>
                                        <Botao
                                            aria-label={`Adicionar ${produto.nome}`}
                                            onClick={() => escolher(produto)}
                                        >
                                            Adicionar
                                        </Botao>
                                    </li>
                                ))}
                        </ul>
                    </section>
                ))}
            </main>
            {quantidade > 0 && (
                <div className="fixed inset-x-0 bottom-0 z-20 mx-auto flex max-w-xl items-center justify-between gap-3 bg-mostarda px-4 py-3 text-sobre-mostarda">
                    <span className="numeros font-semibold">
                        {quantidade} {quantidade === 1 ? 'item' : 'itens'} · {dinheiro(total)}
                    </span>
                    <Botao onClick={() => setVendoPedido(true)}>Ver pedido</Botao>
                </div>
            )}
        </div>
    );
}
