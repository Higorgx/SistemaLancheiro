// Recebimento do pedido que já saiu da cozinha (D-125, D-126): a retirada no Caixa e a entrega no
// acerto do entregador. Uma forma só para o que falta, no caixa aberto deste aparelho.

import { router } from '@inertiajs/react';
import { useState } from 'react';

import { Botao, Campo } from '@/components/ui';
import { prefixoDoAparelho } from '@/fila';
import { centavos, reais } from '@/formatos';

export interface PedidoAReceber {
    id: number;
    numero: string;
    nome: string | null;
    entregador: string | null;
    falta_centavos: number;
    pagamento_previsto: 'pix_chave' | 'dinheiro' | 'cartao' | null;
    troco_para_centavos: number | null;
    pronto: boolean;
    /** Pedido do QR do balcão que o garçom leva até a mesa (D-128). */
    levar_na_mesa: string | null;
}

type Forma = 'dinheiro' | 'cartao' | 'pix_chave';

const FORMAS: [Forma, string][] = [
    ['dinheiro', 'Dinheiro'],
    ['cartao', 'Cartão'],
    ['pix_chave', 'Pix (conferi no banco)'],
];

/** Como o cliente disse que ia pagar, para o operador conferir. */
export function previsto(pedido: PedidoAReceber): string | null {
    if (pedido.pagamento_previsto === 'dinheiro')
        return pedido.troco_para_centavos
            ? `Vai pagar em dinheiro, troco para ${reais(pedido.troco_para_centavos)}`
            : 'Vai pagar em dinheiro';
    if (pedido.pagamento_previsto === 'cartao') return 'Vai pagar no cartão';
    if (pedido.pagamento_previsto === 'pix_chave') return 'Escolheu Pix';
    return null;
}

/** Forma, troco e cartão do que falta; sem nada a pagar, só o botão. */
export function ReceberPedido({
    acao,
    pedido,
    rotulo,
    erro,
}: {
    acao: string;
    pedido: PedidoAReceber;
    /** Texto do botão; o valor entra quando há o que receber. */
    rotulo: string;
    erro?: string;
}) {
    const [forma, setForma] = useState<Forma>(pedido.pagamento_previsto ?? 'dinheiro');
    const [recebido, setRecebido] = useState(
        pedido.troco_para_centavos ? String(pedido.troco_para_centavos / 100).replace('.', ',') : '',
    );
    const [cartaoTipo, setCartaoTipo] = useState('credito');
    const [bandeira, setBandeira] = useState('');
    const [enviando, setEnviando] = useState(false);
    const falta = pedido.falta_centavos;
    const recebidoEmCentavos = recebido.trim() ? centavos(recebido) : null;
    const troco = forma === 'dinheiro' && recebidoEmCentavos !== null ? recebidoEmCentavos - falta : 0;

    const enviar = () =>
        router.post(
            acao,
            {
                aparelho: prefixoDoAparelho(),
                forma: falta > 0 ? forma : null,
                recebido_centavos: forma === 'dinheiro' ? recebidoEmCentavos : null,
                cartao_tipo: forma === 'cartao' ? cartaoTipo : null,
                bandeira: forma === 'cartao' ? bandeira : null,
            },
            {
                preserveScroll: true,
                onStart: () => setEnviando(true),
                onFinish: () => setEnviando(false),
            },
        );

    if (falta === 0)
        return (
            <div className="flex flex-col gap-2">
                <p className="font-semibold">Pago.</p>
                <Botao variante="principal" className="self-start" disabled={enviando} onClick={enviar}>
                    {rotulo}
                </Botao>
                {erro && <p className="text-apoio text-ketchup">{erro}</p>}
            </div>
        );

    return (
        <div className="flex flex-col gap-3">
            <fieldset className="flex flex-wrap gap-x-4">
                <legend className="mb-1 font-semibold">Como pagou {reais(falta)}</legend>
                {FORMAS.map(([valor, nome]) => (
                    <label key={valor} className="flex min-h-11 items-center gap-2">
                        <input
                            type="radio"
                            name={`forma-${pedido.id}`}
                            className="size-5 accent-chapa"
                            checked={forma === valor}
                            onChange={() => setForma(valor)}
                        />
                        {nome}
                    </label>
                ))}
            </fieldset>
            {forma === 'dinheiro' && (
                <Campo
                    rotulo="Recebido em dinheiro (R$)"
                    inputMode="decimal"
                    ajuda={troco > 0 ? `Troco: ${reais(troco)}` : 'Vazio: o valor exato.'}
                    value={recebido}
                    onChange={(evento) => setRecebido(evento.target.value)}
                />
            )}
            {forma === 'cartao' && (
                <div className="flex flex-wrap gap-3">
                    <label className="flex flex-col gap-1">
                        <span className="font-semibold">Tipo</span>
                        <select
                            value={cartaoTipo}
                            onChange={(evento) => setCartaoTipo(evento.target.value)}
                            className="min-h-11 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3"
                        >
                            <option value="credito">Crédito</option>
                            <option value="debito">Débito</option>
                        </select>
                    </label>
                    <Campo rotulo="Bandeira" value={bandeira} onChange={(evento) => setBandeira(evento.target.value)} />
                </div>
            )}
            {erro && <p className="text-apoio text-ketchup">{erro}</p>}
            <Botao variante="principal" className="self-start" disabled={enviando} onClick={enviar}>
                {rotulo} · {reais(falta)}
            </Botao>
        </div>
    );
}
