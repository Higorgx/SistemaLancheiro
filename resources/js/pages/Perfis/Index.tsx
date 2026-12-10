import { Form, Head, Link } from '@inertiajs/react';

import { Aviso, Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Selo } from '@/components/ui';
import { naRetaguarda } from '@/layouts/Retaguarda';
import type { Permissao } from '@/types/inertia';

const ROTULOS: Partial<Record<Permissao, string>> = {
    impressoras: 'Configurar impressoras e estações',
    vendedores_gerenciar: 'Convidar e editar vendedores',
    vendas_ver_todas: 'Ver todas as vendas',
    vendas_criar: 'Vender no PDV',
    caixa_operar: 'Operar o caixa',
    produtos_ver: 'Ver produtos',
    produtos_editar: 'Criar e editar produtos',
    estoque_ver: 'Ver compras e estoque',
    estoque_editar: 'Lançar compras e estoque',
    financeiro_ver: 'Ver o financeiro',
    financeiro_lancar: 'Lançar no financeiro',
    fiscal_emitir: 'Emitir nota fiscal',
    fiscal_cancelar: 'Cancelar nota fiscal',
    fiscal_exportar: 'Exportar arquivos fiscais',
    desconto: 'Dar desconto',
    cancelar: 'Cancelar venda',
    estornar: 'Estornar venda',
    reabrir: 'Reabrir venda',
    reimprimir: 'Reimprimir',
    relatorios_ver: 'Ver relatórios',
    relatorios_exportar: 'Exportar relatórios',
};

interface Perfil {
    id: number;
    nome: string;
    chave: string | null;
    permissoes: Permissao[];
    limite_desconto: number | null;
}

interface Props {
    perfis: Perfil[];
    personalizaveis: Permissao[];
    modulo_ligado: boolean;
}

export default function Perfis({ perfis, personalizaveis, modulo_ligado }: Props) {
    return (
        <>
            <Head title="Perfis" />
            <CabecalhoPagina titulo="Perfis" />
            <div className="grid grid-cols-1 gap-8 xl:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
                <section aria-labelledby="perfis-da-loja" className="flex flex-col gap-3">
                    <h2 id="perfis-da-loja" className="placa text-secao">
                        Perfis da loja
                    </h2>
                    <ul className="flex flex-col bg-papel">
                        {perfis.map((perfil) => (
                            <li
                                key={perfil.id}
                                className="flex min-h-14 flex-wrap items-center gap-x-4 gap-y-1 border-b border-linha px-4 py-2 last:border-b-0"
                            >
                                <span className="min-w-0 flex-1 truncate font-semibold">{perfil.nome}</span>
                                {perfil.chave ? (
                                    <Selo estado="feita">Padrão</Selo>
                                ) : (
                                    <span className="text-apoio text-chapa-suave">
                                        {perfil.permissoes.length} permissões
                                        {perfil.limite_desconto !== null && `, desconto até ${perfil.limite_desconto}%`}
                                    </span>
                                )}
                            </li>
                        ))}
                    </ul>
                </section>
                <section aria-labelledby="novo-perfil" className="flex flex-col gap-3">
                    <h2 id="novo-perfil" className="placa text-secao">
                        Novo perfil
                    </h2>
                    {!modulo_ligado && (
                        <Aviso
                            tom="atencao"
                            acao={
                                <Link
                                    href="/configuracoes"
                                    className="inline-flex min-h-11 items-center font-semibold underline"
                                >
                                    Abrir configurações
                                </Link>
                            }
                        >
                            <p>O módulo &ldquo;Perfis personalizados&rdquo; está desligado. Ligue para criar perfis.</p>
                        </Aviso>
                    )}
                    {modulo_ligado && (
                        <Form
                            action="/perfis"
                            method="post"
                            resetOnSuccess
                            className="flex flex-col gap-4 bg-papel p-5"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <FocoNoPrimeiroErro erros={errors} />
                                    <Campo
                                        rotulo="Nome do perfil"
                                        name="nome"
                                        autoComplete="off"
                                        maxLength={60}
                                        required
                                        erro={errors.nome}
                                    />
                                    <fieldset className="flex flex-col gap-2">
                                        <legend className="mb-2 font-semibold">O que este perfil pode fazer</legend>
                                        <div className="grid gap-x-4 sm:grid-cols-2">
                                            {personalizaveis.map((permissao) => (
                                                <label
                                                    key={permissao}
                                                    className="flex min-h-11 cursor-pointer items-center gap-3"
                                                >
                                                    <input
                                                        type="checkbox"
                                                        name="permissoes[]"
                                                        value={permissao}
                                                        className="size-5 accent-(--color-chapa)"
                                                    />
                                                    {ROTULOS[permissao] ?? permissao}
                                                </label>
                                            ))}
                                        </div>
                                        {errors.permissoes && (
                                            <p role="alert" className="text-apoio text-ketchup">
                                                {errors.permissoes}
                                            </p>
                                        )}
                                    </fieldset>
                                    <Campo
                                        rotulo="Desconto máximo (%)"
                                        name="limite_desconto"
                                        type="number"
                                        inputMode="numeric"
                                        min={0}
                                        max={100}
                                        ajuda="Deixe vazio para não limitar."
                                        erro={errors.limite_desconto}
                                    />
                                    <Botao
                                        type="submit"
                                        variante="principal"
                                        className="self-start"
                                        disabled={processing}
                                    >
                                        {processing ? 'Criando…' : 'Criar perfil'}
                                    </Botao>
                                </>
                            )}
                        </Form>
                    )}
                </section>
            </div>
        </>
    );
}

Perfis.layout = naRetaguarda;
