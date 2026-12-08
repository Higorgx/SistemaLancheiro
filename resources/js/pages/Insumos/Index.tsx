import { Form, Head, Link } from '@inertiajs/react';

import { Aviso, Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Vazio } from '@/components/ui';
import { quantidade, quantidadeNoCampo, reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

export interface Insumo {
    id: number;
    nome: string;
    unidade: string;
    custo_medio_centavos: number;
    saldo_milesimos: number;
    minimo_milesimos: number;
}

export const UNIDADES: Record<string, string> = {
    un: 'Unidade (un)',
    kg: 'Quilo (kg)',
    g: 'Grama (g)',
    l: 'Litro (l)',
    ml: 'Mililitro (ml)',
};

const CLASSE_SELECT =
    'min-h-11 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa hover:border-chapa focus-visible:border-azulejo';

function Editar({ insumo }: { insumo: Insumo }) {
    return (
        <details className="w-full">
            <summary className="cursor-pointer text-apoio underline underline-offset-4">Editar {insumo.nome}</summary>
            <Form
                action={`/insumos/${insumo.id}`}
                method="put"
                options={{ preserveScroll: true }}
                className="mt-3 flex flex-wrap items-end gap-3"
            >
                {({ errors: erros, processing }) => (
                    <>
                        <Campo
                            rotulo="Nome"
                            name="nome"
                            defaultValue={insumo.nome}
                            maxLength={120}
                            required
                            erro={erros.nome}
                        />
                        <Campo
                            rotulo={`Estoque mínimo (${insumo.unidade})`}
                            name="minimo"
                            inputMode="decimal"
                            defaultValue={quantidadeNoCampo(insumo.minimo_milesimos)}
                            erro={erros.minimo}
                        />
                        <Botao type="submit" disabled={processing}>
                            Salvar insumo
                        </Botao>
                    </>
                )}
            </Form>
        </details>
    );
}

export default function Insumos({
    insumos,
    insuficientes,
    pode_editar: podeEditar,
}: {
    insumos: Insumo[];
    insuficientes: number[];
    pode_editar: boolean;
}) {
    const emFalta = insumos.filter((insumo) => insuficientes.includes(insumo.id));
    return (
        <>
            <Head title="Insumos" />
            <CabecalhoPagina
                titulo="Insumos"
                apoio="O que a cozinha gasta. Saldo e custo médio mudam com compras, vendas, perdas e ajustes."
            />
            {emFalta.length > 0 && (
                <Aviso tom="atencao">
                    <strong>Estoque insuficiente:</strong> vendas baixaram além do saldo de{' '}
                    {emFalta
                        .map((insumo) => `${insumo.nome} (${quantidade(insumo.saldo_milesimos, insumo.unidade)})`)
                        .join(', ')}
                    . Registre a compra ou ajuste o saldo.
                </Aviso>
            )}
            <div className="grid grid-cols-1 gap-8 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <section aria-labelledby="insumos-da-loja" className="flex flex-col gap-3">
                    <h2 id="insumos-da-loja" className="placa text-secao">
                        Insumos da loja
                    </h2>
                    {insumos.length === 0 ? (
                        <Vazio titulo="Nenhum insumo ainda.">
                            Cadastre pão, carne e o que mais entra nos lanches para montar a ficha técnica.
                        </Vazio>
                    ) : (
                        <ul className="flex flex-col bg-papel">
                            {insumos.map((insumo) => (
                                <li
                                    key={insumo.id}
                                    className="flex flex-col gap-2 border-b border-linha px-4 py-3 last:border-b-0"
                                >
                                    <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
                                        <Link
                                            href={`/insumos/${insumo.id}`}
                                            className="font-semibold break-words underline underline-offset-4"
                                        >
                                            {insumo.nome}
                                        </Link>
                                        <dl className="flex flex-wrap gap-x-4 numeros text-chapa-suave">
                                            <div className="flex gap-1">
                                                <dt>Saldo</dt>
                                                <dd className="text-chapa">
                                                    {quantidade(insumo.saldo_milesimos, insumo.unidade)}
                                                </dd>
                                            </div>
                                            <div className="flex gap-1">
                                                <dt>Mínimo</dt>
                                                <dd>{quantidade(insumo.minimo_milesimos, insumo.unidade)}</dd>
                                            </div>
                                            <div className="flex gap-1">
                                                <dt>Custo médio</dt>
                                                <dd>
                                                    {reais(insumo.custo_medio_centavos)}/{insumo.unidade}
                                                </dd>
                                            </div>
                                        </dl>
                                    </div>
                                    {podeEditar && <Editar insumo={insumo} />}
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
                {podeEditar && (
                    <section aria-labelledby="novo-insumo" className="flex flex-col gap-3">
                        <h2 id="novo-insumo" className="placa text-secao">
                            Novo insumo
                        </h2>
                        <Form
                            action="/insumos"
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
                                    <label className="flex flex-col gap-1">
                                        <span className="font-semibold">Unidade</span>
                                        <select
                                            name="unidade"
                                            required
                                            defaultValue=""
                                            className={CLASSE_SELECT}
                                            aria-invalid={erros.unidade ? true : undefined}
                                        >
                                            <option value="" disabled>
                                                Escolha
                                            </option>
                                            {Object.entries(UNIDADES).map(([valor, rotulo]) => (
                                                <option key={valor} value={valor}>
                                                    {rotulo}
                                                </option>
                                            ))}
                                        </select>
                                        {erros.unidade && (
                                            <span role="alert" className="text-apoio text-ketchup">
                                                {erros.unidade}
                                            </span>
                                        )}
                                    </label>
                                    <Campo
                                        rotulo="Estoque mínimo"
                                        name="minimo"
                                        inputMode="decimal"
                                        autoComplete="off"
                                        placeholder="0"
                                        ajuda="Na unidade escolhida. Abaixo dele, a retaguarda avisa."
                                        erro={erros.minimo}
                                    />
                                    <Botao
                                        type="submit"
                                        variante="principal"
                                        className="self-start"
                                        disabled={processing}
                                    >
                                        {processing ? 'Cadastrando…' : 'Cadastrar insumo'}
                                    </Botao>
                                </>
                            )}
                        </Form>
                    </section>
                )}
            </div>
        </>
    );
}

Insumos.layout = naRetaguarda;
