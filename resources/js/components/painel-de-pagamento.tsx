import { X } from 'lucide-react';
import type { FormEvent, Ref } from 'react';
import { useEffect, useImperativeHandle, useRef, useState } from 'react';

import { QrCode } from '@/components/qr-code';
import { avisar } from '@/components/retorno';
import { Aviso, Botao, Campo } from '@/components/ui';
import { useOnline } from '@/conexao';
import { tokenCsrf } from '@/fila';
import { dinheiro, reais } from '@/formatos';
import { centavos } from '@/pages/Produtos/Index';
import { brCode } from '@/pix';

export type Forma = 'dinheiro' | 'cartao' | 'pix';

/** Chave Pix da loja, como o PDV recebe (src/http/handlers/pdv.rs). */
export interface DadosPix {
    chave: string;
    recebedor: string;
    cidade: string;
}

/** Uma parte do pagamento, no formato do evento `pagamento_registrado` (src/pagamentos.rs). */
export interface Parte {
    forma: 'dinheiro' | 'cartao' | 'pix_chave';
    valor_centavos: number;
    recebido_centavos?: number;
    cartao_tipo?: 'credito' | 'debito';
    bandeira?: string;
    /** Pix pela chave: o operador conferiu no banco (H102). */
    confirmado?: boolean;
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
    if (parte.forma === 'pix_chave') return 'Pix pela chave';
    if (parte.forma === 'dinheiro') {
        const recebido = parte.recebido_centavos ?? parte.valor_centavos;
        return recebido > parte.valor_centavos ? `Dinheiro (recebido ${reais(recebido)})` : 'Dinheiro';
    }
    return `Cartão de ${parte.cartao_tipo === 'credito' ? 'crédito' : 'débito'} ${parte.bandeira}`;
}

/** Pix pela chave (H101, RF-10 CA6, CA7, CA11): QR Code, copia e cola, valor e recebedor. */
function CobrancaPix({
    pix,
    venda,
    valor,
    aoPagar,
}: {
    pix: DadosPix;
    venda: string;
    valor: number;
    aoPagar: (confirmado: boolean) => void;
}) {
    const online = useOnline();
    const [imprimindo, setImprimindo] = useState(false);
    const codigo = brCode({ ...pix, valor_centavos: valor, venda });

    const imprimir = async () => {
        setImprimindo(true);
        try {
            const resposta = await fetch('/pix/impressoes', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                    Accept: 'application/json',
                    'X-XSRF-TOKEN': tokenCsrf(),
                },
                body: JSON.stringify({ venda, valor_centavos: valor }),
            });
            if (!resposta.ok) throw new Error(String(resposta.status));
            avisar('QR Code do Pix enviado para a impressora.');
        } catch {
            avisar('Não deu para mandar o QR Code para a impressora. Tente de novo.', 'erro');
        } finally {
            setImprimindo(false);
        }
    };

    return (
        <div className="flex flex-col gap-3">
            <QrCode texto={codigo} rotulo={`QR Code do Pix de ${reais(valor)}`} />
            <p className="placa text-center text-placa">{reais(valor)}</p>
            <p className="text-center">
                Para <strong>{pix.recebedor}</strong>
            </p>
            <label className="flex flex-col gap-1">
                <span className="font-semibold">Pix copia e cola</span>
                <textarea
                    readOnly
                    rows={3}
                    value={codigo}
                    onFocus={(evento) => evento.target.select()}
                    className="numeros resize-none rounded-ui border-[1.5px] border-chapa-suave bg-papel p-2 text-apoio break-all text-chapa"
                />
            </label>
            <div className="flex flex-wrap gap-2">
                <Botao
                    onClick={() => void navigator.clipboard?.writeText(codigo).then(() => avisar('Código copiado.'))}
                >
                    Copiar código
                </Botao>
                <Botao onClick={() => void imprimir()} disabled={!online || imprimindo}>
                    {imprimindo ? 'Enviando…' : 'Imprimir QR Code'}
                </Botao>
            </div>
            {!online && (
                <p className="text-apoio text-chapa-suave">
                    Sem internet: o QR Code funciona, a impressão espera a conexão.
                </p>
            )}
            <Aviso tom="atencao">
                O sistema não sabe se o Pix caiu. Confira no aplicativo do banco antes de tocar em Confirmar
                recebimento.
            </Aviso>
            <div className="flex flex-wrap gap-2">
                <Botao variante="principal" className="min-h-14" onClick={() => aoPagar(true)}>
                    Confirmar recebimento
                </Botao>
                <Botao className="min-h-14" onClick={() => aoPagar(false)}>
                    Confirmar depois
                </Botao>
            </div>
        </div>
    );
}

