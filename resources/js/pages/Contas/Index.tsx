import { Head, Link, usePage, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { dia, reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';
import { CLASSE_SELECT } from '@/pages/Compras/Index';
import { centavos } from '@/pages/Produtos/Index';

export interface Conta {
    id: number;
    tipo: 'pagar' | 'receber';
    origem: string;
    valor_centavos: number;
    vencimento: string;
    status: 'aberta' | 'parcial' | 'quitada' | 'cancelada';
    parcela: number;
    parcelas: number;
    pago_centavos: number;
    motivo_do_cancelamento: string | null;
    /** Conta lançada por uma compra a prazo (H117). */
    compra_id: number | null;
    /** Fornecedor a quem a conta se deve (H148). */
    fornecedor_id: number | null;
    baixas: { valor_centavos: number; saldo_restante_centavos: number; pago_em: string }[];
}

interface Fornecedor {
    id: number;
    nome: string;
}

interface Props {
    contas: Conta[];
    fornecedores: Fornecedor[];
    pode_lancar: boolean;
}

const TIPOS = { pagar: 'A pagar', receber: 'A receber' } as const;
const STATUS = { aberta: 'Aberta', parcial: 'Paga em parte', quitada: 'Quitada', cancelada: 'Cancelada' } as const;

/** Nome que distingue a conta na tela: as parcelas do mesmo lançamento têm a mesma origem. */
function nome(conta: Conta): string {
    return conta.parcelas > 1 ? `${conta.origem} (parcela ${conta.parcela} de ${conta.parcelas})` : conta.origem;
}

/** Hoje no fuso do aparelho, no formato do campo de data. */
export function hoje(): string {
    const agora = new Date();
    return new Date(agora.getTime() - agora.getTimezoneOffset() * 60000).toISOString().slice(0, 10);
}

function DarBaixa({ conta }: { conta: Conta }) {
    const formulario = useForm({ valor: '', pago_em: hoje() });
    const erros = formulario.errors as Record<string, string>;
    const enviar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({ valor_centavos: centavos(dados.valor), pago_em: dados.pago_em }));
        formulario.post(`/contas/${conta.id}/baixas`, {
            preserveScroll: true,
            onSuccess: () => formulario.reset('valor'),
        });
    };
    return (
        <form onSubmit={enviar} className="mt-3 flex flex-col gap-3" noValidate>
            <Campo
                rotulo="Valor (R$)"
                name="valor"
                inputMode="decimal"
                autoComplete="off"
                value={formulario.data.valor}
                onChange={(evento) => formulario.setData('valor', evento.target.value)}
                required
                ajuda={`Saldo: ${reais(conta.valor_centavos - conta.pago_centavos)}.`}
                erro={erros.valor_centavos}
            />
            <Campo
                rotulo={conta.tipo === 'pagar' ? 'Pago em' : 'Recebido em'}
                name="pago_em"
                type="date"
                value={formulario.data.pago_em}
                onChange={(evento) => formulario.setData('pago_em', evento.target.value)}
                required
                erro={erros.pago_em}
            />
            <Botao type="submit" className="self-start" disabled={formulario.processing}>
                {formulario.processing ? 'Registrando…' : 'Registrar baixa'}
            </Botao>
        </form>
    );
}

function Cancelar({ conta }: { conta: Conta }) {
    const formulario = useForm({ motivo: '' });
    const enviar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.post(`/contas/${conta.id}/cancelamento`, { preserveScroll: true });
    };
    return (
        <form onSubmit={enviar} className="mt-3 flex flex-col gap-3" noValidate>
            <Campo
                rotulo="Motivo"
                name="motivo"
                autoComplete="off"
                value={formulario.data.motivo}
                onChange={(evento) => formulario.setData('motivo', evento.target.value)}
                maxLength={200}
                required
                ajuda="As baixas já feitas continuam no histórico."
                erro={formulario.errors.motivo}
            />
            <Botao type="submit" className="self-start" disabled={formulario.processing}>
                {formulario.processing ? 'Cancelando…' : 'Cancelar conta'}
            </Botao>
        </form>
    );
}

