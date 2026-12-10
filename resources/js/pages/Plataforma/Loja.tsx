import type { FormDataConvertible } from '@inertiajs/core';
import { Form, Head, usePage } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';

import {
    CAMPO_ESCOLHA,
    type Catalogo,
    ESTADOS,
    type Registro,
    type Saude,
    SeloDeSaude,
    TabelaDeAuditoria,
} from '@/components/plataforma';
import { Botao, CabecalhoPagina, Campo, Selo, Vazio } from '@/components/ui';
import { centavos, reais } from '@/formatos';
import { naPlataforma } from '@/layouts/Plataforma';

interface DiaDeUso {
    dia: string;
    pedidos: number;
    por_canal: Record<string, number>;
}

interface Ficha {
    loja: {
        id: number;
        nome: string;
        criada_em: string;
        cidade: string | null;
        ultimo_pedido: string | null;
        saude: Saude;
    };
    pessoas: { nome: string; email: string; perfil: string; ativo: boolean }[];
    uso: DiaDeUso[];
    integracoes: {
        whatsapp_conectado: boolean;
        pix_configurado: boolean;
        impressoes_com_falha: number;
        retratada_em: string;
    } | null;
    historico: Registro[];
    assinatura: {
        plano: string;
        /** Nulo para o suporte, que não vê valores. */
        preco_centavos: number | null;
        estado: string;
        teste_ate: string | null;
        vencimento: string | null;
        dias_estendidos: number;
        cobrancas_abertas: { id: number; vencimento: string; valor_centavos: number; estado: string }[];
    } | null;
    excecoes: {
        id: number;
        chave: string;
        liga: boolean | null;
        limite: number | null;
        motivo: string;
        pessoa: string;
        ate: string;
    }[];
}

const CANAIS: Record<string, string> = {
    balcao: 'balcão',
    cardapio: 'cardápio',
    delivery: 'entrega',
    mesa: 'mesa',
    whatsapp: 'WhatsApp',
};

const porCanal = (dia: DiaDeUso) =>
    Object.entries(dia.por_canal)
        .map(([canal, quantos]) => `${CANAIS[canal] ?? canal} ${quantos}`)
        .join(', ');

const pedidos = (quantos: number) => (quantos === 1 ? '1 pedido' : `${quantos} pedidos`);

