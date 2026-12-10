import { useForm } from '@inertiajs/react';
import { Plus, Trash2 } from 'lucide-react';
import type { FormEvent } from 'react';

import { Aviso, Botao } from '@/components/ui';

export interface FaixaDeTempo {
    de_km: number;
    ate_km: number;
    minimo: number;
    maximo: number;
}

export interface Tempos {
    perfil: string;
    faixas: FaixaDeTempo[];
    alem_do_raio: 'bloquear' | 'acrescentar';
    minutos_por_km_extra: number;
    preparo_medio: number;
}

export interface PerfilDeTransito {
    chave: string;
    nome: string;
    faixas: FaixaDeTempo[];
}

const CAMPO =
    'numeros h-11 w-20 rounded-ui border-[1.5px] border-linha bg-papel px-2 text-right focus-visible:border-chapa';

function iguais(a: FaixaDeTempo[], b: FaixaDeTempo[]) {
    return (
        a.length === b.length &&
        a.every(
            (faixa, indice) =>
                faixa.de_km === b[indice].de_km &&
                faixa.ate_km === b[indice].ate_km &&
                faixa.minimo === b[indice].minimo &&
                faixa.maximo === b[indice].maximo,
        )
    );
}

function km(valor: number) {
    return valor.toLocaleString('pt-BR', { maximumFractionDigits: 1 });
}

/** Cada faixa começa onde a anterior termina: sem buraco nem sobreposição. */
function encadear(faixas: FaixaDeTempo[]) {
    return faixas.map((faixa, indice) => ({ ...faixa, de_km: indice === 0 ? 0 : faixas[indice - 1].ate_km }));
}

function problema(faixa: FaixaDeTempo) {
    if (!(faixa.ate_km > faixa.de_km)) return 'O fim precisa ser maior que o início.';
    if (!(faixa.minimo >= 1) || !(faixa.maximo <= 180)) return 'Use de 1 a 180 minutos.';
    if (faixa.minimo > faixa.maximo) return 'O mínimo passa do máximo.';
    return null;
}

/**
 * Tempo de entrega = preparo médio + deslocamento da faixa. A tabela guarda só o deslocamento de ida;
 * a última coluna mostra o que o cliente vê com o preparo de agora.
 */
