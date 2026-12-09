// Conta da mesa (H73): divisão igual, por item ou por pessoa, e cada parte recebida no caixa aberto
// deste aparelho pelas regras do RF-10 (dinheiro com troco ou cartão).

import { router } from '@inertiajs/react';
import { useState } from 'react';

import { Aviso, Botao, Campo } from '@/components/ui';
import { dinheiro, reais } from '@/formatos';
import { prefixoDoAparelho } from '@/fila';
import { centavos } from '@/pages/Produtos/Index';
import type { ComandaDaMesa } from '@/pages/Mesas/Show';

/** Mesma regra de `mesas::dividir_igual`: os centavos que sobram ficam na primeira parte. */
function dividirIgual(total: number, pessoas: number): number[] {
    if (pessoas < 1 || total < pessoas) return [total];
    const demais = Math.floor(total / pessoas);
    return [total - demais * (pessoas - 1), ...Array<number>(pessoas - 1).fill(demais)];
}

export function ContaDaMesa({ mesa, comandas, erro }: { mesa: number; comandas: ComandaDaMesa[]; erro?: string }) {
    const [comanda, setComanda] = useState('');
    const [pessoas, setPessoas] = useState('2');
    const [itens, setItens] = useState<number[]>([]);
    const [forma, setForma] = useState<'dinheiro' | 'cartao'>('dinheiro');
    const [valor, setValor] = useState('');
    const [recebido, setRecebido] = useState('');
    const [cartaoTipo, setCartaoTipo] = useState('credito');
    const [bandeira, setBandeira] = useState('');
    const [enviando, setEnviando] = useState(false);

    const escolhidas = comandas.filter((outra) => !comanda || String(outra.id) === comanda);
    const falta = escolhidas.reduce((soma, outra) => soma + outra.total_centavos - outra.pago_centavos, 0);
    const partes = dividirIgual(falta, Number(pessoas) || 1);
    const todosOsItens = escolhidas.flatMap((outra) => outra.itens);
    const somaDosItens = todosOsItens
        .filter((item) => itens.includes(item.id))
        .reduce((soma, item) => soma + item.preco_centavos * item.quantidade, 0);

    const receber = () =>
        router.post(
            `/mesas/${mesa}/pagamentos`,
            {
                aparelho: prefixoDoAparelho(),
                comanda_id: comanda ? Number(comanda) : null,
                forma,
                valor_centavos: centavos(valor) ?? 0,
                recebido_centavos: forma === 'dinheiro' && recebido ? centavos(recebido) : null,
                cartao_tipo: forma === 'cartao' ? cartaoTipo : null,
                bandeira: forma === 'cartao' ? bandeira : null,
            },
            {
                preserveScroll: true,
                onStart: () => setEnviando(true),
                onFinish: () => setEnviando(false),
                onSuccess: () => {
                    setValor('');
                    setRecebido('');
                    setItens([]);
                },
            },
        );

    return (
        <section aria-labelledby="conta" className="flex flex-col gap-4 rounded-ui border-[1.5px] border-linha p-4">
            <h2 id="conta" className="placa text-secao">
                Conta
            </h2>
            <label className="flex flex-col gap-1">
                <span className="font-semibold">Pagar</span>
                <select
                    value={comanda}
                    onChange={(evento) => setComanda(evento.target.value)}
                    className="min-h-11 rounded-ui border-[1.5px] border-chapa-suave bg-papel px-3"
                >
                    <option value="">Mesa inteira</option>
                    {comandas.map((outra) => (
                        <option key={outra.id} value={outra.id}>
                            {outra.pessoa ?? 'Comanda da mesa'}: {reais(outra.total_centavos - outra.pago_centavos)}
                        </option>
                    ))}
                </select>
            </label>
            <p className="text-lg font-bold">
                Falta pagar: <span className="numeros">{reais(falta)}</span>
            </p>

            <details>
                <summary className="cursor-pointer font-semibold">Dividir igual</summary>
                <div className="mt-2 flex flex-col gap-2">
                    <Campo
                        rotulo="Pessoas"
                        type="number"
                        min={1}
                        max={50}
                        value={pessoas}
                        onChange={(evento) => setPessoas(evento.target.value)}
                    />
                    <ul aria-label="Partes iguais" className="flex flex-wrap gap-2">
                        {partes.map((parte, posicao) => (
                            <li key={posicao}>
                                <Botao onClick={() => setValor(dinheiro(parte))}>
                                    Parte {posicao + 1}: {reais(parte)}
                                </Botao>
                            </li>
                        ))}
                    </ul>
                </div>
            </details>

            <details>
                <summary className="cursor-pointer font-semibold">Dividir por item</summary>
                <div className="mt-2 flex flex-col gap-2">
                    {todosOsItens.map((item) => (
                        <label key={item.id} className="flex min-h-11 items-center gap-2">
                            <input
                                type="checkbox"
                                checked={itens.includes(item.id)}
                                onChange={(evento) =>
                                    setItens((atuais) =>
                                        evento.target.checked
                                            ? [...atuais, item.id]
                                            : atuais.filter((outro) => outro !== item.id),
                                    )
                                }
                            />
                            {item.quantidade} {item.nome} ({dinheiro(item.preco_centavos * item.quantidade)})
                        </label>
                    ))}
                    <Botao disabled={somaDosItens === 0} onClick={() => setValor(dinheiro(somaDosItens))}>
                        Usar a soma: {reais(somaDosItens)}
                    </Botao>
                </div>
            </details>

            <fieldset className="flex flex-wrap gap-4">
                <legend className="mb-1 font-semibold">Forma</legend>
                <label className="flex min-h-11 items-center gap-2">
                    <input
                        type="radio"
                        name="forma"
                        checked={forma === 'dinheiro'}
                        onChange={() => setForma('dinheiro')}
                    />
                    Dinheiro
                </label>
                <label className="flex min-h-11 items-center gap-2">
                    <input type="radio" name="forma" checked={forma === 'cartao'} onChange={() => setForma('cartao')} />
                    Cartão
                </label>
            </fieldset>
            <Campo
                rotulo="Valor desta parte (R$)"
                inputMode="decimal"
                value={valor}
                onChange={(evento) => setValor(evento.target.value)}
                erro={erro}
            />
            {forma === 'dinheiro' ? (
                <Campo
                    rotulo="Recebido em dinheiro (R$)"
                    inputMode="decimal"
                    ajuda="Vazio: o valor exato."
                    value={recebido}
                    onChange={(evento) => setRecebido(evento.target.value)}
                />
            ) : (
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
            {falta === 0 && (
                <Aviso tom="informacao">
                    <p>Nada a pagar nesta comanda.</p>
                </Aviso>
            )}
            <Botao variante="principal" disabled={enviando || falta === 0 || !valor} onClick={receber}>
                Receber {valor ? `R$ ${valor}` : 'parte'}
            </Botao>
        </section>
    );
}
