import { Form, Head, router, useForm, usePage } from '@inertiajs/react';
import { ArrowDown, ArrowUp } from 'lucide-react';
import { useState } from 'react';

import { Confirmacao } from '@/components/retorno';
import { Aviso, Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { naRetaguarda } from '@/layouts/Retaguarda';

interface Categoria {
    id: number;
    nome: string;
    ordem: number;
}

interface Props {
    categorias: Categoria[];
    pode_editar: boolean;
}

function reordenar(categorias: Categoria[], de: number, para: number) {
    const ids = categorias.map((categoria) => categoria.id);
    [ids[de], ids[para]] = [ids[para], ids[de]];
    router.put('/categorias/ordem', { ids }, { preserveScroll: true });
}

interface LinhaProps {
    categoria: Categoria;
    indice: number;
    categorias: Categoria[];
}

function LinhaDaCategoria({ categoria, indice, categorias }: LinhaProps) {
    const formulario = useForm({ nome: categoria.nome });
    const [excluindo, setExcluindo] = useState(false);
    const salvar = () => formulario.put(`/categorias/${categoria.id}`, { preserveScroll: true });
    const excluir = () => {
        setExcluindo(false);
        router.delete(`/categorias/${categoria.id}`, { preserveScroll: true });
    };
    const ultima = indice === categorias.length - 1;

    return (
        <li className="flex flex-wrap items-start gap-x-3 gap-y-2 border-b border-linha px-4 py-3 last:border-b-0">
            <div className="flex gap-1 pt-0.5">
                <Botao
                    aria-label={`Subir ${categoria.nome}`}
                    disabled={indice === 0}
                    onClick={() => reordenar(categorias, indice, indice - 1)}
                    className="size-11 px-0"
                >
                    <ArrowUp aria-hidden className="size-5" />
                </Botao>
                <Botao
                    aria-label={`Descer ${categoria.nome}`}
                    disabled={ultima}
                    onClick={() => reordenar(categorias, indice, indice + 1)}
                    className="size-11 px-0"
                >
                    <ArrowDown aria-hidden className="size-5" />
                </Botao>
            </div>
            <Campo
                rotulo={`Nome de ${categoria.nome}`}
                className="min-w-48 flex-1 [&>label]:sr-only"
                value={formulario.data.nome}
                onChange={(evento) => formulario.setData('nome', evento.target.value)}
                maxLength={60}
                autoComplete="off"
                erro={formulario.errors.nome}
            />
            <Botao onClick={salvar} disabled={!formulario.isDirty || formulario.processing}>
                {formulario.processing ? 'Salvando…' : 'Salvar'}
            </Botao>
            <Botao onClick={() => setExcluindo(true)}>Excluir</Botao>
            <Confirmacao
                aberta={excluindo}
                aoMudar={setExcluindo}
                titulo={`Excluir a categoria ${categoria.nome}?`}
                confirmar="Excluir categoria"
                cancelar="Manter categoria"
                aoConfirmar={excluir}
            >
                Só categoria sem produto pode ser excluída.
            </Confirmacao>
        </li>
    );
}

export default function Categorias({ categorias, pode_editar }: Props) {
    const { errors } = usePage().props;

    return (
        <>
            <Head title="Categorias" />
            <CabecalhoPagina titulo="Categorias" />
            <div className="grid grid-cols-1 gap-8 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <section aria-labelledby="categorias-da-loja" className="flex flex-col gap-3">
                    <h2 id="categorias-da-loja" className="placa text-secao">
                        Ordem no cardápio e no PDV
                    </h2>
                    {errors.categoria && (
                        <Aviso tom="erro">
                            <p>{errors.categoria}</p>
                        </Aviso>
                    )}
                    {categorias.length === 0 ? (
                        <Vazio titulo="Nenhuma categoria ainda.">
                            {pode_editar
                                ? 'Crie a primeira, como Lanches ou Bebidas.'
                                : 'Quem cuida do cardápio cria as categorias.'}
                        </Vazio>
                    ) : pode_editar ? (
                        <ul className="flex flex-col bg-papel">
                            {categorias.map((categoria, indice) => (
                                <LinhaDaCategoria
                                    key={`${categoria.id}-${categoria.nome}`}
                                    categoria={categoria}
                                    indice={indice}
                                    categorias={categorias}
                                />
                            ))}
                        </ul>
                    ) : (
                        <ol className="flex flex-col bg-papel">
                            {categorias.map((categoria) => (
                                <li
                                    key={categoria.id}
                                    className="flex min-h-12 items-center border-b border-linha px-4 last:border-b-0"
                                >
                                    {categoria.nome}
                                </li>
                            ))}
                        </ol>
                    )}
                </section>
                {pode_editar && (
                    <section aria-labelledby="nova-categoria" className="flex flex-col gap-3">
                        <h2 id="nova-categoria" className="placa text-secao">
                            Nova categoria
                        </h2>
                        <Form
                            action="/categorias"
                            method="post"
                            resetOnSuccess
                            options={{ preserveScroll: true }}
                            className="flex flex-col gap-4 bg-papel p-5"
                        >
                            {({ errors: erros, processing }) => (
                                <>
                                    <FocoNoPrimeiroErro erros={erros} />
                                    <Campo
                                        rotulo="Nome da categoria"
                                        name="nome"
                                        autoComplete="off"
                                        maxLength={60}
                                        required
                                        ajuda="Entra no fim da lista."
                                        erro={erros.nome}
                                    />
                                    <Botao
                                        type="submit"
                                        variante="principal"
                                        className="self-start"
                                        disabled={processing}
                                    >
                                        {processing ? 'Criando…' : 'Criar categoria'}
                                    </Botao>
                                </>
                            )}
                        </Form>
                    </section>
                )}
            </div>
        </>
    );
}

Categorias.layout = naRetaguarda;
