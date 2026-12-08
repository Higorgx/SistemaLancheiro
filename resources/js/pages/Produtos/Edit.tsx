import { Head, router, useForm } from '@inertiajs/react';
import { Plus, Trash2 } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { Confirmacao } from '@/components/retorno';
import { Aviso, Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { dinheiro, reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';
import { centavos, FormularioDoProduto, type Categoria, type Produto } from '@/pages/Produtos/Index';

interface Opcao {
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
}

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
}

function FormularioDoGrupo({
    produtoId,
    grupo,
    aoTerminar,
}: {
    produtoId: number;
    grupo?: Grupo;
    aoTerminar: () => void;
}) {
    const formulario = useForm({
        nome: grupo?.nome ?? '',
        minimo: String(grupo?.minimo ?? 0),
        maximo: String(grupo?.maximo ?? 1),
        opcoes: (grupo?.opcoes ?? []).map<OpcaoNoFormulario>((opcao) => ({
            id: opcao.id,
            nome: opcao.nome,
            preco: dinheiro(opcao.preco_centavos),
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
                placeholder="Ponto da carne, Extras…"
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
                        <Campo
                            rotulo={`Preço da opção ${indice + 1} (R$)`}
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
                    onClick={() => formulario.setData('opcoes', [...opcoes, { id: null, nome: '', preco: '' }])}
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

function LinhaDoGrupo({ produtoId, grupo }: { produtoId: number; grupo: Grupo }) {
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
                <FormularioDoGrupo produtoId={produtoId} grupo={grupo} aoTerminar={() => setEditando(false)} />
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

export default function EditarProduto({ produto, categorias, grupos, problemas }: Props) {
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
                            key={`${produto.nome}-${produto.preco_centavos}-${produto.disponivel}-${produto.categoria_id}`}
                            produto={produto}
                            categorias={categorias}
                        />
                    </div>
                </section>
                <section aria-labelledby="adicionais-e-opcoes" className="flex flex-col gap-3">
                    <h2 id="adicionais-e-opcoes" className="placa text-secao">
                        Adicionais e opções
                    </h2>
                    {grupos.length === 0 ? (
                        <Vazio titulo="Nenhum grupo de opções.">
                            Use grupos para ponto da carne, extras pagos ou molhos grátis.
                        </Vazio>
                    ) : (
                        <ul className="flex flex-col bg-papel">
                            {grupos.map((grupo) => (
                                <LinhaDoGrupo
                                    key={`${grupo.id}-${grupo.nome}-${grupo.minimo}-${grupo.maximo}-${grupo.opcoes.length}`}
                                    produtoId={produto.id}
                                    grupo={grupo}
                                />
                            ))}
                        </ul>
                    )}
                    {criando ? (
                        <div className="bg-papel p-5">
                            <FormularioDoGrupo produtoId={produto.id} aoTerminar={() => setCriando(false)} />
                        </div>
                    ) : (
                        <Botao className="self-start" onClick={() => setCriando(true)}>
                            <Plus aria-hidden className="size-5" />
                            Adicionar grupo de opções
                        </Botao>
                    )}
                </section>
            </div>
        </>
    );
}

EditarProduto.layout = naRetaguarda;
