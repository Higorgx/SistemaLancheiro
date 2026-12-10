import { Form, Head, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import type { Catalogo, Produto } from '@/catalogo';
import { ContaDaMesa } from '@/components/conta-da-mesa';
import { gruposDe, PainelDeOpcoes, type ItemMontado } from '@/components/painel-de-opcoes';
import { Aviso, Botao, Campo, Comanda } from '@/components/ui';
import { dinheiro, reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

interface ItemLancado {
    id: number;
    venda: string;
    nome: string;
    quantidade: number;
    preco_centavos: number;
    opcoes: { nome: string }[];
    observacao: string | null;
}

export interface ComandaDaMesa {
    id: number;
    pessoa: string | null;
    itens: ItemLancado[];
    /** Itens mais a taxa de serviço. */
    total_centavos: number;
    pago_centavos: number;
    taxa_servico_centavos: number;
    /** O cliente não aceitou a taxa de serviço (H125). */
    sem_taxa_de_servico: boolean;
}

interface Props {
    mesa: { id: number; nome: string };
    comandas: ComandaDaMesa[];
    catalogo: Catalogo;
    taxa_de_servico_percentual: number;
}

const porcento = (valor: number) => `${valor.toLocaleString('pt-BR', { maximumFractionDigits: 2 })}%`;

/** Taxa de serviço da comanda (H125): separada dos itens e recusável pelo cliente. */
function TaxaDeServico({ comanda, percentual }: { comanda: ComandaDaMesa; percentual: number }) {
    const rota = `/comandas/${comanda.id}/recusa-da-taxa`;
    const opcoes = { preserveScroll: true };
    if (comanda.sem_taxa_de_servico) {
        return (
            <p className="flex flex-wrap items-center justify-between gap-2 text-chapa-suave">
                Sem taxa de serviço: o cliente não aceitou.
                <Botao onClick={() => router.delete(rota, opcoes)}>Cobrar a taxa</Botao>
            </p>
        );
    }
    return (
        <div className="flex flex-col gap-2 border-t border-linha pt-2">
            <p className="flex justify-between gap-3">
                <span>Taxa de serviço ({porcento(percentual)}, opcional)</span>
                <span className="numeros">{dinheiro(comanda.taxa_servico_centavos)}</span>
            </p>
            <Botao
                className="self-start"
                aria-label={`O cliente não aceita a taxa de serviço: ${nomeDaComanda(comanda)}`}
                onClick={() => router.post(rota, {}, opcoes)}
            >
                Cliente não aceita a taxa
            </Botao>
        </div>
    );
}

interface AEnviar extends ItemMontado {
    chave: number;
}

let proximaChave = 1;

const nomeDaComanda = (comanda: ComandaDaMesa) => comanda.pessoa ?? 'Mesa';

/** Mesa aberta no celular do garçom (H71, H72): lança itens com opções na comanda da mesa ou da pessoa. */
export default function Mesa({ mesa, comandas, catalogo, taxa_de_servico_percentual: percentual }: Props) {
    const [comandaId, setComandaId] = useState(comandas[0].id);
    const [aEnviar, setAEnviar] = useState<AEnviar[]>([]);
    const [montando, setMontando] = useState<Produto | null>(null);
    const [enviando, setEnviando] = useState(false);
    const erros = usePage().props.errors as Record<string, string>;
    const comanda = comandas.find((outra) => outra.id === comandaId) ?? comandas[0];
    const totalAEnviar = aEnviar.reduce((soma, item) => soma + item.preco_centavos, 0);

    const adicionar = (item: ItemMontado) => {
        setAEnviar((atuais) => [...atuais, { ...item, chave: proximaChave++ }]);
        setMontando(null);
    };
    const escolher = (produto: Produto) => {
        if (produto.combo || gruposDe(catalogo, produto).length > 0) setMontando(produto);
        else adicionar({ produto, escolhas: [], observacao: '', inclui: [], preco_centavos: produto.preco_centavos });
    };
    const enviar = () =>
        router.post(
            `/comandas/${comanda.id}/lancamentos`,
            {
                catalogo_versao: catalogo.versao,
                total_centavos: totalAEnviar,
                itens: aEnviar.map((item) => ({
                    produto_id: item.produto.id,
                    quantidade: 1,
                    preco_centavos: item.preco_centavos,
                    observacao: item.observacao || null,
                    opcoes: item.escolhas.map((escolha) => escolha.opcao_id),
                })),
            },
            {
                preserveScroll: true,
                onStart: () => setEnviando(true),
                onFinish: () => setEnviando(false),
                onSuccess: () => setAEnviar([]),
                onError: () => router.reload({ only: ['catalogo'] }),
            },
        );

    if (montando) {
        return (
            <PainelDeOpcoes
                catalogo={catalogo}
                produto={montando}
                aoAdicionar={adicionar}
                aoVoltar={() => setMontando(null)}
            />
        );
    }

    return (
        <>
            <Head title={`Mesa ${mesa.nome}`} />
            <div className="flex flex-col gap-6">
                <header className="flex flex-wrap items-baseline justify-between gap-3">
                    <h1 className="placa text-placa">Mesa {mesa.nome}</h1>
                    <Link href="/mesas" className="underline underline-offset-4">
                        Voltar ao mapa
                    </Link>
                </header>

                <fieldset className="flex flex-wrap gap-x-4 gap-y-1">
                    <legend className="mb-1 font-semibold">Lançar na comanda</legend>
                    {comandas.map((outra) => (
                        <label key={outra.id} className="flex min-h-11 items-center gap-2">
                            <input
                                type="radio"
                                name="comanda"
                                checked={outra.id === comanda.id}
                                onChange={() => setComandaId(outra.id)}
                            />
                            {nomeDaComanda(outra)}
                        </label>
                    ))}
                </fieldset>

                <section aria-labelledby="cardapio" className="flex flex-col gap-2">
                    <h2 id="cardapio" className="placa text-secao">
                        Cardápio
                    </h2>
                    {catalogo.categorias.map((categoria) => (
                        <div key={categoria.id} className="flex flex-col">
                            <h3 className="font-bold">{categoria.nome}</h3>
                            <ul aria-label={categoria.nome} className="divide-y divide-linha">
                                {catalogo.produtos
                                    .filter((produto) => produto.categoria_id === categoria.id)
                                    .map((produto) => (
                                        <li key={produto.id} className="flex items-center justify-between gap-3 py-2">
                                            <span>
                                                {produto.nome}{' '}
                                                <span className="numeros text-chapa-suave">
                                                    {dinheiro(produto.preco_centavos)}
                                                </span>
                                            </span>
                                            <Botao
                                                aria-label={`Lançar ${produto.nome}`}
                                                onClick={() => escolher(produto)}
                                            >
                                                Lançar
                                            </Botao>
                                        </li>
                                    ))}
                            </ul>
                        </div>
                    ))}
                </section>

                {aEnviar.length > 0 && (
                    <section
                        aria-label="A enviar"
                        className="flex flex-col gap-2 rounded-ui border-[1.5px] border-mostarda p-4"
                    >
                        <h2 className="font-bold">A enviar para {nomeDaComanda(comanda)}</h2>
                        <ul>
                            {aEnviar.map((item) => (
                                <li key={item.chave} className="flex justify-between gap-3">
                                    <span>
                                        {item.produto.nome}
                                        {item.escolhas.length > 0 && (
                                            <span className="text-chapa-suave">
                                                {' '}
                                                ({item.escolhas.map((escolha) => escolha.nome).join(', ')})
                                            </span>
                                        )}
                                    </span>
                                    <Botao
                                        aria-label={`Tirar ${item.produto.nome}`}
                                        onClick={() => setAEnviar((atuais) => atuais.filter((outro) => outro !== item))}
                                    >
                                        Tirar
                                    </Botao>
                                </li>
                            ))}
                        </ul>
                        {erros.itens && (
                            <Aviso tom="erro">
                                <p>{erros.itens}</p>
                            </Aviso>
                        )}
                        <Botao variante="principal" disabled={enviando} onClick={enviar}>
                            Enviar à cozinha {reais(totalAEnviar)}
                        </Botao>
                    </section>
                )}

                {comandas.map((outra) => (
                    <Comanda
                        key={outra.id}
                        numero={nomeDaComanda(outra)}
                        rotulo={`Comanda ${nomeDaComanda(outra)}`}
                        rodape={
                            <p className="numeros flex justify-between font-bold">
                                <span>Falta pagar</span>
                                <span>{reais(outra.total_centavos - outra.pago_centavos)}</span>
                            </p>
                        }
                    >
                        {outra.itens.length === 0 && <p className="text-chapa-suave">Nada lançado ainda.</p>}
                        {outra.itens.map((item) => (
                            <p key={item.id} className="flex justify-between gap-3">
                                <span>
                                    {item.quantidade} {item.nome}
                                    {item.opcoes.length > 0 && (
                                        <span className="text-chapa-suave">
                                            {' '}
                                            ({item.opcoes.map((opcao) => opcao.nome).join(', ')})
                                        </span>
                                    )}
                                </span>
                                <span className="numeros">{dinheiro(item.preco_centavos * item.quantidade)}</span>
                            </p>
                        ))}
                        {(percentual > 0 || outra.taxa_servico_centavos > 0 || outra.sem_taxa_de_servico) &&
                            outra.itens.length > 0 && <TaxaDeServico comanda={outra} percentual={percentual} />}
                    </Comanda>
                ))}

                {erros.comanda && (
                    <Aviso tom="erro">
                        <p>{erros.comanda}</p>
                    </Aviso>
                )}
                <ContaDaMesa mesa={mesa.id} comandas={comandas} erro={erros.valor_centavos} />

                <Botao
                    className="self-start"
                    onClick={() => router.post(`/mesas/${mesa.id}/pre-conta`, {}, { preserveScroll: true })}
                >
                    Imprimir pré-conta
                </Botao>
                {comandas.every((outra) => outra.total_centavos === outra.pago_centavos) && (
                    <Botao className="self-start" onClick={() => router.post(`/mesas/${mesa.id}/liberacao`)}>
                        Liberar mesa
                    </Botao>
                )}

                <Form
                    action={`/mesas/${mesa.id}/comandas`}
                    method="post"
                    options={{ preserveScroll: true }}
                    resetOnSuccess
                    className="flex max-w-sm flex-col gap-3"
                >
                    {({ errors, processing }) => (
                        <>
                            <Campo
                                rotulo="Comanda separada para"
                                name="pessoa"
                                ajuda="Nome de quem está na mesa."
                                erro={errors.pessoa}
                            />
                            <Botao type="submit" className="self-start" disabled={processing}>
                                Separar comanda
                            </Botao>
                        </>
                    )}
                </Form>
            </div>
        </>
    );
}

Mesa.layout = naRetaguarda;
