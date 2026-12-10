import { Head, router, useForm } from '@inertiajs/react';
import { Plus, Trash2 } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { Confirmacao } from '@/components/retorno';
import { Aviso, Botao, CabecalhoPagina, Campo, classesDeBotao, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { dinheiro, quantidadeNoCampo, reais } from '@/formatos';
import { reduzir } from '@/imagem';
import { naRetaguarda } from '@/layouts/Retaguarda';
import { centavos, FormularioDoProduto, type Categoria, type Produto } from '@/pages/Produtos/Index';

interface Opcao {
    id: number;
    nome: string;
    preco_centavos: number;
    produto_id: number | null;
}

interface ItemDoCombo {
    produto_id: number;
    nome: string;
    quantidade: number;
}

/** Produto comum que pode entrar num combo. */
interface ProdutoParaCombo {
    id: number;
    nome: string;
    preco_centavos: number;
}

interface Grupo {
    id: number;
    nome: string;
    minimo: number;
    maximo: number;
    opcoes: Opcao[];
}

interface Props {
    produto: Produto;
    categorias: Categoria[];
    grupos: Grupo[];
    problemas: string[];
    itens: ItemDoCombo[];
    produtos: ProdutoParaCombo[];
    fichas: ItemDaFicha[];
    insumos: InsumoParaFicha[];
    pode_editar_ficha: boolean;
}

interface ItemDaFicha {
    produto_id: number | null;
    opcao_id: number | null;
    insumo_id: number;
    quantidade_milesimos: number;
}

interface InsumoParaFicha {
    id: number;
    nome: string;
    unidade: string;
}

/** De quem é a ficha: o próprio produto ou uma das opções dele. */
type DonoDaFicha = { tipo: 'produto'; id: number; nome: string } | { tipo: 'opcao'; id: number; nome: string };

const CLASSE_SELECT =
    'min-h-11 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa hover:border-chapa focus-visible:border-azulejo';

/** "obrigatório, escolher 1" ou "opcional, até 5" (docs/design.md 6.3). */
function regra(grupo: { minimo: number; maximo: number }) {
    if (grupo.minimo === 0) return `opcional, até ${grupo.maximo}`;
    if (grupo.minimo === grupo.maximo) return `obrigatório, escolher ${grupo.minimo}`;
    return `obrigatório, de ${grupo.minimo} a ${grupo.maximo}`;
}

interface OpcaoNoFormulario {
    id: number | null;
    nome: string;
    preco: string;
    produto_id: number | null;
}

interface FormularioDoGrupoProps {
    produtoId: number;
    grupo?: Grupo;
    aoTerminar: () => void;
    /** Em combo, cada opção é um produto da loja (D-32). */
    produtosDoCombo?: ProdutoParaCombo[];
}

function FormularioDoGrupo({ produtoId, grupo, aoTerminar, produtosDoCombo }: FormularioDoGrupoProps) {
    const formulario = useForm({
        nome: grupo?.nome ?? '',
        minimo: String(grupo?.minimo ?? 0),
        maximo: String(grupo?.maximo ?? 1),
        opcoes: (grupo?.opcoes ?? []).map<OpcaoNoFormulario>((opcao) => ({
            id: opcao.id,
            nome: opcao.nome,
            preco: dinheiro(opcao.preco_centavos),
            produto_id: opcao.produto_id,
        })),
    });
    const erros = formulario.errors as Record<string, string>;
    const opcoes = formulario.data.opcoes;
    const mudarOpcao = (indice: number, mudanca: Partial<OpcaoNoFormulario>) =>
        formulario.setData(
            'opcoes',
            opcoes.map((opcao, outro) => (outro === indice ? { ...opcao, ...mudanca } : opcao)),
        );

    const enviar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({
            nome: dados.nome,
            minimo: Number(dados.minimo),
            maximo: Number(dados.maximo),
            opcoes: dados.opcoes.map((opcao) => ({
                id: opcao.id,
                nome: opcao.nome,
                preco_centavos: opcao.preco.trim() === '' ? 0 : centavos(opcao.preco),
                produto_id: opcao.produto_id,
            })),
        }));
        const opcoesDoEnvio = { preserveScroll: true, onSuccess: aoTerminar };
        if (grupo) formulario.put(`/grupos-de-opcoes/${grupo.id}`, opcoesDoEnvio);
        else formulario.post(`/produtos/${produtoId}/grupos`, opcoesDoEnvio);
    };

    return (
        <form onSubmit={enviar} className="flex flex-col gap-4">
            <FocoNoPrimeiroErro erros={erros} />
            <Campo
                rotulo="Nome do grupo"
                value={formulario.data.nome}
                onChange={(evento) => formulario.setData('nome', evento.target.value)}
                placeholder={produtosDoCombo ? 'Bebida, Acompanhamento…' : 'Ponto da carne, Extras…'}
                maxLength={60}
                autoComplete="off"
                required
                erro={erros.nome}
            />
            <div className="grid grid-cols-2 gap-4">
                <Campo
                    rotulo="Mínimo de escolhas"
                    type="number"
                    inputMode="numeric"
                    min={0}
                    value={formulario.data.minimo}
                    onChange={(evento) => formulario.setData('minimo', evento.target.value)}
                    ajuda="0 deixa o grupo opcional."
                    erro={erros.minimo}
                />
                <Campo
                    rotulo="Máximo de escolhas"
                    type="number"
                    inputMode="numeric"
                    min={1}
                    value={formulario.data.maximo}
                    onChange={(evento) => formulario.setData('maximo', evento.target.value)}
                    erro={erros.maximo}
                />
            </div>
            <fieldset className="flex flex-col gap-3">
                <legend className="mb-1 font-semibold">Opções</legend>
                {opcoes.length === 0 && <p className="text-apoio text-chapa-suave">Nenhuma opção ainda.</p>}
                {opcoes.map((opcao, indice) => (
                    <div key={opcao.id ?? `nova-${indice}`} className="flex flex-wrap items-start gap-3">
                        {produtosDoCombo ? (
                            <label className="flex min-w-40 flex-1 flex-col gap-1">
                                <span className="font-semibold">{`Produto da opção ${indice + 1}`}</span>
                                <select
                                    value={opcao.produto_id ?? ''}
                                    required
                                    onChange={(evento) => {
                                        const escolhido = produtosDoCombo.find(
                                            (produto) => produto.id === Number(evento.target.value),
                                        );
                                        mudarOpcao(indice, {
                                            produto_id: escolhido?.id ?? null,
                                            nome: escolhido?.nome ?? '',
                                        });
                                    }}
                                    className={CLASSE_SELECT}
                                >
                                    <option value="">Escolha…</option>
                                    {produtosDoCombo.map((produto) => (
                                        <option key={produto.id} value={produto.id}>
                                            {produto.nome}
                                        </option>
                                    ))}
                                </select>
                            </label>
                        ) : (
                            <Campo
                                rotulo={`Nome da opção ${indice + 1}`}
                                className="min-w-40 flex-1"
                                value={opcao.nome}
                                onChange={(evento) => mudarOpcao(indice, { nome: evento.target.value })}
                                maxLength={60}
                                autoComplete="off"
                                required
                                erro={erros[`opcoes.${indice}.nome`]}
                            />
                        )}
                        <Campo
                            rotulo={`${produtosDoCombo ? 'Acréscimo' : 'Preço'} da opção ${indice + 1} (R$)`}
                            className="w-36"
                            value={opcao.preco}
                            onChange={(evento) => mudarOpcao(indice, { preco: evento.target.value })}
                            inputMode="decimal"
                            placeholder="0,00"
                            autoComplete="off"
                            ajuda="Vazio ou 0 é grátis."
                            erro={erros[`opcoes.${indice}.preco_centavos`]}
                        />
                        <Botao
                            aria-label={`Tirar a opção ${opcao.nome || indice + 1}`}
                            className="mt-7 size-11 px-0"
                            onClick={() =>
                                formulario.setData(
                                    'opcoes',
                                    opcoes.filter((_, outro) => outro !== indice),
                                )
                            }
                        >
                            <Trash2 aria-hidden className="size-5" />
                        </Botao>
                    </div>
                ))}
                <Botao
                    className="self-start"
                    onClick={() =>
                        formulario.setData('opcoes', [...opcoes, { id: null, nome: '', preco: '', produto_id: null }])
                    }
                >
                    <Plus aria-hidden className="size-5" />
                    Adicionar opção
                </Botao>
                {erros.opcoes && (
                    <p role="alert" className="text-apoio text-ketchup">
                        {erros.opcoes}
                    </p>
                )}
            </fieldset>
            <div className="flex flex-wrap gap-3">
                <Botao type="submit" variante="principal" disabled={formulario.processing}>
                    {formulario.processing ? 'Salvando…' : grupo ? 'Salvar grupo' : 'Criar grupo'}
                </Botao>
                <Botao onClick={aoTerminar}>Cancelar</Botao>
            </div>
        </form>
    );
}

