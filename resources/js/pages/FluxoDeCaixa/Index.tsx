import { Head, router, useForm } from '@inertiajs/react';
import { useId, useState, type FormEvent } from 'react';

import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { dia, reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';
import { hoje } from '@/pages/Contas/Index';
import { centavos } from '@/pages/Produtos/Index';

interface Dia {
    dia: string;
    vendas_centavos: number;
    recebimentos_centavos: number;
    pagamentos_centavos: number;
    despesas_centavos: number;
}

interface Despesa {
    id: number;
    categoria: string;
    descricao: string | null;
    valor_centavos: number;
    data: string;
}

interface Props {
    periodo: { de: string; ate: string };
    dias: Dia[];
    totais: { entradas_centavos: number; saidas_centavos: number; saldo_centavos: number };
    despesas: Despesa[];
    categorias: string[];
    pode_lancar: boolean;
}

function NovaDespesa({ categorias }: { categorias: string[] }) {
    const lista = useId();
    const formulario = useForm({ categoria: '', descricao: '', valor: '', data: hoje() });
    const erros = formulario.errors as Record<string, string>;
    const lancar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({ ...dados, valor_centavos: centavos(dados.valor) }));
        formulario.post('/despesas', { preserveScroll: true, onSuccess: () => formulario.reset('descricao', 'valor') });
    };
    return (
        <form onSubmit={lancar} className="flex flex-wrap items-end gap-3">
            <FocoNoPrimeiroErro erros={erros} />
            <Campo
                rotulo="Categoria"
                list={lista}
                value={formulario.data.categoria}
                onChange={(evento) => formulario.setData('categoria', evento.target.value)}
                required
                erro={erros.categoria}
            />
            <datalist id={lista}>
                {categorias.map((categoria) => (
                    <option key={categoria} value={categoria} />
                ))}
            </datalist>
            <Campo
                rotulo="Descrição (opcional)"
                value={formulario.data.descricao}
                onChange={(evento) => formulario.setData('descricao', evento.target.value)}
                erro={erros.descricao}
            />
            <Campo
                rotulo="Valor (R$)"
                inputMode="decimal"
                value={formulario.data.valor}
                onChange={(evento) => formulario.setData('valor', evento.target.value)}
                required
                erro={erros.valor_centavos}
            />
            <Campo
                rotulo="Data"
                type="date"
                value={formulario.data.data}
                onChange={(evento) => formulario.setData('data', evento.target.value)}
                required
                erro={erros.data}
            />
            <Botao type="submit" variante="principal" disabled={formulario.processing}>
                Lançar despesa
            </Botao>
        </form>
    );
}

/** Fluxo de caixa por período (H86, RF-20 CA4): entradas das vendas e contas, saídas das contas e despesas. */
export default function FluxoDeCaixa({ periodo, dias, totais, despesas, categorias, pode_lancar }: Props) {
    const [de, setDe] = useState(periodo.de);
    const [ate, setAte] = useState(periodo.ate);
    const filtrar = (evento: FormEvent) => {
        evento.preventDefault();
        router.get('/fluxo-de-caixa', { de, ate }, { preserveScroll: true });
    };
    return (
        <>
            <Head title="Fluxo de caixa" />
            <CabecalhoPagina titulo="Fluxo de caixa" apoio="O que entrou e saiu por dia, no período escolhido." />
            <div className="flex flex-col gap-8">
                <form onSubmit={filtrar} className="flex flex-wrap items-end gap-3">
                    <Campo rotulo="De" type="date" value={de} onChange={(evento) => setDe(evento.target.value)} />
                    <Campo rotulo="Até" type="date" value={ate} onChange={(evento) => setAte(evento.target.value)} />
                    <Botao type="submit">Ver período</Botao>
                </form>

                <dl className="grid max-w-2xl grid-cols-3 gap-4">
                    {[
                        ['Entradas', totais.entradas_centavos],
                        ['Saídas', totais.saidas_centavos],
                        ['Saldo', totais.saldo_centavos],
                    ].map(([rotulo, valor]) => (
                        <div key={rotulo} className="flex flex-col">
                            <dt className="text-chapa-suave">{rotulo}</dt>
                            <dd className={`numeros text-lg font-bold ${Number(valor) < 0 ? 'text-ketchup' : ''}`}>
                                {reais(Number(valor))}
                            </dd>
                        </div>
                    ))}
                </dl>

                {dias.length === 0 ? (
                    <Vazio titulo="Nenhum movimento no período." />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="numeros w-full max-w-4xl text-right">
                            <caption className="sr-only">Movimento por dia</caption>
                            <thead>
                                <tr className="border-b border-linha">
                                    <th className="py-2 text-left">Dia</th>
                                    <th>Vendas</th>
                                    <th>Contas recebidas</th>
                                    <th>Contas pagas</th>
                                    <th>Despesas</th>
                                    <th>Saldo do dia</th>
                                </tr>
                            </thead>
                            <tbody>
                                {dias.map((linha) => {
                                    const saldo =
                                        linha.vendas_centavos +
                                        linha.recebimentos_centavos -
                                        linha.pagamentos_centavos -
                                        linha.despesas_centavos;
                                    return (
                                        <tr key={linha.dia} className="border-b border-linha">
                                            <th scope="row" className="py-2 text-left font-normal">
                                                {dia(linha.dia)}
                                            </th>
                                            <td>{reais(linha.vendas_centavos)}</td>
                                            <td>{reais(linha.recebimentos_centavos)}</td>
                                            <td>{reais(linha.pagamentos_centavos)}</td>
                                            <td>{reais(linha.despesas_centavos)}</td>
                                            <td className={saldo < 0 ? 'text-ketchup' : ''}>{reais(saldo)}</td>
                                        </tr>
                                    );
                                })}
                            </tbody>
                        </table>
                    </div>
                )}

                <section aria-labelledby="despesas" className="flex flex-col gap-3">
                    <h2 id="despesas" className="placa text-secao">
                        Despesas do período
                    </h2>
                    {pode_lancar && <NovaDespesa categorias={categorias} />}
                    {despesas.length === 0 ? (
                        <Vazio titulo="Nenhuma despesa no período." />
                    ) : (
                        <ul aria-label="Despesas" className="flex max-w-2xl flex-col divide-y divide-linha">
                            {despesas.map((despesa) => (
                                <li key={despesa.id} className="flex justify-between gap-3 py-2">
                                    <span>
                                        <span className="numeros text-chapa-suave">{dia(despesa.data)}</span>{' '}
                                        {despesa.categoria}
                                        {despesa.descricao && (
                                            <span className="text-chapa-suave"> · {despesa.descricao}</span>
                                        )}
                                    </span>
                                    <span className="numeros">{reais(despesa.valor_centavos)}</span>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            </div>
        </>
    );
}

FluxoDeCaixa.layout = naRetaguarda;
