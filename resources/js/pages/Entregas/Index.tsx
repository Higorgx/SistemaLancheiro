import { Head, router, usePage, usePoll } from '@inertiajs/react';
import { useState } from 'react';

import { previsto, ReceberPedido, type PedidoAReceber } from '@/components/receber-pedido';
import { Aviso, Botao, CabecalhoPagina, Comanda, Vazio } from '@/components/ui';
import { hora, mascarar, reais } from '@/formatos';
import { naRetaguarda } from '@/layouts/Retaguarda';
import { BotaoDoSom, usePedidoNovo } from '@/pedido-novo';

export interface Endereco {
    nome: string;
    telefone: string;
    logradouro: string;
    numero: string;
    bairro: string;
    cidade: string;
    referencia: string | null;
    cep?: string | null;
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
    /** Link do entregador (H142), quando já tem entregador. */
    link_do_entregador: string | null;
    /** Retirada que a loja leva até a mesa do cliente. */
    levar_na_mesa: string | null;
}

/** "Paga" ou como o cliente vai pagar, com o troco que a loja precisa levar. */
export function pagamento(
    entrega: Pick<
        Entrega,
        'situacao' | 'pagamento_previsto' | 'troco_para_centavos' | 'total_centavos' | 'taxa_entrega_centavos'
    >,
): string | null {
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
    entregadores: { id: number; nome: string; telefone: string | null }[];
    acerto: { entregador: string; entregas: number; taxas_centavos: number }[];
    /** Entregues e ainda não pagas: o entregador presta contas e o caixa recebe (D-126). */
    a_receber: PedidoAReceber[];
}

/** Acerto do entregador (D-126): cada entrega paga na porta entra no caixa aberto deste aparelho. */
function AReceber({ pedidos }: { pedidos: PedidoAReceber[] }) {
    const erro = (usePage().props.errors as Record<string, string>).forma;
    if (pedidos.length === 0) return null;
    return (
        <section aria-labelledby="a-receber" className="mt-8 flex max-w-xl flex-col gap-3">
            <h2 id="a-receber" className="placa text-secao">
                Receber do entregador
            </h2>
            <p className="text-chapa-suave">
                Entregues e ainda não pagas. O valor entra no caixa aberto deste aparelho.
            </p>
            {erro && <Aviso tom="erro">{erro}</Aviso>}
            <ul aria-label="Entregas a receber" className="flex flex-col gap-3">
                {pedidos.map((pedido) => (
                    <li key={pedido.id} className="flex flex-col gap-2 rounded-ui bg-papel p-4">
                        <p className="text-produto font-bold">
                            Pedido {pedido.numero}
                            {pedido.nome && ` · ${pedido.nome}`}
                        </p>
                        <p className="text-chapa-suave">
                            {pedido.entregador ? `Entregador: ${pedido.entregador}` : 'Sem entregador'}
                            {previsto(pedido) && ` · ${previsto(pedido)}`}
                        </p>
                        <ReceberPedido acao={`/entregas/${pedido.id}/acerto`} pedido={pedido} rotulo="Receber" />
                    </li>
                ))}
            </ul>
        </section>
    );
}

