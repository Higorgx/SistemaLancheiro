import { X } from 'lucide-react';
import type { FormEvent } from 'react';
import { useEffect, useRef, useState } from 'react';

import { Botao, Campo } from '@/components/ui';
import { dinheiro, reais } from '@/formatos';
import { centavos } from '@/pages/Produtos/Index';

export type Forma = 'dinheiro' | 'cartao';

/** Uma parte do pagamento, no formato do evento `pagamento_registrado` (src/pagamentos.rs). */
export interface Parte {
    forma: Forma;
    valor_centavos: number;
    recebido_centavos?: number;
    cartao_tipo?: 'credito' | 'debito';
    bandeira?: string;
}

const BANDEIRAS = ['Visa', 'Mastercard', 'Elo', 'Hipercard', 'American Express', 'Outra'];

export function somaDasPartes(partes: Parte[]): number {
    return partes.reduce((soma, parte) => soma + parte.valor_centavos, 0);
}

export function trocoDasPartes(partes: Parte[]): number {
    return partes.reduce(
        (soma, parte) => soma + (parte.recebido_centavos ?? parte.valor_centavos) - parte.valor_centavos,
        0,
    );
}

/**
 * Parte em dinheiro: o valor que entra na venda é o que falta, e o que o cliente deu a mais vira
 * troco (RF-10 CA3).
 */
export function parteEmDinheiro(recebido: number, falta: number): Parte {
    return { forma: 'dinheiro', valor_centavos: Math.min(recebido, falta), recebido_centavos: recebido };
}

function descricao(parte: Parte): string {
    if (parte.forma === 'dinheiro') {
        const recebido = parte.recebido_centavos ?? parte.valor_centavos;
        return recebido > parte.valor_centavos ? `Dinheiro (recebido ${reais(recebido)})` : 'Dinheiro';
    }
    return `Cartão de ${parte.cartao_tipo === 'credito' ? 'crédito' : 'débito'} ${parte.bandeira}`;
}

interface PainelProps {
    total: number;
    partes: Parte[];
    forma: Forma;
    /** Valor digitado em dinheiro, que o F9 lança antes de concluir. */
    recebido: string;
    aoMudarRecebido: (texto: string) => void;
    aoTrocarForma: (forma: Forma) => void;
    aoMudarPartes: (partes: Parte[]) => void;
    aoVoltar: () => void;
}