function LinhaDoGrupo({
    produtoId,
    grupo,
    produtosDoCombo,
}: {
    produtoId: number;
    grupo: Grupo;
    produtosDoCombo?: ProdutoParaCombo[];
}) {
    const [editando, setEditando] = useState(false);
    const [excluindo, setExcluindo] = useState(false);

    return (
        <li className="flex flex-col gap-3 border-b border-linha px-4 py-3 last:border-b-0">
            <div className="flex flex-wrap items-center gap-x-4 gap-y-1">
                <span className="font-semibold">{grupo.nome}</span>
                <span className="flex-1 text-apoio text-chapa-suave">{regra(grupo)}</span>
                {!editando && (
                    <>
                        <Botao onClick={() => setEditando(true)}>Editar</Botao>
                        <Botao onClick={() => setExcluindo(true)}>Excluir</Botao>
                    </>
                )}
            </div>
            {editando ? (
                <FormularioDoGrupo
                    produtoId={produtoId}
                    grupo={grupo}
                    produtosDoCombo={produtosDoCombo}
                    aoTerminar={() => setEditando(false)}
                />
            ) : (
                <p className="text-apoio text-chapa-suave">
                    {grupo.opcoes.length === 0
                        ? 'Sem opções.'
                        : grupo.opcoes
                              .map((opcao) =>
                                  opcao.preco_centavos > 0
                                      ? `${opcao.nome} (+${reais(opcao.preco_centavos)})`
                                      : opcao.nome,
                              )
                              .join(', ')}
                </p>
            )}
            <Confirmacao
                aberta={excluindo}
                aoMudar={setExcluindo}
                titulo={`Excluir o grupo ${grupo.nome}?`}
                confirmar="Excluir grupo"
                cancelar="Manter grupo"
                aoConfirmar={() => {
                    setExcluindo(false);
                    router.delete(`/grupos-de-opcoes/${grupo.id}`, { preserveScroll: true });
                }}
            >
                As opções do grupo saem junto.
            </Confirmacao>
        </li>
    );
}

