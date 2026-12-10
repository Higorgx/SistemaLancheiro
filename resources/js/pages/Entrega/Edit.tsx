import { Form, Head, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { TempoDeEntrega, type PerfilDeTransito, type Tempos } from '@/components/tempo-de-entrega';
import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { dinheiro, reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';
import { centavos } from '@/pages/Produtos/Index';

interface Configuracao {
    regra_de_entrega: 'fixa' | 'bairro' | 'distancia' | null;
    taxa_fixa_centavos: number;
    latitude: number | null;
    longitude: number | null;
    tempo_estimado_minutos: number;
    pedido_minimo_centavos: number;
}

interface Props {
    configuracao: Configuracao;
    bairros: { id: number; bairro: string; valor_centavos: number }[];
    faixas: { id: number; ate_metros: number; valor_centavos: number }[];
    entregadores: { id: number; nome: string; telefone: string | null; ativo: boolean }[];
    tempos: Tempos;
    perfis_de_transito: PerfilDeTransito[];
    pode_mudar_regra: boolean;
}

const REGRAS = [
    { valor: '', nome: 'Não faço entrega' },
    { valor: 'fixa', nome: 'Taxa fixa' },
    { valor: 'bairro', nome: 'Por bairro' },
    { valor: 'distancia', nome: 'Por distância' },
] as const;

function RegraDaLoja({ configuracao }: { configuracao: Configuracao }) {
    const formulario = useForm({
        regra_de_entrega: configuracao.regra_de_entrega ?? '',
        taxa_fixa: dinheiro(configuracao.taxa_fixa_centavos),
        latitude: configuracao.latitude?.toString() ?? '',
        longitude: configuracao.longitude?.toString() ?? '',
        tempo_estimado_minutos: String(configuracao.tempo_estimado_minutos),
        pedido_minimo: configuracao.pedido_minimo_centavos ? dinheiro(configuracao.pedido_minimo_centavos) : '',
    });
    const erros = formulario.errors as Record<string, string>;
    const salvar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.transform((dados) => ({
            regra_de_entrega: dados.regra_de_entrega || null,
            taxa_fixa_centavos: centavos(dados.taxa_fixa) ?? 0,
            latitude: dados.latitude ? Number(dados.latitude.replace(',', '.')) : null,
            longitude: dados.longitude ? Number(dados.longitude.replace(',', '.')) : null,
            tempo_estimado_minutos: Number(dados.tempo_estimado_minutos),
            pedido_minimo_centavos: centavos(dados.pedido_minimo) ?? 0,
        }));
        formulario.put('/entrega', { preserveScroll: true });
    };
    const regra = formulario.data.regra_de_entrega;
    return (
        <form onSubmit={salvar} className="flex max-w-xl flex-col gap-4">
            <FocoNoPrimeiroErro erros={erros} />
            <fieldset className="flex flex-col gap-2">
                <legend className="mb-2 font-semibold">Regra da taxa de entrega</legend>
                {REGRAS.map((opcao) => (
                    <label key={opcao.valor} className="flex min-h-11 items-center gap-2">
                        <input
                            type="radio"
                            name="regra_de_entrega"
                            checked={regra === opcao.valor}
                            onChange={() => formulario.setData('regra_de_entrega', opcao.valor)}
                        />
                        {opcao.nome}
                    </label>
                ))}
                {erros.regra_de_entrega && <p className="text-ketchup">{erros.regra_de_entrega}</p>}
            </fieldset>
            {regra === 'fixa' && (
                <Campo
                    rotulo="Taxa fixa (R$)"
                    inputMode="decimal"
                    value={formulario.data.taxa_fixa}
                    onChange={(evento) => formulario.setData('taxa_fixa', evento.target.value)}
                    erro={erros.taxa_fixa_centavos}
                />
            )}
            {regra === 'distancia' && (
                <div className="grid grid-cols-2 gap-3">
                    <Campo
                        rotulo="Latitude da loja"
                        inputMode="decimal"
                        value={formulario.data.latitude}
                        onChange={(evento) => formulario.setData('latitude', evento.target.value)}
                        erro={erros.latitude}
                        ajuda="Ex.: -23.550520"
                    />
                    <Campo
                        rotulo="Longitude da loja"
                        inputMode="decimal"
                        value={formulario.data.longitude}
                        onChange={(evento) => formulario.setData('longitude', evento.target.value)}
                        erro={erros.longitude}
                        ajuda="Ex.: -46.633309"
                    />
                </div>
            )}
            {regra !== '' && (
                <Campo
                    rotulo="Pedido mínimo para entrega (R$)"
                    ajuda="Vale para o cardápio digital. Em branco, sem mínimo; retirada e mesa não têm."
                    inputMode="decimal"
                    placeholder="0,00"
                    value={formulario.data.pedido_minimo}
                    onChange={(evento) => formulario.setData('pedido_minimo', evento.target.value)}
                    erro={erros.pedido_minimo_centavos}
                />
            )}
            <Campo
                rotulo="Preparo enquanto não há pedidos para medir (minutos)"
                ajuda="Depois de 10 pedidos prontos em 30 dias, vale o preparo médio medido."
                type="number"
                min={1}
                max={120}
                value={formulario.data.tempo_estimado_minutos}
                onChange={(evento) => formulario.setData('tempo_estimado_minutos', evento.target.value)}
                erro={erros.tempo_estimado_minutos}
            />
            <Botao type="submit" variante="principal" className="self-start" disabled={formulario.processing}>
                Salvar entrega
            </Botao>
        </form>
    );
}

function Remover({ rota, rotulo }: { rota: string; rotulo: string }) {
    return (
        <Botao variante="destrutivo" onClick={() => router.delete(rota, { preserveScroll: true })}>
            {rotulo}
        </Botao>
    );
}

export default function Entrega({
    configuracao,
    bairros,
    faixas,
    entregadores,
    tempos,
    perfis_de_transito,
    pode_mudar_regra,
}: Props) {
    return (
        <>
            <Head title="Entrega" />
            <CabecalhoPagina titulo="Entrega" apoio="Taxa, tempo estimado e entregadores do delivery próprio." />
            <div className="flex flex-col gap-10">
                {pode_mudar_regra && (
                    <section aria-labelledby="regra" className="flex flex-col gap-4">
                        <h2 id="regra" className="placa text-secao">
                            Taxa e preparo
                        </h2>
                        <RegraDaLoja configuracao={configuracao} />
                    </section>
                )}
                {pode_mudar_regra && (
                    <section aria-labelledby="tempo" className="flex flex-col gap-4">
                        <h2 id="tempo" className="placa text-secao">
                            Tempo de entrega
                        </h2>
                        <TempoDeEntrega
                            tempos={tempos}
                            perfis={perfis_de_transito}
                            lojaLocalizada={configuracao.latitude !== null && configuracao.longitude !== null}
                        />
                    </section>
                )}
                {pode_mudar_regra && configuracao.regra_de_entrega === 'bairro' && (
                    <section aria-labelledby="bairros" className="flex max-w-xl flex-col gap-3">
                        <h2 id="bairros" className="placa text-secao">
                            Bairros atendidos
                        </h2>
                        {bairros.length === 0 && <Vazio titulo="Nenhum bairro ainda." />}
                        <ul className="flex flex-col">
                            {bairros.map((taxa) => (
                                <li
                                    key={taxa.id}
                                    className="flex items-center justify-between gap-3 border-b border-linha py-2"
                                >
                                    <span>{taxa.bairro}</span>
                                    <span className="numeros">{reais(taxa.valor_centavos)}</span>
                                    <Remover rota={`/taxas-por-bairro/${taxa.id}`} rotulo={`Remover ${taxa.bairro}`} />
                                </li>
                            ))}
                        </ul>
                        <Form
                            action="/taxas-por-bairro"
                            method="post"
                            transform={(dados) => ({ ...dados, valor_centavos: centavos(String(dados.valor ?? '')) })}
                            options={{ preserveScroll: true }}
                            resetOnSuccess
                            className="flex flex-wrap items-end gap-3"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <Campo rotulo="Bairro" name="bairro" erro={errors.bairro} />
                                    <Campo
                                        rotulo="Taxa (R$)"
                                        name="valor"
                                        inputMode="decimal"
                                        erro={errors.valor_centavos}
                                    />
                                    <Botao type="submit" disabled={processing}>
                                        Incluir bairro
                                    </Botao>
                                </>
                            )}
                        </Form>
                    </section>
                )}
                {pode_mudar_regra && configuracao.regra_de_entrega === 'distancia' && (
                    <section aria-labelledby="faixas" className="flex max-w-xl flex-col gap-3">
                        <h2 id="faixas" className="placa text-secao">
                            Faixas de distância
                        </h2>
                        <p className="text-chapa-suave">
                            Distância em linha reta da loja até a localização que o cliente compartilha.
                        </p>
                        {faixas.length === 0 && <Vazio titulo="Nenhuma faixa ainda." />}
                        <ul className="flex flex-col">
                            {faixas.map((faixa) => (
                                <li
                                    key={faixa.id}
                                    className="flex items-center justify-between gap-3 border-b border-linha py-2"
                                >
                                    <span className="numeros">
                                        até {(faixa.ate_metros / 1000).toLocaleString('pt-BR')} km
                                    </span>
                                    <span className="numeros">{reais(faixa.valor_centavos)}</span>
                                    <Remover rota={`/faixas-de-distancia/${faixa.id}`} rotulo="Remover faixa" />
                                </li>
                            ))}
                        </ul>
                        <Form
                            action="/faixas-de-distancia"
                            method="post"
                            transform={(dados) => ({
                                ate_metros: Math.round(Number(String(dados.ate_km ?? '').replace(',', '.')) * 1000),
                                valor_centavos: centavos(String(dados.valor ?? '')),
                            })}
                            options={{ preserveScroll: true }}
                            resetOnSuccess
                            className="flex flex-wrap items-end gap-3"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <Campo
                                        rotulo="Até (km)"
                                        name="ate_km"
                                        inputMode="decimal"
                                        erro={errors.ate_metros}
                                    />
                                    <Campo
                                        rotulo="Taxa (R$)"
                                        name="valor"
                                        inputMode="decimal"
                                        erro={errors.valor_centavos}
                                    />
                                    <Botao type="submit" disabled={processing}>
                                        Incluir faixa
                                    </Botao>
                                </>
                            )}
                        </Form>
                    </section>
                )}
                <section aria-labelledby="entregadores" className="flex max-w-xl flex-col gap-3">
                    <h2 id="entregadores" className="placa text-secao">
                        Entregadores
                    </h2>
                    {entregadores.length === 0 && <Vazio titulo="Nenhum entregador ainda." />}
                    <ul className="flex flex-col">
                        {entregadores.map((entregador) => (
                            <li
                                key={entregador.id}
                                className="flex items-center justify-between gap-3 border-b border-linha py-2"
                            >
                                <span className={entregador.ativo ? '' : 'text-chapa-suave line-through'}>
                                    {entregador.nome}
                                </span>
                                <Botao
                                    onClick={() =>
                                        router.put(
                                            `/entregadores/${entregador.id}`,
                                            {
                                                nome: entregador.nome,
                                                telefone: entregador.telefone,
                                                ativo: !entregador.ativo,
                                            },
                                            { preserveScroll: true },
                                        )
                                    }
                                >
                                    {entregador.ativo ? `Desativar ${entregador.nome}` : `Reativar ${entregador.nome}`}
                                </Botao>
                            </li>
                        ))}
                    </ul>
                    <Form
                        action="/entregadores"
                        method="post"
                        options={{ preserveScroll: true }}
                        resetOnSuccess
                        className="flex flex-wrap items-end gap-3"
                    >
                        {({ errors, processing }) => (
                            <>
                                <Campo rotulo="Nome do entregador" name="nome" erro={errors.nome} />
                                <Campo rotulo="Telefone" name="telefone" type="tel" erro={errors.telefone} />
                                <Botao type="submit" disabled={processing}>
                                    Incluir entregador
                                </Botao>
                            </>
                        )}
                    </Form>
                </section>
            </div>
        </>
    );
}

Entrega.layout = naRetaguarda;
