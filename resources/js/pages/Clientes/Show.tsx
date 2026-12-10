import { Form, Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { Confirmacao } from '@/components/retorno';
import { Botao, CabecalhoPagina, Campo, classesDeBotao, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { data, documento, hora, reais, telefone } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';
import type { Cliente } from '@/pages/Clientes/Index';

interface Compra {
    id: number;
    numero: string;
    total_centavos: number;
    criada_no_aparelho_em: string;
}

interface Endereco {
    id: number;
    logradouro: string;
    numero: string;
    bairro: string;
    cidade: string;
    referencia: string | null;
}

const CAMPOS_DE_TELEFONE = ['telefone', 'telefone_2', 'telefone_3'] as const;

export default function ClienteComEnderecos({
    cliente,
    enderecos,
    compras,
    pode_gerir_dados: podeGerirDados,
    whatsapp,
}: {
    cliente: Cliente;
    enderecos: Endereco[];
    compras: Compra[];
    pode_gerir_dados: boolean;
    /** Loja com o módulo WhatsApp: a ficha leva à conversa do número (H107). */
    whatsapp: boolean;
}) {
    const [excluindo, setExcluindo] = useState(false);
    const numeros = [cliente.telefone, ...cliente.telefones_extras];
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
                acao={
                    <div className="flex flex-wrap gap-3">
                        <Link href={`/pdv?cliente=${cliente.id}`} className={classesDeBotao('principal')}>
                            Nova venda
                        </Link>
                        {whatsapp && (
                            <Link
                                href={`/whatsapp/mensagens?telefone=55${cliente.telefone}`}
                                className={classesDeBotao()}
                            >
                                Conversa no WhatsApp
                            </Link>
                        )}
                        {podeGerirDados && (
                            <>
                                <a href={`/clientes/${cliente.id}/exportacao`} download className={classesDeBotao()}>
                                    Exportar dados
                                </a>
                                <Botao variante="destrutivo" onClick={() => setExcluindo(true)}>
                                    Excluir dados
                                </Botao>
                            </>
                        )}
                    </div>
                }
            />
            <Confirmacao
                aberta={excluindo}
                aoMudar={setExcluindo}
                titulo={`Excluir os dados de ${cliente.nome}?`}
                confirmar="Excluir dados"
                cancelar="Manter dados"
                aoConfirmar={() => {
                    setExcluindo(false);
                    router.delete(`/clientes/${cliente.id}`);
                }}
            >
                <p>
                    Nome, telefone, CPF ou CNPJ e endereços somem e não voltam. As vendas continuam, sem os dados
                    pessoais. A exclusão fica registrada na auditoria.
                </p>
            </Confirmacao>
            <div className="grid grid-cols-1 gap-8 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <section aria-labelledby="telefones" className="flex flex-col gap-3 xl:col-span-2">
                    <h2 id="telefones" className="placa text-secao">
                        Telefones
                    </h2>
                    <Form
                        key={numeros.join()}
                        action={`/clientes/${cliente.id}/telefones`}
                        method="put"
                        options={{ preserveScroll: true }}
                        className="flex flex-col gap-4 bg-papel p-5"
                    >
                        {({ errors: erros, processing }) => (
                            <>
                                <FocoNoPrimeiroErro erros={erros} />
                                <fieldset className="grid grid-cols-1 gap-4 md:grid-cols-3">
                                    <legend className="sr-only">Até 3 telefones, um deles o principal</legend>
                                    {CAMPOS_DE_TELEFONE.map((campo, indice) => (
                                        <div key={campo} className="flex flex-col gap-2">
                                            <Campo
                                                rotulo={`Telefone ${indice + 1}`}
                                                name={campo}
                                                type="tel"
                                                inputMode="tel"
                                                autoComplete="off"
                                                defaultValue={numeros[indice] ? telefone(numeros[indice]) : ''}
                                                required={indice === 0}
                                                ajuda={indice === 0 ? undefined : 'Opcional.'}
                                                erro={erros[campo]}
                                            />
                                            <label className="flex min-h-11 items-center gap-2">
                                                <input
                                                    type="radio"
                                                    name="principal"
                                                    value={indice + 1}
                                                    defaultChecked={indice === 0}
                                                    className="size-5"
                                                />
                                                Principal
                                            </label>
                                        </div>
                                    ))}
                                </fieldset>
                                <p className="text-apoio text-chapa-suave">
                                    O principal vai na entrega e no WhatsApp. Os outros também acham o cliente na busca
                                    e nas mensagens.
                                </p>
                                <Botao type="submit" variante="principal" className="self-start" disabled={processing}>
                                    {processing ? 'Salvando…' : 'Salvar telefones'}
                                </Botao>
                            </>
                        )}
                    </Form>
                </section>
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
                <section aria-labelledby="compras" className="flex flex-col gap-3 xl:col-span-2">
                    <h2 id="compras" className="placa text-secao">
                        Compras
                    </h2>
                    {compras.length === 0 ? (
                        <Vazio titulo="Nenhuma compra ainda.">
                            As vendas com este cliente escolhido no PDV aparecem aqui.
                        </Vazio>
                    ) : (
                        <ul className="flex flex-col bg-papel">
                            {compras.map((compra) => (
                                <li
                                    key={compra.id}
                                    className="flex min-h-12 flex-wrap items-baseline justify-between gap-x-4 gap-y-1 border-b border-linha px-4 py-2 last:border-b-0"
                                >
                                    <Link href={`/vendas/${compra.id}`} className="font-semibold underline">
                                        Pedido {compra.numero}
                                    </Link>
                                    <span className="numeros text-chapa-suave">
                                        {data(compra.criada_no_aparelho_em)}, {hora(compra.criada_no_aparelho_em)}
                                    </span>
                                    <span className="numeros font-semibold">{reais(compra.total_centavos)}</span>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            </div>
        </>
    );
}

ClienteComEnderecos.layout = naRetaguarda;
