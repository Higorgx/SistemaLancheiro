import { Head } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';

import { type Registro, type Saude, SeloDeSaude, TabelaDeAuditoria } from '@/components/plataforma';
import { CabecalhoPagina, Selo, Vazio } from '@/components/ui';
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

export default function Loja({ ficha }: { ficha: Ficha }) {
    const { loja, integracoes } = ficha;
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
                        <p className="text-chapa-suave">Aparecem aqui quando a cobrança das lojas estiver ligada.</p>
                    </Secao>
                </div>
            </div>
        </>
    );
}

Loja.layout = naPlataforma;
