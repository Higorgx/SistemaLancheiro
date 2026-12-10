import { Form, Head } from '@inertiajs/react';

import type { Catalogo } from '@/components/plataforma';
import { Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro, Selo } from '@/components/ui';
import { centavos, dinheiro, reais } from '@/formatos';
import { naPlataforma } from '@/layouts/Plataforma';

interface Plano {
    id: number;
    nome: string;
    preco_centavos: number;
    dias_de_teste: number;
    funcionalidades: string[];
    limites: { pessoas?: number };
    do_teste: boolean;
    ativo: boolean;
    lojas: number;
}

interface Desligada {
    chave: string;
    motivo: string;
    desde: string;
}

interface Props {
    planos: Plano[];
    desligadas: Desligada[];
    catalogo: Catalogo;
}

/** Formulário de plano: o mesmo para criar e para alterar. Preço em reais, enviado em centavos. */
function FormularioDoPlano({ plano, catalogo }: { plano?: Plano; catalogo: Catalogo }) {
    return (
        <Form
            action={plano ? `/plataforma/planos/${plano.id}` : '/plataforma/planos'}
            method={plano ? 'put' : 'post'}
            resetOnSuccess={!plano}
            options={{ preserveScroll: true }}
            transform={(dados) => ({
                ...dados,
                preco_centavos: centavos(String(dados.preco ?? '')) ?? -1,
                pessoas: dados.pessoas === '' ? null : Number(dados.pessoas),
                dias_de_teste: Number(dados.dias_de_teste),
            })}
            className="flex flex-col gap-4"
        >
            {({ errors, processing }) => (
                <>
                    <FocoNoPrimeiroErro erros={errors} />
                    <div className="grid gap-4 sm:grid-cols-3">
                        <Campo
                            rotulo="Nome"
                            name="nome"
                            required
                            maxLength={60}
                            defaultValue={plano?.nome}
                            erro={errors.nome}
                        />
                        <Campo
                            rotulo="Preço por mês (R$)"
                            name="preco"
                            inputMode="decimal"
                            required
                            defaultValue={plano ? dinheiro(plano.preco_centavos) : ''}
                            erro={errors.preco_centavos}
                        />
                        <Campo
                            rotulo="Dias de teste"
                            name="dias_de_teste"
                            type="number"
                            min={0}
                            max={90}
                            required
                            defaultValue={plano?.dias_de_teste ?? 14}
                            erro={errors.dias_de_teste}
                        />
                    </div>
                    <fieldset className="flex flex-col gap-2">
                        <legend className="mb-2 font-semibold">Funcionalidades</legend>
                        <div className="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
                            {catalogo.funcionalidades.map((item) => (
                                <label key={item.chave} className="flex min-h-11 items-center gap-3">
                                    <input
                                        type="checkbox"
                                        name="funcionalidades[]"
                                        value={item.chave}
                                        defaultChecked={plano?.funcionalidades.includes(item.chave)}
                                        className="size-5 accent-chapa"
                                    />
                                    {item.nome}
                                </label>
                            ))}
                        </div>
                        {errors.funcionalidades && (
                            <p role="alert" className="text-apoio text-ketchup">
                                {errors.funcionalidades}
                            </p>
                        )}
                    </fieldset>
                    <div className="grid gap-4 sm:grid-cols-3">
                        <Campo
                            rotulo="Pessoas com acesso"
                            name="pessoas"
                            type="number"
                            min={1}
                            ajuda="Em branco, sem limite."
                            defaultValue={plano?.limites.pessoas ?? ''}
                            erro={errors.pessoas}
                        />
                        <label className="flex min-h-11 items-center gap-2 self-end">
                            <input type="hidden" name="ativo" value="false" />
                            <input
                                type="checkbox"
                                name="ativo"
                                value="true"
                                defaultChecked={plano?.ativo ?? true}
                                className="size-5 accent-chapa"
                            />
                            Aberto para lojas novas
                        </label>
                    </div>
                    <Campo rotulo="Motivo" name="motivo" required maxLength={300} erro={errors.motivo} />
                    <Botao type="submit" variante="principal" className="self-start" disabled={processing}>
                        {plano ? 'Salvar plano' : 'Criar plano'}
                    </Botao>
                </>
            )}
        </Form>
    );
}