function Historico({ conta }: { conta: Conta }) {
    if (conta.baixas.length === 0 && !conta.motivo_do_cancelamento) return null;
    return (
        <ul className="flex flex-col gap-1 text-apoio text-chapa-suave" aria-label={`Histórico de ${nome(conta)}`}>
            {conta.baixas.map((baixa, indice) => (
                <li key={indice} className="numeros">
                    {`Baixa de ${reais(baixa.valor_centavos)} em ${dia(baixa.pago_em)}; restou ${reais(baixa.saldo_restante_centavos)}.`}
                </li>
            ))}
            {conta.motivo_do_cancelamento && <li>{`Cancelada: ${conta.motivo_do_cancelamento}`}</li>}
        </ul>
    );
}

function NovaConta({ fornecedores }: { fornecedores: Fornecedor[] }) {
    const formulario = useForm({
        tipo: 'pagar',
        fornecedor_id: '',
        origem: '',
        valor: '',
        vencimento: '',
        parcelas: '1',
    });
    const doFornecedor = formulario.data.tipo === 'pagar' && formulario.data.fornecedor_id !== '';
    const erros = formulario.errors as Record<string, string>;
    const enviar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({
            tipo: dados.tipo,
            fornecedor_id: dados.tipo === 'pagar' && dados.fornecedor_id ? Number(dados.fornecedor_id) : null,
            origem: dados.origem || null,
            valor_centavos: centavos(dados.valor),
            vencimento: dados.vencimento,
            parcelas: Number(dados.parcelas),
        }));
        formulario.post('/contas', {
            preserveScroll: true,
            onSuccess: () => formulario.reset('fornecedor_id', 'origem', 'valor', 'parcelas'),
        });
    };

    return (
        <form onSubmit={enviar} className="flex flex-col gap-4 bg-papel p-5" noValidate>
            <FocoNoPrimeiroErro erros={erros} />
            <fieldset className="flex flex-col gap-2">
                <legend className="font-semibold">Tipo</legend>
                <div className="flex flex-wrap gap-x-6 gap-y-2">
                    {(['pagar', 'receber'] as const).map((tipo) => (
                        <label key={tipo} className="flex min-h-11 items-center gap-2">
                            <input
                                type="radio"
                                name="tipo"
                                value={tipo}
                                checked={formulario.data.tipo === tipo}
                                onChange={() => formulario.setData('tipo', tipo)}
                            />
                            {TIPOS[tipo]}
                        </label>
                    ))}
                </div>
                {erros.tipo && <p className="text-apoio text-ketchup">{erros.tipo}</p>}
            </fieldset>
            {formulario.data.tipo === 'pagar' && fornecedores.length > 0 && (
                <div className="flex flex-col gap-1">
                    <label htmlFor="conta-fornecedor" className="font-semibold">
                        Fornecedor
                    </label>
                    <select
                        id="conta-fornecedor"
                        value={formulario.data.fornecedor_id}
                        onChange={(evento) => formulario.setData('fornecedor_id', evento.target.value)}
                        className={CLASSE_SELECT}
                        aria-invalid={erros.fornecedor_id ? true : undefined}
                    >
                        <option value="">Não é fornecedor (aluguel, luz…)</option>
                        {fornecedores.map((fornecedor) => (
                            <option key={fornecedor.id} value={fornecedor.id}>
                                {fornecedor.nome}
                            </option>
                        ))}
                    </select>
                    {erros.fornecedor_id && <p className="text-apoio text-ketchup">{erros.fornecedor_id}</p>}
                </div>
            )}
            <Campo
                rotulo={doFornecedor ? 'Descrição (opcional)' : 'Origem'}
                name="origem"
                autoComplete="off"
                value={formulario.data.origem}
                onChange={(evento) => formulario.setData('origem', evento.target.value)}
                maxLength={120}
                required={!doFornecedor}
                ajuda={
                    doFornecedor
                        ? 'Em branco, a conta leva o nome do fornecedor.'
                        : 'De onde vem a conta: cliente, aluguel, luz…'
                }
                erro={erros.origem}
            />
            <Campo
                rotulo="Valor total (R$)"
                name="valor"
                inputMode="decimal"
                autoComplete="off"
                value={formulario.data.valor}
                onChange={(evento) => formulario.setData('valor', evento.target.value)}
                required
                erro={erros.valor_centavos}
            />
            <Campo
                rotulo="Vencimento"
                name="vencimento"
                type="date"
                value={formulario.data.vencimento}
                onChange={(evento) => formulario.setData('vencimento', evento.target.value)}
                required
                ajuda="Com parcelas, é o vencimento da primeira; as outras vencem uma por mês."
                erro={erros.vencimento}
            />
            <Campo
                rotulo="Parcelas"
                name="parcelas"
                type="number"
                inputMode="numeric"
                min={1}
                max={60}
                value={formulario.data.parcelas}
                onChange={(evento) => formulario.setData('parcelas', evento.target.value)}
                required
                erro={erros.parcelas}
            />
            <Botao type="submit" variante="principal" className="self-start" disabled={formulario.processing}>
                {formulario.processing ? 'Lançando…' : 'Lançar conta'}
            </Botao>
        </form>
    );
}