/** Painel de pagamento ao lado da comanda, no lugar da grade (docs/design.md, 6.1; H38). */
export function PainelDePagamento({
    total,
    partes,
    forma,
    recebido,
    aoMudarRecebido,
    aoTrocarForma,
    aoMudarPartes,
    aoVoltar,
}: PainelProps) {
    const pago = somaDasPartes(partes);
    const falta = total - pago;
    const troco = trocoDasPartes(partes);
    const [tipo, setTipo] = useState<'credito' | 'debito'>('debito');
    const [bandeira, setBandeira] = useState(BANDEIRAS[0]);
    const [valorNoCartao, setValorNoCartao] = useState(dinheiro(falta));
    const [erro, setErro] = useState('');
    const campo = useRef<HTMLInputElement>(null);

    useEffect(() => {
        setValorNoCartao(dinheiro(falta));
        setErro('');
        campo.current?.focus();
        campo.current?.select();
    }, [forma, falta]);

    const lancarDinheiro = (evento: FormEvent) => {
        evento.preventDefault();
        const valor = centavos(recebido);
        if (!valor) return setErro('Informe quanto o cliente entregou.');
        aoMudarPartes([...partes, parteEmDinheiro(valor, falta)]);
    };

    const lancarCartao = (evento: FormEvent) => {
        evento.preventDefault();
        const valor = centavos(valorNoCartao);
        if (!valor) return setErro('Informe o valor no cartão.');
        if (valor > falta) return setErro(`No cartão, no máximo ${reais(falta)}.`);
        aoMudarPartes([...partes, { forma: 'cartao', valor_centavos: valor, cartao_tipo: tipo, bandeira }]);
    };

    return (
        <section aria-label="Pagamento" className="flex flex-col gap-4 rounded-ui bg-papel p-4">
            <header className="flex items-baseline justify-between gap-2">
                <h2 className="placa text-placa">Receber {reais(total)}</h2>
                <Botao onClick={aoVoltar}>Voltar aos produtos</Botao>
            </header>

            <div role="group" aria-label="Forma de pagamento" className="flex flex-wrap gap-2">
                {(
                    [
                        ['dinheiro', 'F2', 'Dinheiro'],
                        ['cartao', 'F3', 'Cartão'],
                    ] as const
                ).map(([valor, atalho, nome]) => (
                    <Botao
                        key={valor}
                        atalho={atalho}
                        aria-pressed={forma === valor}
                        className="min-h-14 aria-pressed:bg-chapa aria-pressed:text-papel"
                        onClick={() => aoTrocarForma(valor)}
                        disabled={falta === 0}
                    >
                        {nome}
                    </Botao>
                ))}
            </div>

            {falta > 0 &&
                (forma === 'dinheiro' ? (
                    <form onSubmit={lancarDinheiro} aria-label="Pagar em dinheiro" className="flex flex-col gap-3">
                        <Campo
                            ref={campo}
                            rotulo="Valor recebido em dinheiro (R$)"
                            ajuda="Se o cliente der mais que o que falta, o troco aparece abaixo."
                            value={recebido}
                            onChange={(evento) => aoMudarRecebido(evento.target.value)}
                            inputMode="decimal"
                            autoComplete="off"
                            erro={erro || undefined}
                        />
                        <Botao type="submit" className="min-h-14 self-start">
                            Lançar dinheiro
                        </Botao>
                    </form>
                ) : (
                    <form onSubmit={lancarCartao} aria-label="Pagar no cartão" className="flex flex-col gap-3">
                        <fieldset className="flex gap-2">
                            <legend className="mb-1 font-semibold">Tipo do cartão</legend>
                            {(
                                [
                                    ['debito', 'Débito'],
                                    ['credito', 'Crédito'],
                                ] as const
                            ).map(([valor, nome]) => (
                                <label
                                    key={valor}
                                    className="flex min-h-11 flex-1 cursor-pointer items-center gap-3 rounded-ui border-[1.5px] border-chapa-suave px-3 has-checked:border-chapa"
                                >
                                    <input
                                        type="radio"
                                        name="cartao_tipo"
                                        checked={tipo === valor}
                                        onChange={() => setTipo(valor)}
                                        className="size-5 accent-(--color-chapa)"
                                    />
                                    {nome}
                                </label>
                            ))}
                        </fieldset>
                        <label className="flex flex-col gap-1">
                            <span className="font-semibold">Bandeira</span>
                            <select
                                value={bandeira}
                                onChange={(evento) => setBandeira(evento.target.value)}
                                className="min-h-11 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3 text-corpo text-chapa hover:border-chapa focus-visible:border-azulejo"
                            >
                                {BANDEIRAS.map((nome) => (
                                    <option key={nome}>{nome}</option>
                                ))}
                            </select>
                        </label>
                        <Campo
                            ref={campo}
                            rotulo="Valor no cartão (R$)"
                            value={valorNoCartao}
                            onChange={(evento) => setValorNoCartao(evento.target.value)}
                            inputMode="decimal"
                            autoComplete="off"
                            erro={erro || undefined}
                        />
                        <Botao type="submit" className="min-h-14 self-start">
                            Lançar cartão
                        </Botao>
                    </form>
                ))}

            {partes.length > 0 && (
                <ul aria-label="Partes do pagamento" className="flex flex-col gap-2">
                    {partes.map((parte, posicao) => (
                        <li key={posicao} className="flex items-center justify-between gap-3">
                            <span>{descricao(parte)}</span>
                            <span className="flex items-center gap-2">
                                <span className="numeros font-semibold">{reais(parte.valor_centavos)}</span>
                                <button
                                    type="button"
                                    aria-label={`Tirar ${descricao(parte)}`}
                                    onClick={() => aoMudarPartes(partes.filter((_, outra) => outra !== posicao))}
                                    className="pressiona inline-flex size-11 items-center justify-center rounded-ui text-chapa-suave hover:bg-balcao hover:text-chapa"
                                >
                                    <X aria-hidden className="size-4" />
                                </button>
                            </span>
                        </li>
                    ))}
                </ul>
            )}

            <dl className="placa flex flex-col gap-1 text-preco" aria-live="polite">
                <div className="flex justify-between">
                    <dt>Pago</dt>
                    <dd className="numeros">{reais(pago)}</dd>
                </div>
                {falta > 0 ? (
                    <div className="flex justify-between text-ketchup">
                        <dt>Falta</dt>
                        <dd className="numeros">{reais(falta)}</dd>
                    </div>
                ) : (
                    <div className="flex justify-between">
                        <dt>Troco</dt>
                        <dd className="numeros">{reais(troco)}</dd>
                    </div>
                )}
            </dl>
        </section>
    );
}
