import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { dia, reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';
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
}

interface Props {
    contas: Conta[];
    pode_lancar: boolean;
}

const TIPOS = { pagar: 'A pagar', receber: 'A receber' } as const;
const STATUS = { aberta: 'Aberta', parcial: 'Paga em parte', quitada: 'Quitada', cancelada: 'Cancelada' } as const;

function NovaConta() {
    const formulario = useForm({ tipo: 'pagar', origem: '', valor: '', vencimento: '', parcelas: '1' });
    const erros = formulario.errors as Record<string, string>;
    const enviar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({
            tipo: dados.tipo,
            origem: dados.origem,
            valor_centavos: centavos(dados.valor),
            vencimento: dados.vencimento,
            parcelas: Number(dados.parcelas),
        }));
        formulario.post('/contas', {
            preserveScroll: true,
            onSuccess: () => formulario.reset('origem', 'valor', 'parcelas'),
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
            <Campo
                rotulo="Origem"
                name="origem"
                autoComplete="off"
                value={formulario.data.origem}
                onChange={(evento) => formulario.setData('origem', evento.target.value)}
                maxLength={120}
                required
                ajuda="De onde vem a conta: fornecedor, cliente, aluguel…"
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

export default function Contas({ contas, pode_lancar }: Props) {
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
                                    className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 border-b border-linha px-4 py-3 last:border-b-0"
                                >
                                    <span className="flex min-w-0 flex-col">
                                        <span className="font-semibold break-words">{conta.origem}</span>
                                        <span className="text-apoio text-chapa-suave">
                                            {TIPOS[conta.tipo]}
                                            {conta.parcelas > 1 && `, parcela ${conta.parcela} de ${conta.parcelas}`}
                                            {`, ${STATUS[conta.status].toLowerCase()}`}
                                        </span>
                                    </span>
                                    <span className="flex flex-wrap gap-x-4">
                                        <span className="numeros">Vence {dia(conta.vencimento)}</span>
                                        <span className="numeros font-semibold">{reais(conta.valor_centavos)}</span>
                                    </span>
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
                        <NovaConta />
                    </section>
                )}
            </div>
        </>
    );
}

Contas.layout = naRetaguarda;