/** Acerto do fim do dia (H113): o que cada entregador levou hoje e quanto somam as taxas. */
function Acerto({ acerto }: { acerto: Props['acerto'] }) {
    if (acerto.length === 0) return null;
    return (
        <section aria-labelledby="acerto" className="mt-8 flex max-w-xl flex-col gap-2">
            <h2 id="acerto" className="placa text-secao">
                Acerto do dia
            </h2>
            <p className="text-chapa-suave">Entregas feitas hoje, sem as canceladas.</p>
            <table className="w-full">
                <thead>
                    <tr className="border-b border-linha text-left text-apoio text-chapa-suave">
                        <th className="py-2 font-semibold">Entregador</th>
                        <th className="py-2 text-right font-semibold">Entregas</th>
                        <th className="py-2 text-right font-semibold">Taxas</th>
                    </tr>
                </thead>
                <tbody>
                    {acerto.map((linha) => (
                        <tr key={linha.entregador} className="border-b border-linha">
                            <th scope="row" className="py-2 text-left font-semibold">
                                {linha.entregador}
                            </th>
                            <td className="numeros py-2 text-right">{linha.entregas}</td>
                            <td className="numeros py-2 text-right">{reais(linha.taxas_centavos)}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </section>
    );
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

/** Endereço no mapa, para o entregador abrir no celular (H108). */
export function noMapa(endereco: Endereco): string {
    const texto = `${endereco.logradouro}, ${endereco.numero} - ${endereco.bairro}, ${endereco.cidade}`;
    return `https://www.google.com/maps/search/?api=1&query=${encodeURIComponent(texto)}`;
}

/** Conversa no WhatsApp com o cliente: o número leva o 55 do Brasil. */
export function noWhatsApp(telefone: string, texto?: string): string {
    const digitos = telefone.replace(/\D/g, '');
    const numero = digitos.length <= 11 ? `55${digitos}` : digitos;
    return `https://wa.me/${numero}${texto ? `?text=${encodeURIComponent(texto)}` : ''}`;
}

/** O link vai ao entregador pelo WhatsApp dele; sem telefone cadastrado, o operador copia (H142). */
function LinkDoEntregador({ entrega, telefone }: { entrega: Entrega; telefone: string | null | undefined }) {
    const [copiado, setCopiado] = useState(false);
    if (!entrega.link_do_entregador || entrega.status_entrega === 'entregue') return null;
    const texto = `Pedido ${entrega.numero}: ${entrega.link_do_entregador}`;
    return (
        <p className="flex flex-wrap gap-x-4 gap-y-1">
            {telefone && (
                <a
                    href={noWhatsApp(telefone, texto)}
                    target="_blank"
                    rel="noreferrer"
                    className="font-semibold underline"
                >
                    Mandar o link ao entregador
                </a>
            )}
            <button
                type="button"
                className="font-semibold underline"
                onClick={() => navigator.clipboard.writeText(entrega.link_do_entregador!).then(() => setCopiado(true))}
            >
                {copiado ? 'Link copiado' : 'Copiar o link do entregador'}
            </button>
        </p>
    );
}

function mudar(venda: number, dados: { entregador_id?: number; avancar?: boolean }) {
    router.put(`/entregas/${venda}`, dados, { preserveScroll: true });
}

/** Entregas e retiradas (H68, UC-07): endereço, estimativa, entregador e status. Atualiza a cada 20 s. */
export default function Entregas({ entregas, entregadores, acerto, a_receber: aReceber }: Props) {
    usePoll(20_000);
    const { novos, som, alternarSom } = usePedidoNovo(entregas.map((entrega) => entrega.id));
    return (
        <>
            <Head title="Entregas" />
            <CabecalhoPagina
                titulo="Entregas"
                apoio="Pedidos para entregar ou retirar, do mais novo ao mais antigo."
                acao={<BotaoDoSom som={som} aoAlternar={alternarSom} />}
            />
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
                            <li
                                key={entrega.id}
                                data-novo={novos.has(entrega.id) || undefined}
                                className="rounded-ui data-novo:animate-pulso data-novo:ring-4 data-novo:ring-mostarda"
                            >
                                <Comanda
                                    numero={`Pedido ${entrega.numero}`}
                                    cabecalho={
                                        <p className="text-chapa-suave">
                                            {entrega.tipo_de_entrega === 'entrega'
                                                ? 'Entrega'
                                                : entrega.levar_na_mesa
                                                  ? `Levar na mesa ${entrega.levar_na_mesa}`
                                                  : 'Retirada'}{' '}
                                            · <strong>{STATUS[entrega.status_entrega]}</strong>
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
                                        <address className="flex flex-col gap-1 not-italic">
                                            <span>
                                                {entrega.entrega.nome} ·{' '}
                                                <a
                                                    href={noWhatsApp(entrega.entrega.telefone)}
                                                    target="_blank"
                                                    rel="noreferrer"
                                                    className="font-semibold underline"
                                                    aria-label={`WhatsApp de ${entrega.entrega.nome}: ${entrega.entrega.telefone}`}
                                                >
                                                    {entrega.entrega.telefone}
                                                </a>
                                            </span>
                                            {entrega.tipo_de_entrega === 'entrega' && (
                                                <a
                                                    href={noMapa(entrega.entrega)}
                                                    target="_blank"
                                                    rel="noreferrer"
                                                    className="underline"
                                                    aria-label={`Abrir no mapa: ${entrega.entrega.logradouro}, ${entrega.entrega.numero}`}
                                                >
                                                    {entrega.entrega.logradouro}, {entrega.entrega.numero} —{' '}
                                                    {entrega.entrega.bairro}, {entrega.entrega.cidade}
                                                    {entrega.entrega.cep &&
                                                        ` — CEP ${mascarar('cep', entrega.entrega.cep)}`}
                                                </a>
                                            )}
                                            {entrega.entrega.referencia && <span>{entrega.entrega.referencia}</span>}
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
                                    <LinkDoEntregador
                                        entrega={entrega}
                                        telefone={
                                            entregadores.find((entregador) => entregador.id === entrega.entregador_id)
                                                ?.telefone
                                        }
                                    />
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
            <AReceber pedidos={aReceber} />
            <Acerto acerto={acerto} />
        </>
    );
}

Entregas.layout = naRetaguarda;