function Interruptor({ item, desligada }: { item: { chave: string; nome: string }; desligada?: Desligada }) {
    return (
        <li className="flex flex-col gap-2 border-b border-linha py-3">
            <div className="flex flex-wrap items-center gap-3">
                <span className="font-semibold">{item.nome}</span>
                {desligada ? (
                    <Selo estado="bloqueada">Desligada desde {desligada.desde}</Selo>
                ) : (
                    <Selo estado="feita">Ligada</Selo>
                )}
                {desligada && <span className="text-chapa-suave">{desligada.motivo}</span>}
            </div>
            <Form
                action={`/plataforma/interruptores/${item.chave}`}
                method="put"
                resetOnSuccess
                options={{ preserveScroll: true }}
                className="flex flex-wrap items-end gap-3"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="desligada" value={desligada ? 'false' : 'true'} />
                        <Campo
                            rotulo={`Motivo para ${desligada ? 'religar' : 'desligar'} ${item.nome}`}
                            name="motivo"
                            required
                            maxLength={300}
                            className="min-w-56 flex-1"
                            erro={errors.motivo}
                        />
                        <Botao type="submit" disabled={processing}>
                            {desligada ? 'Religar para todas' : 'Desligar para todas'}
                        </Botao>
                    </>
                )}
            </Form>
        </li>
    );
}

export default function Planos({ planos, desligadas, catalogo }: Props) {
    const nomeDa = (chave: string) => catalogo.funcionalidades.find((item) => item.chave === chave)?.nome ?? chave;
    return (
        <>
            <Head title="Planos" />
            <CabecalhoPagina
                titulo="Planos"
                apoio="O que cada plano libera e quanto custa. Mudar um plano vale na hora para as lojas dele; nenhum dado é apagado."
            />

            <ul className="flex max-w-5xl flex-col gap-4">
                {planos.map((plano) => (
                    <li key={plano.id} className="flex flex-col gap-3 rounded-ui bg-papel p-5">
                        <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1">
                            <h2 className="placa text-secao">{plano.nome}</h2>
                            <span className="numeros text-secao font-bold">{reais(plano.preco_centavos)}</span>
                            <span className="text-chapa-suave">por mês</span>
                            {plano.do_teste && <Selo estado="andamento">Plano do teste grátis</Selo>}
                            {!plano.ativo && <Selo estado="pendente">Fechado para lojas novas</Selo>}
                            <span className="numeros text-chapa-suave">
                                {plano.lojas === 1 ? '1 loja' : `${plano.lojas} lojas`}
                            </span>
                        </div>
                        <p>
                            {plano.funcionalidades.length === 0
                                ? 'Só o básico: PDV, caixa e cozinha.'
                                : plano.funcionalidades.map(nomeDa).join(', ')}
                            . {plano.limites.pessoas ? `Até ${plano.limites.pessoas} pessoas.` : 'Pessoas sem limite.'}
                        </p>
                        <details>
                            <summary className="min-h-11 cursor-pointer content-center font-semibold">
                                Alterar {plano.nome}
                            </summary>
                            <div className="pt-3">
                                <FormularioDoPlano plano={plano} catalogo={catalogo} />
                            </div>
                        </details>
                    </li>
                ))}
            </ul>

            <section aria-labelledby="novo-plano" className="flex max-w-5xl flex-col gap-4">
                <h2 id="novo-plano" className="placa text-secao">
                    Novo plano
                </h2>
                <div className="rounded-ui bg-papel p-5">
                    <FormularioDoPlano catalogo={catalogo} />
                </div>
            </section>

            <section aria-labelledby="interruptores" className="flex max-w-5xl flex-col gap-2">
                <h2 id="interruptores" className="placa text-secao">
                    Interruptor geral
                </h2>
                <p className="text-chapa-suave">
                    Desliga uma funcionalidade para todas as lojas, por exemplo quando um provedor sai do ar. Vale sobre
                    o plano e sobre as exceções.
                </p>
                <ul className="flex flex-col">
                    {catalogo.funcionalidades.map((item) => (
                        <Interruptor
                            key={item.chave}
                            item={item}
                            desligada={desligadas.find((desligada) => desligada.chave === item.chave)}
                        />
                    ))}
                </ul>
            </section>
        </>
    );
}

Planos.layout = naPlataforma;