/** Pedidos por dia nos 30 dias; passar o mouse ou o foco num dia mostra os canais. */
function GraficoDeUso({ uso }: { uso: DiaDeUso[] }) {
    const [aberto, setAberto] = useState<number | null>(null);
    const maximo = Math.max(1, ...uso.map((dia) => dia.pedidos));
    const total = uso.reduce((soma, dia) => soma + dia.pedidos, 0);
    const destaque = aberto === null ? null : uso[aberto];

    return (
        <figure className="flex flex-col gap-3">
            <figcaption className="flex flex-wrap items-baseline justify-between gap-2">
                <span>
                    <span className="numeros text-secao font-bold">{total}</span> pedidos em 30 dias
                </span>
                <span aria-live="polite" className="min-h-6 text-chapa-suave">
                    {destaque && (
                        <>
                            <span className="numeros font-semibold text-chapa">{destaque.dia}</span>:{' '}
                            {pedidos(destaque.pedidos)}
                            {destaque.pedidos > 0 && ` (${porCanal(destaque)})`}
                        </>
                    )}
                </span>
            </figcaption>
            <div className="flex gap-2">
                <div
                    className="numeros flex flex-col justify-between text-right text-apoio text-chapa-suave"
                    aria-hidden
                >
                    <span>{maximo}</span>
                    <span>0</span>
                </div>
                <ol
                    aria-label="Pedidos por dia"
                    className="flex h-40 flex-1 items-end gap-[2px] border-b border-linha"
                    onMouseLeave={() => setAberto(null)}
                >
                    {uso.map((dia, posicao) => (
                        <li key={dia.dia} className="flex h-full flex-1 items-end">
                            <button
                                type="button"
                                aria-label={`${dia.dia}: ${pedidos(dia.pedidos)}`}
                                onMouseEnter={() => setAberto(posicao)}
                                onFocus={() => setAberto(posicao)}
                                onBlur={() => setAberto(null)}
                                className="group flex h-full w-full items-end"
                            >
                                <span
                                    className="w-full rounded-t-[4px] bg-azulejo group-hover:opacity-80 group-focus-visible:opacity-80"
                                    style={{
                                        height: dia.pedidos === 0 ? 0 : `max(2px, ${(dia.pedidos / maximo) * 100}%)`,
                                    }}
                                />
                            </button>
                        </li>
                    ))}
                </ol>
            </div>
            <div className="numeros flex justify-between pl-6 text-apoio text-chapa-suave" aria-hidden>
                <span>{uso[0]?.dia}</span>
                <span>{uso[uso.length - 1]?.dia}</span>
            </div>
            <details>
                <summary className="min-h-11 cursor-pointer content-center font-semibold">Ver em tabela</summary>
                <table className="w-full max-w-md text-left">
                    <thead>
                        <tr className="border-b border-linha text-apoio text-chapa-suave">
                            <th scope="col" className="px-2 py-2 font-semibold">
                                Dia
                            </th>
                            <th scope="col" className="px-2 py-2 text-right font-semibold">
                                Pedidos
                            </th>
                            <th scope="col" className="px-2 py-2 font-semibold">
                                Por canal
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {uso.map((dia) => (
                            <tr key={dia.dia} className="border-b border-linha">
                                <td className="numeros px-2 py-2">{dia.dia}</td>
                                <td className="numeros px-2 py-2 text-right">{dia.pedidos}</td>
                                <td className="px-2 py-2">{porCanal(dia) || '—'}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </details>
        </figure>
    );
}

function Secao({ id, titulo, children }: { id: string; titulo: string; children: ReactNode }) {
    return (
        <section aria-labelledby={id} className="flex flex-col gap-3">
            <h2 id={id} className="placa text-secao">
                {titulo}
            </h2>
            {children}
        </section>
    );
}

/** Exceção com prazo (H152 CA4): o suporte só libera, por até 7 dias. */
function NovaExcecao({ loja, catalogo }: { loja: number; catalogo: Catalogo }) {
    const suporte = usePage().props.auth.plataforma === 'suporte';
    const [efeito, setEfeito] = useState('liga');
    const itens = efeito === 'limite' ? catalogo.limites : catalogo.funcionalidades;
    return (
        <Form
            action={`/plataforma/lojas/${loja}/excecoes`}
            method="post"
            resetOnSuccess
            options={{ preserveScroll: true }}
            className="flex flex-col gap-3 rounded-ui bg-papel p-4"
        >
            {({ errors, processing }) => (
                <>
                    <label className="flex flex-col gap-1">
                        <span className="font-semibold">O que fazer</span>
                        <select
                            name="efeito"
                            value={efeito}
                            onChange={(evento) => setEfeito(evento.target.value)}
                            className={CAMPO_ESCOLHA}
                        >
                            <option value="liga">Liberar</option>
                            {!suporte && <option value="desliga">Bloquear</option>}
                            {!suporte && <option value="limite">Mudar limite</option>}
                        </select>
                    </label>
                    <label className="flex flex-col gap-1">
                        <span className="font-semibold">{efeito === 'limite' ? 'Limite' : 'Funcionalidade'}</span>
                        <select name="chave" className={CAMPO_ESCOLHA}>
                            {itens.map((item) => (
                                <option key={item.chave} value={item.chave}>
                                    {item.nome}
                                </option>
                            ))}
                        </select>
                        {errors.chave && <span className="text-apoio text-ketchup">{errors.chave}</span>}
                    </label>
                    {efeito === 'limite' && (
                        <Campo rotulo="Novo limite" name="limite" type="number" min={0} required erro={errors.limite} />
                    )}
                    <Campo
                        rotulo="Por quantos dias"
                        name="dias"
                        type="number"
                        min={1}
                        max={suporte ? 7 : 365}
                        defaultValue={7}
                        required
                        erro={errors.dias}
                    />
                    <Campo rotulo="Motivo" name="motivo" required maxLength={300} erro={errors.motivo} />
                    <Botao type="submit" disabled={processing} className="self-start">
                        Registrar exceção
                    </Botao>
                </>
            )}
        </Form>
    );
}

interface PlanoParaEscolher {
    id: number;
    nome: string;
    preco_centavos: number | null;
    ativo: boolean;
}

/** Troca de plano (H153 CA2): passa pelo provedor de cobrança; dono da plataforma ou financeiro. */
function TrocarPlano({ loja, atual, planos }: { loja: number; atual?: string; planos: PlanoParaEscolher[] }) {
    return (
        <Form
            action={`/plataforma/lojas/${loja}/plano`}
            method="put"
            resetOnSuccess
            options={{ preserveScroll: true }}
            className="flex flex-col gap-3 rounded-ui bg-papel p-4"
        >
            {({ errors, processing }) => (
                <>
                    <label className="flex flex-col gap-1">
                        <span className="font-semibold">Novo plano</span>
                        <select name="plano_id" className={CAMPO_ESCOLHA} defaultValue="">
                            <option value="" disabled>
                                Escolha
                            </option>
                            {planos
                                .filter((plano) => plano.ativo && plano.nome !== atual)
                                .map((plano) => (
                                    <option key={plano.id} value={plano.id}>
                                        {plano.preco_centavos === null
                                            ? plano.nome
                                            : `${plano.nome} · ${reais(plano.preco_centavos)}`}
                                    </option>
                                ))}
                        </select>
                        {errors.plano_id && <span className="text-apoio text-ketchup">{errors.plano_id}</span>}
                    </label>
                    <Campo rotulo="Motivo" name="motivo" required maxLength={300} erro={errors.motivo} />
                    <Botao type="submit" disabled={processing} className="self-start">
                        Trocar plano
                    </Botao>
                </>
            )}
        </Form>
    );
}

/** Formulário de uma ação controlada (H156): sempre com motivo, aberto só quando a pessoa pede. */
function Acao({
    titulo,
    rota,
    botao,
    children,
    transform,
}: {
    titulo: string;
    rota: string;
    botao: string;
    children?: (errors: Record<string, string>) => ReactNode;
    transform?: (dados: Record<string, unknown>) => Record<string, FormDataConvertible>;
}) {
    return (
        <details>
            <summary className="min-h-11 cursor-pointer content-center font-semibold">{titulo}</summary>
            <Form
                action={rota}
                method="post"
                resetOnSuccess
                transform={transform}
                options={{ preserveScroll: true }}
                className="flex flex-col gap-3 rounded-ui bg-papel p-4"
            >
                {({ errors, processing }) => (
                    <>
                        {children?.(errors)}
                        <Campo rotulo="Motivo" name="motivo" required maxLength={300} erro={errors.motivo} />
                        <Botao type="submit" disabled={processing} className="self-start">
                            {botao}
                        </Botao>
                    </>
                )}
            </Form>
        </details>
    );
}

/** Ações controladas sobre a assinatura (H156 CA1), cada uma só para o papel que pode. */
function AcoesNaAssinatura({
    loja,
    assinatura,
    papel,
}: {
    loja: number;
    assinatura: NonNullable<Ficha['assinatura']>;
    papel: string | null;
}) {
    const cobra = papel === 'dono' || papel === 'financeiro';
    const parada = ['em_atraso', 'restrita', 'suspensa', 'cancelada'].includes(assinatura.estado);
    return (
        <>
            {cobra && (
                <Acao
                    titulo="Estender teste"
                    rota={`/plataforma/lojas/${loja}/extensoes-de-teste`}
                    botao="Estender teste"
                >
                    {(errors) => (
                        <Campo
                            rotulo="Dias a mais"
                            name="dias"
                            type="number"
                            min={1}
                            max={30 - assinatura.dias_estendidos}
                            required
                            ajuda={`Já estendido: ${assinatura.dias_estendidos} de 30 dias.`}
                            erro={errors.dias}
                        />
                    )}
                </Acao>
            )}
            {cobra && (
                <Acao
                    titulo="Registrar pagamento por fora"
                    rota={`/plataforma/lojas/${loja}/pagamentos-por-fora`}
                    botao="Registrar pagamento"
                    transform={(dados) => ({
                        ...(dados as Record<string, FormDataConvertible>),
                        cobranca_id: dados.cobranca_id ? Number(dados.cobranca_id) : null,
                        valor_centavos: centavos(typeof dados.valor === 'string' ? dados.valor : '') ?? 0,
                    })}
                >
                    {(errors) => (
                        <>
                            <label className="flex flex-col gap-1">
                                <span className="font-semibold">Cobrança</span>
                                <select name="cobranca_id" className={CAMPO_ESCOLHA} defaultValue="">
                                    <option value="">Mensalidade nova, paga hoje</option>
                                    {assinatura.cobrancas_abertas.map((cobranca) => (
                                        <option key={cobranca.id} value={cobranca.id}>
                                            Vence {cobranca.vencimento}, {reais(cobranca.valor_centavos)}
                                            {cobranca.estado === 'vencida' ? ' (vencida)' : ''}
                                        </option>
                                    ))}
                                </select>
                                {errors.cobranca_id && (
                                    <span className="text-apoio text-ketchup">{errors.cobranca_id}</span>
                                )}
                            </label>
                            <Campo
                                rotulo="Valor recebido (R$)"
                                name="valor"
                                inputMode="decimal"
                                required
                                erro={errors.valor_centavos}
                            />
                        </>
                    )}
                </Acao>
            )}
            {cobra && parada && (
                <Acao titulo="Reativar" rota={`/plataforma/lojas/${loja}/reativacao`} botao="Reativar loja" />
            )}
            {papel === 'dono' && !['suspensa', 'cancelada'].includes(assinatura.estado) && (
                <Acao titulo="Suspender" rota={`/plataforma/lojas/${loja}/suspensao`} botao="Suspender loja">
                    {(errors) => (
                        <Campo
                            rotulo="Nome da loja, para confirmar"
                            name="nome"
                            required
                            autoComplete="off"
                            ajuda="A loja só abre a tela de assinatura até ser reativada. Nada é apagado."
                            erro={errors.nome}
                        />
                    )}
                </Acao>
            )}
        </>
    );
}

/** Sessão de suporte (H155 CA1): só leitura, 30 minutos, com motivo; o dono da loja vê o registro. */
function AbrirSuporte({ loja }: { loja: number }) {
    return (
        <Form
            action={`/plataforma/lojas/${loja}/suporte`}
            method="post"
            className="flex flex-col gap-3 rounded-ui bg-papel p-4"
        >
            {({ errors, processing }) => (
                <>
                    <p className="text-apoio">
                        Você vê a loja como o proprietário, sem poder alterar nada, por 30 minutos. Telas com dado de
                        cliente ficam fechadas. O dono da loja vê o registro.
                    </p>
                    <Campo rotulo="Motivo" name="motivo" required maxLength={300} erro={errors.motivo} />
                    <Campo rotulo="Chamado (opcional)" name="chamado" maxLength={40} erro={errors.chamado} />
                    <Botao type="submit" disabled={processing} className="self-start">
                        Abrir sessão de suporte
                    </Botao>
                </>
            )}
        </Form>
    );
}

export default function Loja({
    ficha,
    catalogo,
    planos,
}: {
    ficha: Ficha;
    catalogo: Catalogo;
    planos: PlanoParaEscolher[];
}) {
    const { loja, integracoes, assinatura } = ficha;
    const papel = usePage().props.auth.plataforma;
    const nomeDo = (chave: string) =>
        [...catalogo.funcionalidades, ...catalogo.limites].find((item) => item.chave === chave)?.nome ?? chave;
    return (
        <>
            <Head title={loja.nome} />
            <CabecalhoPagina
                titulo={loja.nome}
                caminho={[{ rotulo: 'Lojas', href: '/plataforma' }]}
                apoio={`${loja.cidade ?? 'Cidade não informada'} · criada em ${loja.criada_em}`}
            />

            <div className="grid max-w-6xl gap-8 lg:grid-cols-[2fr_1fr]">
                <div className="flex min-w-0 flex-col gap-8">
                    <Secao id="uso" titulo="Uso">
                        <GraficoDeUso uso={ficha.uso} />
                    </Secao>
                    <Secao id="pessoas" titulo="Pessoas">
                        {ficha.pessoas.length === 0 ? (
                            <Vazio titulo="Ninguém com acesso a esta loja." />
                        ) : (
                            <ul className="flex flex-col divide-y divide-linha">
                                {ficha.pessoas.map((pessoa) => (
                                    <li key={pessoa.email} className="flex flex-wrap items-center gap-x-3 gap-y-1 py-3">
                                        <span className="font-semibold">{pessoa.nome}</span>
                                        <span className="text-chapa-suave">{pessoa.email}</span>
                                        <span>{pessoa.perfil}</span>
                                        {!pessoa.ativo && <Selo estado="pendente">Sem acesso</Selo>}
                                    </li>
                                ))}
                            </ul>
                        )}
                    </Secao>
                    <Secao id="historico" titulo="Ações da plataforma">
                        {ficha.historico.length === 0 ? (
                            <p className="text-chapa-suave">A equipe ainda não agiu nesta loja.</p>
                        ) : (
                            <TabelaDeAuditoria registros={ficha.historico} comLoja={false} />
                        )}
                    </Secao>
                </div>

                <div className="flex flex-col gap-8">
                    <Secao id="saude" titulo="Saúde">
                        <div>
                            <SeloDeSaude saude={loja.saude} />
                        </div>
                        {loja.saude.motivos.length > 0 ? (
                            <ul className="list-disc pl-5">
                                {loja.saude.motivos.map((motivo) => (
                                    <li key={motivo}>{motivo}</li>
                                ))}
                            </ul>
                        ) : (
                            <p className="text-chapa-suave">Nada fora do normal.</p>
                        )}
                        <p className="text-chapa-suave">
                            Último pedido: <span className="numeros">{loja.ultimo_pedido ?? 'nenhum'}</span>
                        </p>
                    </Secao>
                    <Secao id="integracoes" titulo="Integrações">
                        {integracoes ? (
                            <>
                                <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2">
                                    <dt className="font-semibold">WhatsApp</dt>
                                    <dd>{integracoes.whatsapp_conectado ? 'Conectado' : 'Desconectado'}</dd>
                                    <dt className="font-semibold">Pix</dt>
                                    <dd>{integracoes.pix_configurado ? 'Configurado' : 'Não configurado'}</dd>
                                    <dt className="font-semibold">Impressão</dt>
                                    <dd>
                                        {integracoes.impressoes_com_falha === 0
                                            ? 'Sem falha'
                                            : `${integracoes.impressoes_com_falha} com falha`}
                                    </dd>
                                </dl>
                                <p className="text-apoio text-chapa-suave">
                                    Retrato de <span className="numeros">{integracoes.retratada_em}</span>.
                                </p>
                            </>
                        ) : (
                            <p className="text-chapa-suave">Ainda sem retrato. O primeiro sai na próxima hora cheia.</p>
                        )}
                    </Secao>
                    <Secao id="plano" titulo="Plano e assinatura">
                        {assinatura ? (
                            <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2">
                                <dt className="font-semibold">Plano</dt>
                                <dd>
                                    {assinatura.plano}
                                    {assinatura.preco_centavos !== null && (
                                        <>
                                            {' · '}
                                            <span className="numeros">{reais(assinatura.preco_centavos)}</span>
                                        </>
                                    )}
                                </dd>
                                <dt className="font-semibold">Estado</dt>
                                <dd>{ESTADOS[assinatura.estado] ?? assinatura.estado}</dd>
                                {assinatura.teste_ate && assinatura.estado === 'teste' && (
                                    <>
                                        <dt className="font-semibold">Teste até</dt>
                                        <dd className="numeros">{assinatura.teste_ate}</dd>
                                    </>
                                )}
                                {assinatura.vencimento && (
                                    <>
                                        <dt className="font-semibold">Vencimento</dt>
                                        <dd className="numeros">{assinatura.vencimento}</dd>
                                    </>
                                )}
                            </dl>
                        ) : (
                            <p className="text-chapa-suave">Sem assinatura: a loja usa tudo, sem limite.</p>
                        )}
                        {(papel === 'dono' || papel === 'financeiro') && (
                            <details>
                                <summary className="min-h-11 cursor-pointer content-center font-semibold">
                                    Trocar plano
                                </summary>
                                <TrocarPlano loja={loja.id} atual={assinatura?.plano} planos={planos} />
                            </details>
                        )}
                        {assinatura && <AcoesNaAssinatura loja={loja.id} assinatura={assinatura} papel={papel} />}
                    </Secao>
                    {(papel === 'dono' || papel === 'suporte') && (
                        <Secao id="suporte" titulo="Suporte">
                            <AbrirSuporte loja={loja.id} />
                        </Secao>
                    )}
                    <Secao id="excecoes" titulo="Exceções">
                        {ficha.excecoes.length === 0 ? (
                            <p className="text-chapa-suave">Nenhuma exceção vigente.</p>
                        ) : (
                            <ul className="flex flex-col divide-y divide-linha">
                                {ficha.excecoes.map((excecao) => (
                                    <li key={excecao.id} className="flex flex-col gap-1 py-2">
                                        <span className="font-semibold">
                                            {excecao.limite !== null
                                                ? `${nomeDo(excecao.chave)}: limite ${excecao.limite}`
                                                : `${nomeDo(excecao.chave)} ${excecao.liga ? 'liberada' : 'bloqueada'}`}
                                        </span>
                                        <span className="text-apoio text-chapa-suave">
                                            Até <span className="numeros">{excecao.ate}</span>, por {excecao.pessoa}:{' '}
                                            {excecao.motivo}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        )}
                        {(papel === 'dono' || papel === 'suporte') && (
                            <details>
                                <summary className="min-h-11 cursor-pointer content-center font-semibold">
                                    Nova exceção
                                </summary>
                                <NovaExcecao loja={loja.id} catalogo={catalogo} />
                            </details>
                        )}
                    </Secao>
                </div>
            </div>
        </>
    );
}

Loja.layout = naPlataforma;