function ItensFixos({
    comboId,
    itens,
    produtos,
}: {
    comboId: number;
    itens: ItemDoCombo[];
    produtos: ProdutoParaCombo[];
}) {
    const formulario = useForm({
        itens: itens.map((item) => ({ produto_id: item.produto_id, quantidade: String(item.quantidade) })),
    });
    const erros = formulario.errors as Record<string, string>;
    const lista = formulario.data.itens;
    const mudar = (indice: number, mudanca: Partial<(typeof lista)[number]>) =>
        formulario.setData(
            'itens',
            lista.map((item, outro) => (outro === indice ? { ...item, ...mudanca } : item)),
        );
    const enviar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({
            itens: dados.itens.map((item) => ({ produto_id: item.produto_id, quantidade: Number(item.quantidade) })),
        }));
        formulario.put(`/produtos/${comboId}/itens-do-combo`, { preserveScroll: true });
    };

    return (
        <form onSubmit={enviar} className="flex flex-col gap-3 bg-papel p-5">
            <FocoNoPrimeiroErro erros={erros} />
            {lista.length === 0 && <p className="text-apoio text-chapa-suave">Nenhum item fixo.</p>}
            {lista.map((item, indice) => (
                <div key={indice} className="flex flex-wrap items-end gap-3">
                    <label className="flex min-w-48 flex-1 flex-col gap-1">
                        <span className="font-semibold">{`Item ${indice + 1}`}</span>
                        <select
                            value={item.produto_id}
                            onChange={(evento) => mudar(indice, { produto_id: Number(evento.target.value) })}
                            className={CLASSE_SELECT}
                        >
                            {produtos.map((produto) => (
                                <option key={produto.id} value={produto.id}>
                                    {produto.nome}
                                </option>
                            ))}
                        </select>
                    </label>
                    <Campo
                        rotulo={`Quantidade do item ${indice + 1}`}
                        className="w-28"
                        type="number"
                        inputMode="numeric"
                        min={1}
                        max={99}
                        value={item.quantidade}
                        onChange={(evento) => mudar(indice, { quantidade: evento.target.value })}
                        erro={erros[`itens.${indice}.quantidade`]}
                    />
                    <Botao
                        aria-label={`Tirar o item ${indice + 1}`}
                        className="size-11 px-0"
                        onClick={() =>
                            formulario.setData(
                                'itens',
                                lista.filter((_, outro) => outro !== indice),
                            )
                        }
                    >
                        <Trash2 aria-hidden className="size-5" />
                    </Botao>
                </div>
            ))}
            {erros.itens && (
                <p role="alert" className="text-apoio text-ketchup">
                    {erros.itens}
                </p>
            )}
            <div className="flex flex-wrap gap-3">
                <Botao
                    disabled={produtos.length === 0}
                    onClick={() =>
                        formulario.setData('itens', [...lista, { produto_id: produtos[0]?.id ?? 0, quantidade: '1' }])
                    }
                >
                    <Plus aria-hidden className="size-5" />
                    Adicionar item
                </Botao>
                <Botao type="submit" variante="principal" disabled={!formulario.isDirty || formulario.processing}>
                    {formulario.processing ? 'Salvando…' : 'Salvar itens'}
                </Botao>
            </div>
        </form>
    );
}