export function TempoDeEntrega({
    tempos,
    perfis,
    lojaLocalizada,
}: {
    tempos: Tempos;
    perfis: PerfilDeTransito[];
    lojaLocalizada: boolean;
}) {
    const formulario = useForm({
        faixas: tempos.faixas,
        alem_do_raio: tempos.alem_do_raio,
        minutos_por_km_extra: tempos.minutos_por_km_extra,
    });
    const { faixas, alem_do_raio, minutos_por_km_extra } = formulario.data;
    const erros = formulario.errors as Record<string, string>;
    const perfil = perfis.find((opcao) => iguais(opcao.faixas, faixas))?.chave ?? 'personalizado';
    const padrao = perfis.find((opcao) => opcao.chave === 'media') ?? perfis[0];
    const preparo = tempos.preparo_medio;
    const invalida = faixas.some((faixa) => problema(faixa) !== null);

    const mudar = (indice: number, campo: keyof FaixaDeTempo, valor: string) => {
        const numero = Number(valor.replace(',', '.'));
        formulario.setData(
            'faixas',
            encadear(faixas.map((faixa, i) => (i === indice ? { ...faixa, [campo]: numero } : faixa))),
        );
    };
    const acrescentar = () => {
        const ultima = faixas[faixas.length - 1];
        formulario.setData('faixas', [
            ...faixas,
            { de_km: ultima.ate_km, ate_km: ultima.ate_km + 2, minimo: ultima.maximo, maximo: ultima.maximo + 5 },
        ]);
    };
    const remover = (indice: number) => formulario.setData('faixas', encadear(faixas.filter((_, i) => i !== indice)));
    const restaurar = () =>
        formulario.setData({ faixas: padrao.faixas, alem_do_raio: 'acrescentar', minutos_por_km_extra: 3 });
    const salvar = (evento: FormEvent) => {
        evento.preventDefault();
        formulario.put('/entrega/tempos', { preserveScroll: true });
    };

    return (
        <form onSubmit={salvar} className="flex max-w-4xl flex-col gap-6">
            <p className="max-w-prose">
                Tempo que o cliente vê = <strong>preparo médio</strong> (agora{' '}
                <span className="numeros font-semibold">{preparo} min</span>, medido nos pedidos prontos dos últimos 30
                dias) + <strong>deslocamento</strong> da faixa de distância.
            </p>
            {!lojaLocalizada && (
                <Aviso tom="atencao">
                    O endereço da loja ainda não tem localização. Sem ela, o tempo usa a faixa do meio para todo pedido.
                    Informe o endereço em Configurações.
                </Aviso>
            )}

            <fieldset className="flex flex-col gap-2">
                <legend className="mb-2 font-semibold">Trânsito da sua cidade</legend>
                <div className="grid gap-2 sm:grid-cols-2 lg:grid-cols-4">
                    {[...perfis, { chave: 'personalizado', nome: 'Personalizado', faixas: [] }].map((opcao) => (
                        <label
                            key={opcao.chave}
                            className="flex min-h-14 cursor-pointer items-center gap-3 rounded-ui border-[1.5px] border-linha bg-papel px-3 py-2 has-checked:border-chapa has-checked:bg-balcao has-disabled:cursor-default"
                        >
                            <input
                                type="radio"
                                name="perfil_de_transito"
                                className="size-5 accent-chapa"
                                checked={perfil === opcao.chave}
                                disabled={opcao.chave === 'personalizado'}
                                onChange={() => formulario.setData('faixas', opcao.faixas)}
                            />
                            <span className="font-semibold">{opcao.nome}</span>
                        </label>
                    ))}
                </div>
                <p className="text-apoio text-chapa-suave">
                    O perfil preenche a tabela. Mudou um valor, vira personalizado.
                </p>
            </fieldset>

            {/* relative: o rótulo sr-only da coluna, absoluto, rolava a página inteira no celular. */}
            <div className="relative overflow-x-auto">
                <table className="numeros w-full text-right">
                    <caption className="sr-only">Deslocamento de ida por faixa de distância</caption>
                    <thead>
                        <tr className="border-b border-linha text-apoio">
                            <th className="py-2 text-left">De</th>
                            <th>Até (km)</th>
                            <th>Mínimo (min)</th>
                            <th>Máximo (min)</th>
                            <th>Cliente vê</th>
                            <th>
                                <span className="sr-only">Remover</span>
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {faixas.map((faixa, indice) => {
                            const erro = problema(faixa);
                            const linha = indice + 1;
                            return (
                                <tr key={indice} className="border-b border-linha align-top">
                                    <td className="py-3 text-left">{km(faixa.de_km)} km</td>
                                    <td className="py-1.5">
                                        <input
                                            aria-label={`Fim da faixa ${linha}, em km`}
                                            type="number"
                                            step="0.5"
                                            min={0.5}
                                            className={CAMPO}
                                            value={faixa.ate_km}
                                            onChange={(evento) => mudar(indice, 'ate_km', evento.target.value)}
                                        />
                                    </td>
                                    <td className="py-1.5">
                                        <input
                                            aria-label={`Deslocamento mínimo da faixa ${linha}, em minutos`}
                                            type="number"
                                            min={1}
                                            className={CAMPO}
                                            value={faixa.minimo}
                                            onChange={(evento) => mudar(indice, 'minimo', evento.target.value)}
                                        />
                                    </td>
                                    <td className="py-1.5">
                                        <input
                                            aria-label={`Deslocamento máximo da faixa ${linha}, em minutos`}
                                            type="number"
                                            min={1}
                                            className={CAMPO}
                                            value={faixa.maximo}
                                            onChange={(evento) => mudar(indice, 'maximo', evento.target.value)}
                                        />
                                    </td>
                                    <td className="py-3 font-semibold whitespace-nowrap">
                                        {erro ? (
                                            <span role="alert" className="text-apoio font-normal text-ketchup">
                                                {erro}
                                            </span>
                                        ) : (
                                            `${preparo + faixa.minimo} a ${preparo + faixa.maximo} min`
                                        )}
                                    </td>
                                    <td className="py-1.5 pl-2">
                                        <button
                                            type="button"
                                            aria-label={`Remover a faixa ${linha}`}
                                            disabled={faixas.length === 1}
                                            onClick={() => remover(indice)}
                                            className="pressiona inline-flex size-11 items-center justify-center rounded-ui text-chapa-suave hover:bg-balcao hover:text-ketchup disabled:opacity-30"
                                        >
                                            <Trash2 aria-hidden className="size-5" />
                                        </button>
                                    </td>
                                </tr>
                            );
                        })}
                    </tbody>
                </table>
            </div>
            {erros.faixas && (
                <p role="alert" className="text-ketchup">
                    {erros.faixas}
                </p>
            )}
            <Botao type="button" onClick={acrescentar} disabled={faixas.length >= 10} className="self-start">
                <Plus aria-hidden className="size-5" />
                Adicionar faixa
            </Botao>

            <fieldset className="flex flex-col gap-2">
                <legend className="mb-2 font-semibold">Além de {km(faixas[faixas.length - 1]?.ate_km ?? 0)} km</legend>
                <label className="flex min-h-11 items-center gap-2">
                    <input
                        type="radio"
                        name="alem_do_raio"
                        className="size-5 accent-chapa"
                        checked={alem_do_raio === 'bloquear'}
                        onChange={() => formulario.setData('alem_do_raio', 'bloquear')}
                    />
                    Bloquear o pedido (fora da área de entrega)
                </label>
                <label className="flex min-h-11 flex-wrap items-center gap-2">
                    <input
                        type="radio"
                        name="alem_do_raio"
                        className="size-5 accent-chapa"
                        checked={alem_do_raio === 'acrescentar'}
                        onChange={() => formulario.setData('alem_do_raio', 'acrescentar')}
                    />
                    Somar
                    <input
                        aria-label="Minutos por km extra"
                        type="number"
                        min={1}
                        max={30}
                        className={CAMPO}
                        value={minutos_por_km_extra}
                        disabled={alem_do_raio !== 'acrescentar'}
                        onChange={(evento) => formulario.setData('minutos_por_km_extra', Number(evento.target.value))}
                    />
                    minutos por km extra
                </label>
                {erros.minutos_por_km_extra && <p className="text-ketchup">{erros.minutos_por_km_extra}</p>}
            </fieldset>

            <div className="flex flex-wrap gap-3">
                <Botao type="submit" disabled={formulario.processing || invalida}>
                    Salvar alterações
                </Botao>
                <Botao type="button" onClick={restaurar}>
                    Restaurar padrão
                </Botao>
                {perfil === 'personalizado' && (
                    <span className="self-center text-apoio text-chapa-suave">Perfil personalizado</span>
                )}
            </div>
        </form>
    );
}