interface PainelProps {
    total: number;
    /** Chave Pix da loja; sem ela, o Pix fica desativado (H101 CA5). */
    pix: DadosPix | null;
    /** UUID da venda em aberto: identificador do Pix. */
    venda: string;
    /** Conclui a venda com o Pix do que falta, confirmado ou a confirmar (H102). */
    aoPagarPix: (confirmado: boolean) => void;
    partes: Parte[];
    forma: Forma;
    /** Valor digitado em dinheiro, que o F9 lança antes de concluir. */
    recebido: string;
    aoMudarRecebido: (texto: string) => void;
    aoTrocarForma: (forma: Forma) => void;
    aoMudarPartes: (partes: Parte[]) => void;
    aoVoltar: () => void;
    ref?: Ref<AcoesDoPagamento>;
}

/** O que o F9 do PDV pede ao painel: lançar o valor do formulário aberto. */
export interface AcoesDoPagamento {
    /** Partes com o valor digitado lançado; `null` quando o valor não serve (o erro aparece no campo). */
    lancar: () => Parte[] | null;
}

/** Painel de pagamento ao lado da comanda, no lugar da grade (docs/design.md, 6.1; H38). */
export function PainelDePagamento({
    total,
    pix,
    venda,
    aoPagarPix,
    partes,
    forma,
    recebido,
    aoMudarRecebido,
    aoTrocarForma,
    aoMudarPartes,
    aoVoltar,
    ref,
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

    function lancar(): Parte[] | null {
        if (forma === 'dinheiro') {
            const valor = centavos(recebido);
            if (!valor) return (setErro('Informe quanto o cliente entregou.'), null);
            return [...partes, parteEmDinheiro(valor, falta)];
        }
        const valor = centavos(valorNoCartao);
        if (!valor) return (setErro('Informe o valor no cartão.'), null);
        if (valor > falta) return (setErro(`No cartão, no máximo ${reais(falta)}.`), null);
        return [...partes, { forma: 'cartao', valor_centavos: valor, cartao_tipo: tipo, bandeira }];
    }
    useImperativeHandle(ref, () => ({ lancar }));

    const enviar = (evento: FormEvent) => {
        evento.preventDefault();
        const novas = lancar();
        if (novas) aoMudarPartes(novas);
    };
    // Troco enquanto o operador digita, antes de lançar (o cliente espera ouvindo o valor).
    const trocoAoVivo = forma === 'dinheiro' ? (centavos(recebido) ?? 0) - falta : 0;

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
                        ['pix', 'F4', 'Pix'],
                    ] as const
                ).map(([valor, atalho, nome]) => (
                    <Botao
                        key={valor}
                        atalho={atalho}
                        aria-pressed={forma === valor}
                        className="min-h-14 aria-pressed:bg-chapa aria-pressed:text-papel"
                        onClick={() => aoTrocarForma(valor)}
                        disabled={falta === 0 || (valor === 'pix' && !pix)}
                    >
                        {nome}
                    </Botao>
                ))}
            </div>

            {falta > 0 &&
                (forma === 'pix' ? (
                    pix && <CobrancaPix pix={pix} venda={venda} valor={falta} aoPagar={aoPagarPix} />
                ) : forma === 'dinheiro' ? (
                    <form onSubmit={enviar} aria-label="Pagar em dinheiro" className="flex flex-col gap-3">
                        <Campo
                            ref={campo}
                            rotulo="Valor recebido em dinheiro (R$)"
                            ajuda="O troco aparece enquanto você digita. F9 lança e conclui."
                            value={recebido}
                            onChange={(evento) => aoMudarRecebido(evento.target.value)}
                            inputMode="decimal"
                            autoComplete="off"
                            erro={erro || undefined}
                        />
                        {trocoAoVivo > 0 && (
                            <p className="placa text-placa" aria-live="polite">
                                Troco: <span className="numeros">{reais(trocoAoVivo)}</span>
                            </p>
                        )}
                        <Botao type="submit" className="min-h-14 self-start">
                            Lançar dinheiro
                        </Botao>
                    </form>
                ) : (
                    <form onSubmit={enviar} aria-label="Pagar no cartão" className="flex flex-col gap-3">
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
