import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Selo, Vazio } from '@/components/ui';
import { dinheiro, reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

export interface Categoria {
    id: number;
    nome: string;
}

export interface Produto {
    id: number;
    categoria_id: number;
    nome: string;
    preco_centavos: number;
    disponivel: boolean;
    combo: boolean;
}

interface Props {
    produtos: Produto[];
    categorias: Categoria[];
    pode_editar: boolean;
}

/** "25,90", "25.9" ou "25" viram centavos; texto que não é preço vira null (o servidor pede o preço). */
export function centavos(texto: string): number | null {
    const limpo = texto
        .trim()
        .replace(/\s|R\$/g, '')
        .replace(/\.(?=\d{3}(\D|$))/g, '')
        .replace(',', '.');
    if (!/^\d+(\.\d{1,2})?$/.test(limpo)) return null;
    return Math.round(Number(limpo) * 100);
}

const CLASSE_SELECT =
    'min-h-11 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa hover:border-chapa focus-visible:border-azulejo';

interface FormularioProps {
    produto?: Produto;
    categorias: Categoria[];
}

export function FormularioDoProduto({ produto, categorias }: FormularioProps) {
    const formulario = useForm({
        categoria_id: produto?.categoria_id ?? categorias[0]?.id ?? 0,
        nome: produto?.nome ?? '',
        preco: produto ? dinheiro(produto.preco_centavos) : '',
        disponivel: produto?.disponivel ?? true,
        combo: false,
    });
    const enviar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({
            categoria_id: dados.categoria_id,
            nome: dados.nome,
            preco_centavos: centavos(dados.preco),
            disponivel: dados.disponivel,
            combo: dados.combo,
        }));
        const opcoes = { preserveScroll: true, onSuccess: () => !produto && formulario.reset('nome', 'preco') };
        if (produto) formulario.put(`/produtos/${produto.id}`, opcoes);
        else formulario.post('/produtos', opcoes);
    };
    const { errors } = formulario;
    const erros = errors as Record<string, string>;

    return (
        <form onSubmit={enviar} className="flex flex-col gap-4">
            <FocoNoPrimeiroErro erros={erros} />
            <label className="flex flex-col gap-1">
                <span className="font-semibold">Categoria</span>
                <select
                    value={formulario.data.categoria_id}
                    onChange={(evento) => formulario.setData('categoria_id', Number(evento.target.value))}
                    aria-invalid={erros.categoria_id ? true : undefined}
                    className={CLASSE_SELECT}
                >
                    {categorias.map((categoria) => (
                        <option key={categoria.id} value={categoria.id}>
                            {categoria.nome}
                        </option>
                    ))}
                </select>
                {erros.categoria_id && (
                    <span role="alert" className="text-apoio text-ketchup">
                        {erros.categoria_id}
                    </span>
                )}
            </label>
            <Campo
                rotulo="Nome"
                value={formulario.data.nome}
                onChange={(evento) => formulario.setData('nome', evento.target.value)}
                maxLength={120}
                autoComplete="off"
                required
                erro={erros.nome}
            />
            <Campo
                rotulo="Preço (R$)"
                value={formulario.data.preco}
                onChange={(evento) => formulario.setData('preco', evento.target.value)}
                inputMode="decimal"
                autoComplete="off"
                placeholder="0,00"
                required
                erro={erros.preco_centavos}
            />
            <label className="flex min-h-11 cursor-pointer items-center gap-3">
                <input
                    type="checkbox"
                    checked={formulario.data.disponivel}
                    onChange={(evento) => formulario.setData('disponivel', evento.target.checked)}
                    className="size-5 accent-(--color-chapa)"
                />
                Disponível para venda
            </label>
            {!produto && (
                <label className="flex min-h-11 cursor-pointer items-center gap-3">
                    <input
                        type="checkbox"
                        checked={formulario.data.combo}
                        onChange={(evento) => formulario.setData('combo', evento.target.checked)}
                        className="size-5 accent-(--color-chapa)"
                    />
                    É um combo (lanche, porção e bebida por um preço só)
                </label>
            )}
            {erros.disponivel && (
                <p role="alert" className="text-apoio text-ketchup">
                    {erros.disponivel}
                </p>
            )}
            <Botao
                type="submit"
                variante={produto ? 'secundario' : 'principal'}
                className="self-start"
                disabled={formulario.processing || (produto !== undefined && !formulario.isDirty)}
            >
                {formulario.processing ? 'Salvando…' : produto ? 'Salvar produto' : 'Criar produto'}
            </Botao>
        </form>
    );
}

function LinhaDoProduto({ produto, pode_editar }: { produto: Produto; pode_editar: boolean }) {
    const resumo = (
        <>
            <span className="min-w-0 flex-1 truncate font-semibold">{produto.nome}</span>
            {produto.combo && <Selo estado="feita">Combo</Selo>}
            {!produto.disponivel && <Selo estado="bloqueada">Indisponível</Selo>}
            <span className="numeros font-semibold">{reais(produto.preco_centavos)}</span>
        </>
    );
    const classe = 'flex min-h-12 items-center gap-3 px-4 py-2';

    return (
        <li className="border-b border-linha last:border-b-0">
            {pode_editar ? (
                <Link href={`/produtos/${produto.id}/editar`} className={`${classe} hover:bg-balcao`}>
                    {resumo}
                </Link>
            ) : (
                <div className={classe}>{resumo}</div>
            )}
        </li>
    );
}

export default function Produtos({ produtos, categorias, pode_editar }: Props) {
    const secoes = categorias
        .map((categoria) => ({ categoria, itens: produtos.filter((produto) => produto.categoria_id === categoria.id) }))
        .filter((secao) => secao.itens.length > 0);

    return (
        <>
            <Head title="Produtos" />
            <CabecalhoPagina titulo="Produtos" />
            <div className="grid grid-cols-1 gap-8 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <section aria-label="Produtos por categoria" className="flex flex-col gap-6">
                    {secoes.length === 0 ? (
                        <Vazio titulo="Nenhum produto ainda.">
                            {pode_editar
                                ? 'Cadastre o primeiro produto com nome, categoria e preço.'
                                : 'Quem cuida do cardápio cadastra os produtos.'}
                        </Vazio>
                    ) : (
                        secoes.map(({ categoria, itens }) => (
                            <section
                                key={categoria.id}
                                aria-labelledby={`categoria-${categoria.id}`}
                                className="flex flex-col gap-2"
                            >
                                <h2 id={`categoria-${categoria.id}`} className="placa text-secao">
                                    {categoria.nome}
                                </h2>
                                <ul className="flex flex-col bg-papel">
                                    {itens.map((produto) => (
                                        <LinhaDoProduto key={produto.id} produto={produto} pode_editar={pode_editar} />
                                    ))}
                                </ul>
                            </section>
                        ))
                    )}
                </section>
                {pode_editar && (
                    <section aria-labelledby="novo-produto" className="flex flex-col gap-3">
                        <h2 id="novo-produto" className="placa text-secao">
                            Novo produto
                        </h2>
                        <div className="bg-papel p-5">
                            {categorias.length === 0 ? (
                                <Vazio
                                    titulo="Crie uma categoria antes."
                                    acao={
                                        <Link href="/categorias" className="font-semibold underline">
                                            Abrir categorias
                                        </Link>
                                    }
                                >
                                    Todo produto fica numa categoria, como Lanches ou Bebidas.
                                </Vazio>
                            ) : (
                                <FormularioDoProduto categorias={categorias} />
                            )}
                        </div>
                    </section>
                )}
            </div>
        </>
    );
}

Produtos.layout = naRetaguarda;
