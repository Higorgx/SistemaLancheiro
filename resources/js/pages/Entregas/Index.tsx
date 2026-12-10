import { Head, router, usePoll } from '@inertiajs/react';

import { Botao, CabecalhoPagina, Comanda, Vazio } from '@/components/ui';
import { hora, reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';

interface Endereco {
    nome: string;
    telefone: string;
    logradouro: string;
    numero: string;
    bairro: string;
    cidade: string;
    referencia: string | null;
}

interface Entrega {
    id: number;
    numero: string;
    canal: string;
    tipo_de_entrega: 'entrega' | 'retirada';
    status_entrega: string;
    entrega: Endereco | null;
    total_centavos: number;
    taxa_entrega_centavos: number;
    estimativa_minutos: number | null;
    entregador_id: number | null;
    criada_no_aparelho_em: string;
    situacao: string;
    /** Como o cliente do cardápio disse que vai pagar. */
    pagamento_previsto: 'pix_chave' | 'dinheiro' | 'cartao' | null;
    troco_para_centavos: number | null;
}

/** "Paga" ou como o cliente vai pagar, com o troco que a loja precisa levar. */
function pagamento(entrega: Entrega): string | null {
    if (entrega.situacao === 'paga') return 'Paga';
    switch (entrega.pagamento_previsto) {
        case 'pix_chave':
            return 'Vai pagar no Pix: confira o recebimento';
        case 'cartao':
            return 'Vai pagar no cartão: leve a maquininha';
        case 'dinheiro':
            return entrega.troco_para_centavos
                ? `Vai pagar em dinheiro: troco para ${reais(entrega.troco_para_centavos)} (${reais(
                      entrega.troco_para_centavos - entrega.total_centavos - entrega.taxa_entrega_centavos,
                  )} de troco)`
                : 'Vai pagar em dinheiro, sem troco';
        default:
            return null;
    }
}

interface Props {
    entregas: Entrega[];
    entregadores: { id: number; nome: string }[];
}

const STATUS: Record<string, string> = {
    recebido: 'Recebido',
    em_preparo: 'Em preparo',
    saiu_para_entrega: 'Saiu para entrega',
    entregue: 'Entregue',
    retirado: 'Retirado',
};

const PROXIMO: Record<string, Record<string, string>> = {
    entrega: { recebido: 'Começar preparo', em_preparo: 'Saiu para entrega', saiu_para_entrega: 'Marcar entregue' },
    retirada: { recebido: 'Começar preparo', em_preparo: 'Marcar retirado' },
};

function mudar(venda: number, dados: { entregador_id?: number; avancar?: boolean }) {
    router.put(`/entregas/${venda}`, dados, { preserveScroll: true });
}

/** Entregas e retiradas (H68, UC-07): endereço, estimativa, entregador e status. Atualiza a cada 20 s. */
export default function Entregas({ entregas, entregadores }: Props) {
    usePoll(20_000);
    return (
        <>
            <Head title="Entregas" />
            <CabecalhoPagina titulo="Entregas" apoio="Pedidos para entregar ou retirar, do mais novo ao mais antigo." />
            {entregas.length === 0 ? (
                <Vazio titulo="Nenhuma entrega agora." />
            ) : (
                <ul aria-label="Entregas" className="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
                    {entregas.map((entrega) => {
                        const acao = PROXIMO[entrega.tipo_de_entrega]?.[entrega.status_entrega];
                        const previsao =
                            entrega.estimativa_minutos !== null
                                ? hora(
                                      new Date(
                                          new Date(entrega.criada_no_aparelho_em).getTime() +
                                              entrega.estimativa_minutos * 60_000,
                                      ),
                                  )
                                : null;
                        return (
                            <li key={entrega.id}>
                                <Comanda
                                    numero={`Pedido ${entrega.numero}`}
                                    cabecalho={
                                        <p className="text-chapa-suave">
                                            {entrega.tipo_de_entrega === 'entrega' ? 'Entrega' : 'Retirada'} ·{' '}
                                            <strong>{STATUS[entrega.status_entrega]}</strong>
                                            {previsao && ` · previsão ${previsao}`}
                                        </p>
                                    }
                                    rodape={
                                        <p className="numeros flex justify-between font-bold">
                                            <span>Total</span>
                                            <span>{reais(entrega.total_centavos + entrega.taxa_entrega_centavos)}</span>
                                        </p>
                                    }
                                >
                                    {entrega.entrega && (
                                        <address className="not-italic">
                                            {entrega.entrega.nome} · {entrega.entrega.telefone}
                                            <br />
                                            {entrega.entrega.logradouro}, {entrega.entrega.numero} —{' '}
                                            {entrega.entrega.bairro}, {entrega.entrega.cidade}
                                            {entrega.entrega.referencia && (
                                                <>
                                                    <br />
                                                    {entrega.entrega.referencia}
                                                </>
                                            )}
                                        </address>
                                    )}
                                    {entrega.taxa_entrega_centavos > 0 && (
                                        <p className="numeros">Taxa: {reais(entrega.taxa_entrega_centavos)}</p>
                                    )}
                                    {pagamento(entrega) && <p className="font-semibold">{pagamento(entrega)}</p>}
                                    {entrega.tipo_de_entrega === 'entrega' && (
                                        <label className="flex flex-col gap-1">
                                            <span className="font-semibold">Entregador</span>
                                            <select
                                                value={entrega.entregador_id ?? ''}
                                                onChange={(evento) =>
                                                    evento.target.value &&
                                                    mudar(entrega.id, { entregador_id: Number(evento.target.value) })
                                                }
                                                className="min-h-11 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3"
                                            >
                                                <option value="">Escolha o entregador</option>
                                                {entregadores.map((entregador) => (
                                                    <option key={entregador.id} value={entregador.id}>
                                                        {entregador.nome}
                                                    </option>
                                                ))}
                                            </select>
                                        </label>
                                    )}
                                    {acao && (
                                        <Botao
                                            variante="principal"
                                            onClick={() => mudar(entrega.id, { avancar: true })}
                                        >
                                            {acao}
                                        </Botao>
                                    )}
                                </Comanda>
                            </li>
                        );
                    })}
                </ul>
            )}
        </>
    );
}

Entregas.layout = naRetaguarda;
