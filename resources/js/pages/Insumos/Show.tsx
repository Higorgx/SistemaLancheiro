import { Form, Head, Link } from '@inertiajs/react';

import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { data, hora, quantidade, reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';
import type { Insumo } from '@/pages/Insumos/Index';

interface Movimento {
    id: number;
    tipo: 'venda' | 'reversao_de_venda' | 'perda' | 'ajuste';
    quantidade_milesimos: number;
    saldo_anterior_milesimos: number;
    motivo: string | null;
    venda: string | null;
    usuario: string;
    quando: string;
}

const TIPOS: Record<Movimento['tipo'], string> = {
    venda: 'Venda',
    reversao_de_venda: 'Volta de venda',
    perda: 'Perda',
    ajuste: 'Ajuste',
};

function Lancamento({
    titulo,
    acao,
    campo,
    rotulo,
    ajuda,
    botao,
}: {
    titulo: string;
    acao: string;
    campo: 'quantidade' | 'saldo';
    rotulo: string;
    ajuda: string;
    botao: string;
}) {
    const id = titulo.toLowerCase().replace(/\s+/g, '-');
    return (
        <section aria-labelledby={id} className="flex flex-col gap-3">
            <h2 id={id} className="placa text-secao">
                {titulo}
            </h2>
            <Form
                action={acao}
                method="post"
                resetOnSuccess
                options={{ preserveScroll: true }}
                className="flex flex-col gap-4 bg-papel p-5"
            >
                {({ errors: erros, processing }) => (
                    <>
                        <FocoNoPrimeiroErro erros={erros} />
                        <Campo
                            rotulo={rotulo}
                            name={campo}
                            inputMode="decimal"
                            autoComplete="off"
                            required
                            ajuda={ajuda}
                            erro={erros[campo]}
                        />
                        <Campo
                            rotulo="Motivo"
                            name="motivo"
                            autoComplete="off"
                            maxLength={200}
                            required
                            erro={erros.motivo}
                        />
                        <Botao type="submit" variante="principal" className="self-start" disabled={processing}>
                            {botao}
                        </Botao>
                    </>
                )}
            </Form>
        </section>
    );
}

export default function MostrarInsumo({
    insumo,
    movimentos,
    pode_editar: podeEditar,
}: {
    insumo: Insumo;
    movimentos: Movimento[];
    pode_editar: boolean;
}) {
    const unidade = insumo.unidade;
    return (
        <>
            <Head title={insumo.nome} />
            <CabecalhoPagina
                titulo={insumo.nome}
                apoio={`Saldo ${quantidade(insumo.saldo_milesimos, unidade)}. Custo médio ${reais(insumo.custo_medio_centavos)}/${unidade}.`}
            />
            <p>
                <Link href="/insumos" className="underline underline-offset-4">
                    Voltar para Insumos
                </Link>
            </p>
            <div className="grid grid-cols-1 gap-8 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <section aria-labelledby="movimentos" className="flex flex-col gap-3">
                    <h2 id="movimentos" className="placa text-secao">
                        Movimentos
                    </h2>
                    {movimentos.length === 0 ? (
                        <Vazio titulo="Nenhum movimento ainda.">
                            Vendas, perdas e ajustes deste insumo aparecem aqui.
                        </Vazio>
                    ) : (
                        <ul className="flex flex-col bg-papel">
                            {movimentos.map((movimento) => {
                                const depois = movimento.saldo_anterior_milesimos + movimento.quantidade_milesimos;
                                return (
                                    <li
                                        key={movimento.id}
                                        className="flex flex-col gap-1 border-b border-linha px-4 py-3 last:border-b-0"
                                    >
                                        <div className="flex flex-wrap items-baseline justify-between gap-x-4">
                                            <span className="font-semibold">
                                                {TIPOS[movimento.tipo]}
                                                {movimento.venda && ` ${movimento.venda}`}
                                            </span>
                                            <span className="numeros font-semibold">
                                                {movimento.quantidade_milesimos > 0 ? '+' : ''}
                                                {quantidade(movimento.quantidade_milesimos, unidade)}
                                            </span>
                                        </div>
                                        <p className="numeros text-apoio text-chapa-suave">
                                            {`Saldo de ${quantidade(movimento.saldo_anterior_milesimos, unidade)} para ${quantidade(depois, unidade)}`}
                                        </p>
                                        {movimento.motivo && <p className="text-apoio">{movimento.motivo}</p>}
                                        <p className="text-apoio text-chapa-suave">
                                            {`${data(movimento.quando)} às ${hora(movimento.quando)}, por ${movimento.usuario}`}
                                        </p>
                                    </li>
                                );
                            })}
                        </ul>
                    )}
                </section>
                {podeEditar && (
                    <div className="flex flex-col gap-8">
                        <Lancamento
                            titulo="Registrar perda"
                            acao={`/insumos/${insumo.id}/perdas`}
                            campo="quantidade"
                            rotulo={`Quantidade perdida (${unidade})`}
                            ajuda="Vencido, queimado, caiu no chão."
                            botao="Registrar perda"
                        />
                        <Lancamento
                            titulo="Ajustar saldo"
                            acao={`/insumos/${insumo.id}/ajustes`}
                            campo="saldo"
                            rotulo={`Saldo novo (${unidade})`}
                            ajuda="O que existe de fato na loja."
                            botao="Ajustar saldo"
                        />
                    </div>
                )}
            </div>
        </>
    );
}

MostrarInsumo.layout = naRetaguarda;