export default function Contas({ contas, fornecedores, pode_lancar }: Props) {
    // Compra e fornecedor só abrem para quem mexe no estoque; o Contador vê a origem sem link.
    const veEstoque = usePage().props.auth.permissoes.includes('estoque_editar');
    return (
        <>
            <Head title="Contas" />
            <CabecalhoPagina titulo="Contas" apoio="O que a loja tem a pagar e a receber, por vencimento." />
            <div className="grid grid-cols-1 gap-8 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <section aria-labelledby="contas-da-loja" className="flex flex-col gap-3">
                    <h2 id="contas-da-loja" className="placa text-secao">
                        Contas da loja
                    </h2>
                    {contas.length === 0 ? (
                        <Vazio titulo="Nenhuma conta lançada.">
                            {pode_lancar
                                ? 'Lance o aluguel, o boleto do fornecedor ou o que um cliente ficou devendo.'
                                : 'Quando a loja lançar contas, elas aparecem aqui.'}
                        </Vazio>
                    ) : (
                        <ul className="flex flex-col bg-papel" aria-label="Contas por vencimento">
                            {contas.map((conta) => (
                                <li
                                    key={conta.id}
                                    id={`conta-${conta.id}`}
                                    className="flex flex-col gap-2 border-b border-linha px-4 py-3 last:border-b-0"
                                >
                                    <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
                                        <span className="flex min-w-0 flex-col">
                                            <span className="font-semibold break-words">
                                                {!veEstoque ? (
                                                    conta.origem
                                                ) : conta.compra_id ? (
                                                    <Link
                                                        href={`/compras#compra-${conta.compra_id}`}
                                                        className="underline"
                                                    >
                                                        {conta.origem}
                                                    </Link>
                                                ) : conta.fornecedor_id ? (
                                                    <Link
                                                        href={`/fornecedores/${conta.fornecedor_id}`}
                                                        className="underline"
                                                    >
                                                        {conta.origem}
                                                    </Link>
                                                ) : (
                                                    conta.origem
                                                )}
                                            </span>
                                            <span className="text-apoio text-chapa-suave">
                                                {TIPOS[conta.tipo]}
                                                {conta.parcelas > 1 &&
                                                    `, parcela ${conta.parcela} de ${conta.parcelas}`}
                                                {`, ${STATUS[conta.status].toLowerCase()}`}
                                            </span>
                                        </span>
                                        <span className="flex flex-wrap gap-x-4">
                                            <span className="numeros">Vence {dia(conta.vencimento)}</span>
                                            <span className="numeros font-semibold">{reais(conta.valor_centavos)}</span>
                                        </span>
                                    </div>
                                    {conta.status === 'parcial' && (
                                        <p className="numeros text-apoio">
                                            {`Pago ${reais(conta.pago_centavos)}; saldo ${reais(conta.valor_centavos - conta.pago_centavos)}.`}
                                        </p>
                                    )}
                                    <Historico conta={conta} />
                                    {pode_lancar && (conta.status === 'aberta' || conta.status === 'parcial') && (
                                        <div className="flex flex-wrap gap-x-6 gap-y-2">
                                            <details>
                                                <summary className="cursor-pointer text-apoio underline underline-offset-4">
                                                    {`Dar baixa em ${nome(conta)}`}
                                                </summary>
                                                <DarBaixa conta={conta} />
                                            </details>
                                            <details>
                                                <summary className="cursor-pointer text-apoio underline underline-offset-4">
                                                    {`Cancelar ${nome(conta)}`}
                                                </summary>
                                                <Cancelar conta={conta} />
                                            </details>
                                        </div>
                                    )}
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
                {pode_lancar && (
                    <section aria-labelledby="nova-conta" className="flex flex-col gap-3">
                        <h2 id="nova-conta" className="placa text-secao">
                            Nova conta
                        </h2>
                        <NovaConta fornecedores={fornecedores} />
                    </section>
                )}
            </div>
        </>
    );
}

Contas.layout = naRetaguarda;