/** Ficha técnica (H52, RF-13): insumos e quantidade gasta por unidade vendida do produto ou da opção. */
function FichaTecnica({
    dono,
    itens,
    insumos,
}: {
    dono: DonoDaFicha;
    itens: ItemDaFicha[];
    insumos: InsumoParaFicha[];
}) {
    const formulario = useForm({
        itens: itens.map((item) => ({
            insumo_id: item.insumo_id,
            quantidade: quantidadeNoCampo(item.quantidade_milesimos),
        })),
    });
    const erros = formulario.errors as Record<string, string>;
    const lista = formulario.data.itens;
    const unidade = (id: number) => insumos.find((insumo) => insumo.id === id)?.unidade ?? '';
    const mudar = (indice: number, mudanca: Partial<(typeof lista)[number]>) =>
        formulario.setData(
            'itens',
            lista.map((item, outro) => (outro === indice ? { ...item, ...mudanca } : item)),
        );
    const enviar = (evento: FormEvent) => {
        evento.preventDefault();
        const endereco = dono.tipo === 'produto' ? `/produtos/${dono.id}` : `/opcoes/${dono.id}`;
        formulario.put(`${endereco}/ficha-tecnica`, { preserveScroll: true });
    };

    return (
        <form
            onSubmit={enviar}
            aria-label={`Ficha técnica de ${dono.nome}`}
            className="flex flex-col gap-3 bg-papel p-5"
        >
            <FocoNoPrimeiroErro erros={erros} />
            {lista.length === 0 && <p className="text-apoio text-chapa-suave">Nenhum insumo na ficha.</p>}
            {lista.map((item, indice) => (
                <div key={indice} className="flex flex-wrap items-end gap-3">
                    <div className="flex min-w-48 flex-1 flex-col gap-1">
                        <label htmlFor={`ficha-${dono.tipo}-${dono.id}-${indice}`} className="font-semibold">
                            {`Insumo ${indice + 1}`}
                        </label>
                        <select
                            id={`ficha-${dono.tipo}-${dono.id}-${indice}`}
                            value={item.insumo_id}
                            onChange={(evento) => mudar(indice, { insumo_id: Number(evento.target.value) })}
                            className={CLASSE_SELECT}
                        >
                            {insumos.map((insumo) => (
                                <option key={insumo.id} value={insumo.id}>
                                    {insumo.nome}
                                </option>
                            ))}
                        </select>
                    </div>
                    <Campo
                        rotulo={`Quantidade do insumo ${indice + 1} (${unidade(item.insumo_id)})`}
                        className="w-40"
                        inputMode="decimal"
                        autoComplete="off"
                        value={item.quantidade}
                        onChange={(evento) => mudar(indice, { quantidade: evento.target.value })}
                        required
                    />
                    <Botao
                        aria-label={`Tirar o insumo ${indice + 1}`}
                        className="size-11 px-0"
                        onClick={() =>
                            formulario.setData(
                                'itens',
                                lista.filter((_, outro) => outro !== indice),
                            )
                        }
                    >
                        <Trash2 aria-hidden className="size-5" />
                    </Botao>
                </div>
            ))}
            {erros.itens && (
                <p role="alert" className="text-apoio text-ketchup">
                    {erros.itens}
                </p>
            )}
            <div className="flex flex-wrap gap-3">
                <Botao
                    disabled={insumos.length === 0}
                    onClick={() =>
                        formulario.setData('itens', [...lista, { insumo_id: insumos[0]?.id ?? 0, quantidade: '' }])
                    }
                >
                    <Plus aria-hidden className="size-5" />
                    Adicionar insumo
                </Botao>
                <Botao type="submit" variante="principal" disabled={!formulario.isDirty || formulario.processing}>
                    {formulario.processing ? 'Salvando…' : 'Salvar ficha'}
                </Botao>
            </div>
        </form>
    );
}

