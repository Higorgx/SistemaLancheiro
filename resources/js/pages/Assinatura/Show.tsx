import { Head, router } from '@inertiajs/react';
import { useState } from 'react';

import { Confirmacao } from '@/components/retorno';
import { Aviso, Botao, CabecalhoPagina } from '@/components/ui';
import { dinheiro } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

interface Plano {
    id: number;
    nome: string;
    preco_centavos: number;
    funcionalidades: string[];
    limites: { pessoas?: number };
}

interface Cobranca {
    vencimento: string;
    valor_centavos: number;
    estado: 'pendente' | 'paga' | 'vencida' | 'estornada' | 'cancelada';
    pago_em: string | null;
}

interface Props {
    assinatura: {
        plano_id: number;
        plano: string;
        preco_centavos: number;
        teste_ate: string | null;
        vencimento: string | null;
        cobrancas: Cobranca[];
        planos: Plano[];
    } | null;
    situacao: { estado: string; faixa: string | null } | null;
    funcionalidades: Record<string, string>;
}

const ESTADOS: Record<string, string> = {
    teste: 'Teste grátis',
    ativa: 'Ativa',
    em_atraso: 'Mensalidade vencida',
    restrita: 'Retaguarda só leitura',
    suspensa: 'Suspensa',
    cancelada: 'Cancelada',
};

const COBRANCAS: Record<Cobranca['estado'], string> = {
    pendente: 'A vencer',
    paga: 'Paga',
    vencida: 'Vencida',
    estornada: 'Estornada',
    cancelada: 'Cancelada',
};

/** Assinatura da loja (H154): situação, plano, cobranças e escolha do plano. Abre mesmo suspensa. */
export default function Assinatura({ assinatura, situacao, funcionalidades }: Props) {
    const [escolhido, setEscolhido] = useState<Plano | null>(null);

    if (!assinatura || !situacao) {
        return (
            <>
                <Head title="Assinatura" />
                <CabecalhoPagina titulo="Assinatura" />
                <p>Esta loja não tem assinatura: usa o Lancheiro sem cobrança.</p>
            </>
        );
    }

    return (
        <>
            <Head title="Assinatura" />
            <CabecalhoPagina
                titulo="Assinatura"
                apoio={`${ESTADOS[situacao.estado] ?? situacao.estado} no plano ${assinatura.plano}.`}
            />
            {situacao.faixa && situacao.estado !== 'ativa' && (
                <Aviso tom={situacao.estado === 'teste' ? 'informacao' : 'atencao'}>
                    <p>{situacao.faixa}</p>
                </Aviso>
            )}

            <dl className="grid max-w-[60ch] grid-cols-[auto_1fr] gap-x-6 gap-y-2">
                <dt className="font-semibold">Plano</dt>
                <dd>
                    {assinatura.plano}, {dinheiro(assinatura.preco_centavos)} por mês
                </dd>
                {assinatura.teste_ate && situacao.estado === 'teste' && (
                    <>
                        <dt className="font-semibold">Teste até</dt>
                        <dd>{assinatura.teste_ate}</dd>
                    </>
                )}
                {assinatura.vencimento && (
                    <>
                        <dt className="font-semibold">Próximo vencimento</dt>
                        <dd>{assinatura.vencimento}</dd>
                    </>
                )}
            </dl>

            <section aria-labelledby="planos" className="flex flex-col gap-4">
                <h2 id="planos" className="text-produto font-bold">
                    Planos
                </h2>
                <ul className="grid gap-4 md:grid-cols-3">
                    {assinatura.planos.map((plano) => {
                        const atual = plano.id === assinatura.plano_id;
                        return (
                            <li key={plano.id} className="flex flex-col gap-3 border border-linha bg-papel p-4">
                                <h3 className="font-bold">{plano.nome}</h3>
                                <p className="text-produto font-bold">{dinheiro(plano.preco_centavos)} por mês</p>
                                <ul className="flex flex-col gap-1 text-apoio">
                                    {plano.funcionalidades.map((chave) => (
                                        <li key={chave}>{funcionalidades[chave] ?? chave}</li>
                                    ))}
                                    {plano.limites.pessoas && <li>Até {plano.limites.pessoas} pessoas com acesso</li>}
                                </ul>
                                {atual ? (
                                    <p className="mt-auto font-semibold">Plano atual</p>
                                ) : (
                                    <Botao
                                        variante="secundario"
                                        className="mt-auto"
                                        onClick={() => setEscolhido(plano)}
                                    >
                                        Escolher {plano.nome}
                                    </Botao>
                                )}
                            </li>
                        );
                    })}
                </ul>
            </section>

            <section aria-labelledby="cobrancas" className="flex flex-col gap-3">
                <h2 id="cobrancas" className="text-produto font-bold">
                    Cobranças
                </h2>
                {assinatura.cobrancas.length === 0 ? (
                    <p>
                        Nenhuma cobrança ainda. A primeira chega no e-mail do dono da loja depois de escolher o plano.
                    </p>
                ) : (
                    <table className="max-w-[70ch] text-left">
                        <thead>
                            <tr>
                                <th className="py-2 pr-6">Vencimento</th>
                                <th className="py-2 pr-6">Valor</th>
                                <th className="py-2 pr-6">Situação</th>
                                <th className="py-2">Paga em</th>
                            </tr>
                        </thead>
                        <tbody>
                            {assinatura.cobrancas.map((cobranca, i) => (
                                <tr key={i} className="border-t border-linha">
                                    <td className="py-2 pr-6">{cobranca.vencimento}</td>
                                    <td className="py-2 pr-6 tabular-nums">{dinheiro(cobranca.valor_centavos)}</td>
                                    <td className="py-2 pr-6">{COBRANCAS[cobranca.estado]}</td>
                                    <td className="py-2">{cobranca.pago_em ?? '—'}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                )}
            </section>

            <Confirmacao
                aberta={escolhido !== null}
                aoMudar={(aberta) => !aberta && setEscolhido(null)}
                titulo={`Trocar para o plano ${escolhido?.nome ?? ''}?`}
                confirmar={`Trocar para ${escolhido?.nome ?? ''}`}
                cancelar="Voltar"
                variante="principal"
                aoConfirmar={() => {
                    if (escolhido) router.put('/assinatura', { plano_id: escolhido.id });
                    setEscolhido(null);
                }}
            >
                <p>
                    A mensalidade passa a ser {escolhido ? dinheiro(escolhido.preco_centavos) : ''}. Funcionalidade que
                    não faz parte do plano fica desligada na hora.
                </p>
            </Confirmacao>
        </>
    );
}

Assinatura.layout = naRetaguarda;
