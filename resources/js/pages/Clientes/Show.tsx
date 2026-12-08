import { Form, Head } from '@inertiajs/react';

import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { documento, telefone } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';
import type { Cliente } from '@/pages/Clientes/Index';

interface Endereco {
    id: number;
    logradouro: string;
    numero: string;
    bairro: string;
    cidade: string;
    referencia: string | null;
}

export default function ClienteComEnderecos({ cliente, enderecos }: { cliente: Cliente; enderecos: Endereco[] }) {
    const apoio = [telefone(cliente.telefone), cliente.documento && documento(cliente.documento)]
        .filter(Boolean)
        .join(', ');
    return (
        <>
            <Head title={cliente.nome} />
            <CabecalhoPagina
                titulo={cliente.nome}
                caminho={[{ rotulo: 'Clientes', href: '/clientes' }, { rotulo: cliente.nome }]}
                apoio={apoio}
            />
            <div className="grid grid-cols-1 gap-8 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <section aria-labelledby="enderecos" className="flex flex-col gap-3">
                    <h2 id="enderecos" className="placa text-secao">
                        Endereços
                    </h2>
                    {enderecos.length === 0 ? (
                        <Vazio titulo="Nenhum endereço ainda.">Cadastre onde entregar os pedidos deste cliente.</Vazio>
                    ) : (
                        <ul className="flex flex-col bg-papel">
                            {enderecos.map((endereco) => (
                                <li
                                    key={endereco.id}
                                    className="flex min-h-12 flex-col gap-1 border-b border-linha px-4 py-2 last:border-b-0"
                                >
                                    <span className="font-semibold break-words">
                                        {endereco.logradouro}, {endereco.numero}
                                    </span>
                                    <span className="break-words text-chapa-suave">
                                        {endereco.bairro}, {endereco.cidade}
                                    </span>
                                    {endereco.referencia && (
                                        <span className="break-words text-apoio text-chapa-suave">
                                            Referência: {endereco.referencia}
                                        </span>
                                    )}
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
                <section aria-labelledby="novo-endereco" className="flex flex-col gap-3">
                    <h2 id="novo-endereco" className="placa text-secao">
                        Novo endereço
                    </h2>
                    <Form
                        action={`/clientes/${cliente.id}/enderecos`}
                        method="post"
                        resetOnSuccess
                        options={{ preserveScroll: true }}
                        className="flex flex-col gap-4 bg-papel p-5"
                    >
                        {({ errors: erros, processing }) => (
                            <>
                                <FocoNoPrimeiroErro erros={erros} />
                                <Campo
                                    rotulo="Rua ou avenida"
                                    name="logradouro"
                                    autoComplete="off"
                                    maxLength={160}
                                    required
                                    erro={erros.logradouro}
                                />
                                <Campo
                                    rotulo="Número"
                                    name="numero"
                                    autoComplete="off"
                                    maxLength={20}
                                    required
                                    ajuda="Sem número, use s/n."
                                    erro={erros.numero}
                                />
                                <Campo
                                    rotulo="Bairro"
                                    name="bairro"
                                    autoComplete="off"
                                    maxLength={80}
                                    required
                                    erro={erros.bairro}
                                />
                                <Campo
                                    rotulo="Cidade"
                                    name="cidade"
                                    autoComplete="off"
                                    maxLength={80}
                                    required
                                    erro={erros.cidade}
                                />
                                <Campo
                                    rotulo="Referência"
                                    name="referencia"
                                    autoComplete="off"
                                    maxLength={160}
                                    ajuda="Opcional. Ex.: portão azul, ao lado da padaria."
                                    erro={erros.referencia}
                                />
                                <Botao type="submit" variante="principal" className="self-start" disabled={processing}>
                                    {processing ? 'Adicionando…' : 'Adicionar endereço'}
                                </Botao>
                            </>
                        )}
                    </Form>
                </section>
            </div>
        </>
    );
}

ClienteComEnderecos.layout = naRetaguarda;