function SecaoDaFicha({
    produto,
    grupos,
    fichas,
    insumos,
}: {
    produto: Produto;
    grupos: Grupo[];
    fichas: ItemDaFicha[];
    insumos: InsumoParaFicha[];
}) {
    const donos: DonoDaFicha[] = [
        { tipo: 'produto', id: produto.id, nome: produto.nome },
        ...grupos.flatMap((grupo) =>
            grupo.opcoes.map((opcao) => ({
                tipo: 'opcao' as const,
                id: opcao.id,
                nome: `${grupo.nome}: ${opcao.nome}`,
            })),
        ),
    ];
    const [escolhido, setEscolhido] = useState(0);
    const dono = donos[escolhido] ?? donos[0];
    const itens = fichas.filter((item) =>
        dono.tipo === 'produto' ? item.produto_id === dono.id : item.opcao_id === dono.id,
    );
    return (
        <section aria-labelledby="ficha-tecnica" className="flex flex-col gap-3">
            <h2 id="ficha-tecnica" className="placa text-secao">
                Ficha técnica
            </h2>
            <p className="text-apoio text-chapa-suave">
                Quanto de cada insumo sai do estoque a cada unidade vendida. Adicional escolhido baixa a ficha dele.
            </p>
            {insumos.length === 0 ? (
                <Vazio titulo="Nenhum insumo cadastrado.">
                    Cadastre os insumos na tela Insumos para montar a ficha.
                </Vazio>
            ) : (
                <>
                    {donos.length > 1 && (
                        <label className="flex flex-col gap-1 self-start">
                            <span className="font-semibold">Ficha de</span>
                            <select
                                value={escolhido}
                                onChange={(evento) => setEscolhido(Number(evento.target.value))}
                                className={CLASSE_SELECT}
                            >
                                {donos.map((outro, indice) => (
                                    <option key={`${outro.tipo}-${outro.id}`} value={indice}>
                                        {outro.tipo === 'produto' ? `${outro.nome} (o produto)` : outro.nome}
                                    </option>
                                ))}
                            </select>
                        </label>
                    )}
                    <FichaTecnica
                        key={`${dono.tipo}-${dono.id}-${itens.map((item) => `${item.insumo_id}x${item.quantidade_milesimos}`).join(',')}`}
                        dono={dono}
                        itens={itens}
                        insumos={insumos}
                    />
                </>
            )}
        </section>
    );
}

function SecaoDaFoto({ produto }: { produto: Produto }) {
    const [enviando, setEnviando] = useState(false);
    const [erro, setErro] = useState<string | null>(null);

    const enviar = async (arquivo: File | undefined) => {
        if (!arquivo) return;
        setErro(null);
        setEnviando(true);
        const foto = await reduzir(arquivo, 1200).catch(() => arquivo);
        router.post(
            `/produtos/${produto.id}/foto`,
            { foto },
            {
                forceFormData: true,
                preserveScroll: true,
                onError: (erros) => setErro(erros.foto ?? 'Não foi possível salvar a foto.'),
                onFinish: () => setEnviando(false),
            },
        );
    };

    return (
        <section aria-labelledby="foto-do-produto" className="flex flex-col gap-3">
            <h2 id="foto-do-produto" className="placa text-secao">
                Foto
            </h2>
            <div className="flex flex-wrap items-center gap-4 bg-papel p-5">
                {produto.foto_url ? (
                    <img
                        src={produto.foto_url}
                        alt={`Foto de ${produto.nome}`}
                        width={120}
                        height={120}
                        className="size-30 rounded-ui object-cover"
                    />
                ) : (
                    <p className="text-chapa-suave">Sem foto. Produto com foto chama mais atenção no cardápio.</p>
                )}
                <div className="flex flex-wrap gap-3">
                    <label
                        className={`${classesDeBotao()} cursor-pointer has-[:disabled]:opacity-60 has-[:focus-visible]:outline-3 has-[:focus-visible]:outline-offset-2 has-[:focus-visible]:outline-azulejo`}
                    >
                        {enviando ? 'Enviando…' : produto.foto_url ? 'Trocar foto' : 'Escolher foto'}
                        <input
                            type="file"
                            accept="image/jpeg,image/png,image/webp"
                            className="sr-only"
                            disabled={enviando}
                            onChange={(evento) => {
                                void enviar(evento.target.files?.[0]);
                                evento.target.value = '';
                            }}
                        />
                    </label>
                    {produto.foto_url && (
                        <Botao
                            variante="destrutivo"
                            disabled={enviando}
                            onClick={() => router.delete(`/produtos/${produto.id}/foto`, { preserveScroll: true })}
                        >
                            Remover foto
                        </Botao>
                    )}
                </div>
                {erro && (
                    <p role="alert" className="w-full text-apoio text-ketchup">
                        {erro}
                    </p>
                )}
            </div>
        </section>
    );
}

