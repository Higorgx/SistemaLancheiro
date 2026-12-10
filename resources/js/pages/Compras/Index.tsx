import { Head, Link, useForm, usePage } from '@inertiajs/react';
import { Plus, Trash2 } from 'lucide-react';
import type { FormEvent } from 'react';

import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { data, dia, hora, quantidade, quantidadeNoCampo, reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';
import { centavos } from '@/pages/Produtos/Index';

interface ItemDaCompra {
    insumo: string;
    unidade: string;
    quantidade_milesimos: number;
    custo_unitario_centavos: number;
}

interface Compra {
    id: number;
    fornecedor: string;
    usuario: string;
    total_centavos: number;
    recebida_em: string;
    itens: ItemDaCompra[];
    conta_id: number | null;
    vencimento: string | null;
}

interface Opcao {
    id: number;
    nome: string;
}

interface Insumo extends Opcao {
    unidade: string;
    falta_milesimos: number;
    custo_centavos: number;
}

const CLASSE_SELECT =
    'min-h-11 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa hover:border-chapa focus-visible:border-azulejo';

/** Quantidade digitada ("2,5") em milésimos, para a prévia do total; texto inválido conta zero. */
function milesimos(texto: string): number {
    const numero = Number(texto.trim().replace(',', '.'));
    return Number.isFinite(numero) && numero > 0 ? Math.round(numero * 1000) : 0;
}

function NovaCompra({ fornecedores, insumos }: { fornecedores: Opcao[]; insumos: Insumo[] }) {
    const linhaNova = () => ({ insumo_id: insumos[0]?.id ?? 0, quantidade: '', custo: '' });
    // Vindo do aviso de estoque baixo (?repor=1): os insumos abaixo do mínimo já na lista, com o que
    // falta e o custo médio de sugestão (H114).
    const repor = new URL(usePage().url, window.location.origin).searchParams.has('repor');
    const baixos = repor ? insumos.filter((insumo) => insumo.falta_milesimos > 0) : [];
    const formulario = useForm({
        fornecedor_id: fornecedores[0]?.id ?? 0,
        a_prazo: false,
        vencimento: '',
        itens:
            baixos.length > 0
                ? baixos.map((insumo) => ({
                      insumo_id: insumo.id,
                      quantidade: quantidadeNoCampo(insumo.falta_milesimos),
                      custo:
                          insumo.custo_centavos > 0 ? (insumo.custo_centavos / 100).toFixed(2).replace('.', ',') : '',
                  }))
                : [linhaNova()],
    });
    const erros = formulario.errors as Record<string, string>;
    const lista = formulario.data.itens;
    const unidade = (id: number) => insumos.find((insumo) => insumo.id === id)?.unidade ?? '';
    const mudar = (indice: number, mudanca: Partial<(typeof lista)[number]>) =>
        formulario.setData(
            'itens',
            lista.map((item, outro) => (outro === indice ? { ...item, ...mudanca } : item)),
        );
    const total = lista.reduce(
        (soma, item) => soma + Math.round((milesimos(item.quantidade) * (centavos(item.custo) ?? 0)) / 1000),
        0,
    );
    const enviar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({
            fornecedor_id: dados.fornecedor_id,
            vencimento: dados.a_prazo ? dados.vencimento : null,
            itens: dados.itens.map((item) => ({
                insumo_id: item.insumo_id,
                quantidade: item.quantidade,
                custo_unitario_centavos: centavos(item.custo),
            })),
        }));
        formulario.post('/compras', {
            preserveScroll: true,
            onSuccess: () =>
                formulario.setData({ ...formulario.data, itens: [linhaNova()], a_prazo: false, vencimento: '' }),
        });
    };

    return (
        <form onSubmit={enviar} aria-label="Nova compra" className="flex flex-col gap-4 bg-papel p-5">
            <FocoNoPrimeiroErro erros={erros} />
            <div className="flex flex-col gap-1">
                <label htmlFor="compra-fornecedor" className="font-semibold">
                    Fornecedor
                </label>
                <select
                    id="compra-fornecedor"
                    value={formulario.data.fornecedor_id}
                    onChange={(evento) => formulario.setData('fornecedor_id', Number(evento.target.value))}
                    className={CLASSE_SELECT}
                    aria-invalid={erros.fornecedor_id ? true : undefined}
                >
                    {fornecedores.map((fornecedor) => (
                        <option key={fornecedor.id} value={fornecedor.id}>
                            {fornecedor.nome}
                        </option>
                    ))}
                </select>
                {erros.fornecedor_id && (
                    <span role="alert" className="text-apoio text-ketchup">
                        {erros.fornecedor_id}
                    </span>
                )}
            </div>
            <fieldset className="flex flex-col gap-3">
                <legend className="mb-1 font-semibold">Itens recebidos</legend>
                {lista.map((item, indice) => (
                    <div key={indice} className="flex flex-wrap items-end gap-3">
                        <div className="flex min-w-40 flex-1 flex-col gap-1">
                            <label htmlFor={`compra-item-${indice}`} className="font-semibold">
                                {`Insumo ${indice + 1}`}
                            </label>
                            <select
                                id={`compra-item-${indice}`}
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
                            rotulo={`Quantidade do item ${indice + 1} (${unidade(item.insumo_id)})`}
                            className="w-36"
                            inputMode="decimal"
                            autoComplete="off"
                            value={item.quantidade}
                            onChange={(evento) => mudar(indice, { quantidade: evento.target.value })}
                            required
                        />
                        <Campo
                            rotulo={`Custo por ${unidade(item.insumo_id)} do item ${indice + 1} (R$)`}
                            className="w-36"
                            inputMode="decimal"
                            autoComplete="off"
                            placeholder="0,00"
                            value={item.custo}
                            onChange={(evento) => mudar(indice, { custo: evento.target.value })}
                            required
                        />
                        <Botao
                            aria-label={`Tirar o item ${indice + 1}`}
                            className="size-11 px-0"
                            disabled={lista.length === 1}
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
            </fieldset>
            {erros.itens && (
                <p role="alert" className="text-apoio text-ketchup">
                    {erros.itens}
                </p>
            )}
            <fieldset className="flex flex-col gap-2">
                <legend className="mb-1 font-semibold">Pagamento</legend>
                <div className="flex flex-wrap gap-x-6 gap-y-2">
                    <label className="flex min-h-11 items-center gap-2">
                        <input
                            type="radio"
                            name="pagamento-da-compra"
                            checked={!formulario.data.a_prazo}
                            onChange={() => formulario.setData('a_prazo', false)}
                        />
                        Pago agora
                    </label>
                    <label className="flex min-h-11 items-center gap-2">
                        <input
                            type="radio"
                            name="pagamento-da-compra"
                            checked={formulario.data.a_prazo}
                            onChange={() => formulario.setData('a_prazo', true)}
                        />
                        A prazo
                    </label>
                </div>
                {formulario.data.a_prazo && (
                    <Campo
                        rotulo="Vencimento"
                        type="date"
                        className="w-48"
                        required
                        value={formulario.data.vencimento}
                        onChange={(evento) => formulario.setData('vencimento', evento.target.value)}
                        ajuda="Vira uma conta a pagar do fornecedor."
                        erro={erros.vencimento}
                    />
                )}
            </fieldset>
            <div className="flex flex-wrap items-center justify-between gap-3">
                <Botao onClick={() => formulario.setData('itens', [...lista, linhaNova()])}>
                    <Plus aria-hidden className="size-5" />
                    Adicionar item
                </Botao>
                <p className="numeros">
                    Total <strong>{reais(total)}</strong>
                </p>
            </div>
            <Botao type="submit" variante="principal" className="self-start" disabled={formulario.processing}>
                {formulario.processing ? 'Confirmando…' : 'Confirmar entrada'}
            </Botao>
        </form>
    );
}

export default function Compras({
    compras,
    fornecedores,
    insumos,
}: {
    compras: Compra[];
    fornecedores: Opcao[];
    insumos: Insumo[];
}) {
    return (
        <>
            <Head title="Compras" />
            <CabecalhoPagina
                titulo="Compras"
                apoio="Mercadoria recebida. Confirmar a entrada soma ao saldo e recalcula o custo médio."
            />
            <div className="grid grid-cols-1 gap-8 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <section aria-labelledby="compras-recebidas" className="flex flex-col gap-3">
                    <h2 id="compras-recebidas" className="placa text-secao">
                        Compras recebidas
                    </h2>
                    {compras.length === 0 ? (
                        <Vazio titulo="Nenhuma compra ainda.">
                            Registre a mercadoria quando ela chegar, com a quantidade e o custo de cada item.
                        </Vazio>
                    ) : (
                        <ul className="flex flex-col bg-papel">
                            {compras.map((compra) => (
                                <li
                                    key={compra.id}
                                    id={`compra-${compra.id}`}
                                    className="flex flex-col gap-2 border-b border-linha px-4 py-3 last:border-b-0"
                                >
                                    <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
                                        <span className="font-semibold break-words">{compra.fornecedor}</span>
                                        <span className="numeros font-semibold">{reais(compra.total_centavos)}</span>
                                    </div>
                                    <p className="text-apoio text-chapa-suave">
                                        {`${data(compra.recebida_em)} às ${hora(compra.recebida_em)}, por ${compra.usuario}`}
                                    </p>
                                    {compra.conta_id && compra.vencimento && (
                                        <p className="text-apoio">
                                            A prazo, vence <span className="numeros">{dia(compra.vencimento)}</span>.{' '}
                                            <Link
                                                href={`/contas#conta-${compra.conta_id}`}
                                                className="font-semibold underline"
                                            >
                                                Ver a conta a pagar
                                            </Link>
                                        </p>
                                    )}
                                    <ul className="flex flex-col gap-1 text-apoio">
                                        {compra.itens.map((item, indice) => (
                                            <li key={indice} className="flex flex-wrap justify-between gap-x-4">
                                                <span>{item.insumo}</span>
                                                <span className="numeros text-chapa-suave">
                                                    {`${quantidade(item.quantidade_milesimos, item.unidade)} a ${reais(item.custo_unitario_centavos)}/${item.unidade}`}
                                                </span>
                                            </li>
                                        ))}
                                    </ul>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
                <section aria-labelledby="nova-compra" className="flex flex-col gap-3">
                    <h2 id="nova-compra" className="placa text-secao">
                        Nova compra
                    </h2>
                    {fornecedores.length === 0 || insumos.length === 0 ? (
                        <Vazio
                            titulo={fornecedores.length === 0 ? 'Cadastre um fornecedor.' : 'Cadastre um insumo.'}
                            acao={
                                <Link
                                    href={fornecedores.length === 0 ? '/fornecedores' : '/insumos'}
                                    className="underline underline-offset-4"
                                >
                                    {fornecedores.length === 0 ? 'Ir para Fornecedores' : 'Ir para Insumos'}
                                </Link>
                            }
                        >
                            A compra liga os insumos recebidos a um fornecedor.
                        </Vazio>
                    ) : (
                        <NovaCompra fornecedores={fornecedores} insumos={insumos} />
                    )}
                </section>
            </div>
        </>
    );
}

Compras.layout = naRetaguarda;
