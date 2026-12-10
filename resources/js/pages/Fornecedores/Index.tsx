import { Form, Head, Link } from '@inertiajs/react';

import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { documento } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

export interface Fornecedor {
    id: number;
    nome: string;
    documento: string | null;
    contato: string;
}

function CamposDoFornecedor({
    fornecedor,
    erros,
}: {
    fornecedor?: Fornecedor;
    erros: Partial<Record<string, string>>;
}) {
    return (
        <>
            <Campo
                rotulo="Nome"
                name="nome"
                autoComplete="off"
                defaultValue={fornecedor?.nome}
                maxLength={120}
                required
                erro={erros.nome}
            />
            <Campo
                rotulo="CPF ou CNPJ"
                name="documento"
                inputMode="numeric"
                autoComplete="off"
                defaultValue={fornecedor?.documento ?? undefined}
                ajuda="Opcional."
                erro={erros.documento}
            />
            <Campo
                rotulo="Contato"
                name="contato"
                autoComplete="off"
                defaultValue={fornecedor?.contato}
                maxLength={120}
                required
                ajuda="Telefone, e-mail ou nome de quem atende."
                erro={erros.contato}
            />
        </>
    );
}

function Editar({ fornecedor }: { fornecedor: Fornecedor }) {
    return (
        <details className="w-full">
            <summary className="cursor-pointer text-apoio underline underline-offset-4">
                Editar {fornecedor.nome}
            </summary>
            <Form
                action={`/fornecedores/${fornecedor.id}`}
                method="put"
                options={{ preserveScroll: true }}
                className="mt-3 flex flex-col gap-3"
            >
                {({ errors: erros, processing }) => (
                    <>
                        <CamposDoFornecedor fornecedor={fornecedor} erros={erros} />
                        <Botao type="submit" className="self-start" disabled={processing}>
                            Salvar fornecedor
                        </Botao>
                    </>
                )}
            </Form>
        </details>
    );
}

export default function Fornecedores({ fornecedores }: { fornecedores: Fornecedor[] }) {
    return (
        <>
            <Head title="Fornecedores" />
            <CabecalhoPagina titulo="Fornecedores" apoio="De quem a loja compra os insumos." />
            <div className="grid grid-cols-1 gap-8 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <section aria-labelledby="fornecedores-da-loja" className="flex flex-col gap-3">
                    <h2 id="fornecedores-da-loja" className="placa text-secao">
                        Fornecedores da loja
                    </h2>
                    {fornecedores.length === 0 ? (
                        <Vazio titulo="Nenhum fornecedor ainda.">
                            Cadastre quem entrega pão, carne e bebidas para registrar as compras.
                        </Vazio>
                    ) : (
                        <ul className="flex flex-col bg-papel">
                            {fornecedores.map((fornecedor) => (
                                <li
                                    key={fornecedor.id}
                                    className="flex flex-col gap-2 border-b border-linha px-4 py-3 last:border-b-0"
                                >
                                    <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
                                        <Link
                                            href={`/fornecedores/${fornecedor.id}`}
                                            className="font-semibold break-words underline"
                                        >
                                            {fornecedor.nome}
                                        </Link>
                                        <span className="flex flex-wrap gap-x-4 text-chapa-suave">
                                            {fornecedor.documento && (
                                                <span className="numeros">{documento(fornecedor.documento)}</span>
                                            )}
                                            <span className="break-words">{fornecedor.contato}</span>
                                        </span>
                                    </div>
                                    <Editar fornecedor={fornecedor} />
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
                <section aria-labelledby="novo-fornecedor" className="flex flex-col gap-3">
                    <h2 id="novo-fornecedor" className="placa text-secao">
                        Novo fornecedor
                    </h2>
                    <Form
                        action="/fornecedores"
                        method="post"
                        resetOnSuccess
                        options={{ preserveScroll: true }}
                        className="flex flex-col gap-4 bg-papel p-5"
                    >
                        {({ errors: erros, processing }) => (
                            <>
                                <FocoNoPrimeiroErro erros={erros} />
                                <CamposDoFornecedor erros={erros} />
                                <Botao type="submit" variante="principal" className="self-start" disabled={processing}>
                                    {processing ? 'Cadastrando…' : 'Cadastrar fornecedor'}
                                </Botao>
                            </>
                        )}
                    </Form>
                </section>
            </div>
        </>
    );
}

Fornecedores.layout = naRetaguarda;