export default function EditarProduto({
    produto,
    categorias,
    grupos,
    problemas,
    itens,
    produtos,
    fichas,
    insumos,
    pode_editar_ficha: podeEditarFicha,
}: Props) {
    const produtosDoCombo = produto.combo ? produtos : undefined;
    const [criando, setCriando] = useState(false);

    return (
        <>
            <Head title={produto.nome} />
            <CabecalhoPagina
                titulo={produto.nome}
                caminho={[{ rotulo: 'Produtos', href: '/produtos' }, { rotulo: produto.nome }]}
            />
            <div className="grid max-w-3xl gap-8">
                {problemas.length > 0 && (
                    <Aviso tom="atencao">
                        <p>Este produto só pode ficar disponível depois de corrigir:</p>
                        <ul className="list-disc pl-5">
                            {problemas.map((problema) => (
                                <li key={problema}>{problema}</li>
                            ))}
                        </ul>
                    </Aviso>
                )}
                <section aria-labelledby="dados-do-produto" className="flex flex-col gap-3">
                    <h2 id="dados-do-produto" className="placa text-secao">
                        Dados do produto
                    </h2>
                    <div className="bg-papel p-5">
                        <FormularioDoProduto
                            key={`${produto.nome}-${produto.preco_centavos}-${produto.disponivel}-${produto.categoria_id}-${produto.ingredientes}`}
                            produto={produto}
                            categorias={categorias}
                        />
                    </div>
                </section>
                <SecaoDaFoto produto={produto} />
                {produto.combo && (
                    <section aria-labelledby="itens-do-combo" className="flex flex-col gap-3">
                        <h2 id="itens-do-combo" className="placa text-secao">
                            Itens do combo
                        </h2>
                        <p className="text-apoio text-chapa-suave">
                            Vão sempre no combo. O preço do combo vale para o conjunto.
                        </p>
                        <ItensFixos
                            key={itens.map((item) => `${item.produto_id}x${item.quantidade}`).join(',')}
                            comboId={produto.id}
                            itens={itens}
                            produtos={produtos}
                        />
                    </section>
                )}
                <section aria-labelledby="adicionais-e-opcoes" className="flex flex-col gap-3">
                    <h2 id="adicionais-e-opcoes" className="placa text-secao">
                        {produto.combo ? 'Escolhas do combo' : 'Adicionais e opções'}
                    </h2>
                    {grupos.length === 0 ? (
                        <Vazio titulo="Nenhum grupo de opções.">
                            {produto.combo
                                ? 'Use escolhas para a bebida ou o acompanhamento que o cliente troca.'
                                : 'Use grupos para ponto da carne, extras pagos ou molhos grátis.'}
                        </Vazio>
                    ) : (
                        <ul className="flex flex-col bg-papel">
                            {grupos.map((grupo) => (
                                <LinhaDoGrupo
                                    key={`${grupo.id}-${grupo.nome}-${grupo.minimo}-${grupo.maximo}-${grupo.opcoes.length}`}
                                    produtoId={produto.id}
                                    grupo={grupo}
                                    produtosDoCombo={produtosDoCombo}
                                />
                            ))}
                        </ul>
                    )}
                    {criando ? (
                        <div className="bg-papel p-5">
                            <FormularioDoGrupo
                                produtoId={produto.id}
                                produtosDoCombo={produtosDoCombo}
                                aoTerminar={() => setCriando(false)}
                            />
                        </div>
                    ) : (
                        <Botao className="self-start" onClick={() => setCriando(true)}>
                            <Plus aria-hidden className="size-5" />
                            {produto.combo ? 'Adicionar escolha' : 'Adicionar grupo de opções'}
                        </Botao>
                    )}
                </section>
                {podeEditarFicha && !produto.combo && (
                    <SecaoDaFicha produto={produto} grupos={grupos} fichas={fichas} insumos={insumos} />
                )}
            </div>
        </>
    );
}

EditarProduto.layout = naRetaguarda;
