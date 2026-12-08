import { Form, Head, Link } from '@inertiajs/react';

import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { documento, telefone } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

export interface Cliente {
    id: number;
    nome: string;
    telefone: string;
    documento: string | null;
}

export default function Clientes({ clientes }: { clientes: Cliente[] }) {
    return (
        <>
            <Head title="Clientes" />
            <CabecalhoPagina titulo="Clientes" apoio="Quem compra na loja, para chamar e entregar." />
            <div className="grid grid-cols-1 gap-8 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <section aria-labelledby="clientes-da-loja" className="flex flex-col gap-3">
                    <h2 id="clientes-da-loja" className="placa text-secao">
                        Clientes da loja
                    </h2>
                    {clientes.length === 0 ? (
                        <Vazio titulo="Nenhum cliente ainda.">
                            Cadastre quem pede com frequência para achar o telefone na hora.
                        </Vazio>
                    ) : (
                        <ul className="flex flex-col bg-papel">
                            {clientes.map((cliente) => (
                                <li
                                    key={cliente.id}
                                    className="flex min-h-12 flex-wrap items-baseline justify-between gap-x-4 gap-y-1 border-b border-linha px-4 py-2 last:border-b-0"
                                >
                                    <Link
                                        href={`/clientes/${cliente.id}`}
                                        className="font-semibold break-words underline-offset-4 hover:underline"
                                    >
                                        {cliente.nome}
                                    </Link>
                                    <span className="flex flex-wrap gap-x-4 numeros text-chapa-suave">
                                        <span>{telefone(cliente.telefone)}</span>
                                        {cliente.documento && <span>{documento(cliente.documento)}</span>}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
                <section aria-labelledby="novo-cliente" className="flex flex-col gap-3">
                    <h2 id="novo-cliente" className="placa text-secao">
                        Novo cliente
                    </h2>
                    <Form
                        action="/clientes"
                        method="post"
                        resetOnSuccess
                        options={{ preserveScroll: true }}
                        className="flex flex-col gap-4 bg-papel p-5"
                    >
                        {({ errors: erros, processing }) => (
                            <>
                                <FocoNoPrimeiroErro erros={erros} />
                                <Campo
                                    rotulo="Nome"
                                    name="nome"
                                    autoComplete="off"
                                    maxLength={120}
                                    required
                                    erro={erros.nome}
                                />
                                <Campo
                                    rotulo="Telefone"
                                    name="telefone"
                                    type="tel"
                                    inputMode="tel"
                                    autoComplete="off"
                                    placeholder="(11) 98765-4321"
                                    required
                                    ajuda="Com DDD."
                                    erro={erros.telefone}
                                />
                                <Campo
                                    rotulo="CPF ou CNPJ"
                                    name="documento"
                                    inputMode="numeric"
                                    autoComplete="off"
                                    maxLength={18}
                                    ajuda="Opcional."
                                    erro={erros.documento}
                                />
                                <Botao type="submit" variante="principal" className="self-start" disabled={processing}>
                                    {processing ? 'Cadastrando…' : 'Cadastrar cliente'}
                                </Botao>
                            </>
                        )}
                    </Form>
                </section>
            </div>
        </>
    );
}

Clientes.layout = naRetaguarda;
