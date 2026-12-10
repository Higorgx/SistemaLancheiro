// Painel lateral do PDV para montar o item com opções, adicionais e escolhas de combo (H32).
// Fica ao lado da comanda, sem janela por cima da tela (docs/design.md, 6.1).

import { useId, useState } from 'react';

import type { Catalogo, Grupo, Opcao, Produto } from '@/catalogo';
import { Botao } from '@/components/ui';
import { reais } from '@/formatos';

export interface Escolha {
    grupo_id: number;
    grupo: string;
    opcao_id: number;
    nome: string;
    preco_centavos: number;
}

export interface ItemMontado {
    produto: Produto;
    escolhas: Escolha[];
    observacao: string;
    /** Itens fixos do combo, como "1 X-Burger". */
    inclui: string[];
    /** Preço de uma unidade: o do produto (ou do combo) mais as opções pagas (`catalogo::preco_do_item`). */
    preco_centavos: number;
}

export function gruposDe(catalogo: Catalogo, produto: Produto): Grupo[] {
    return catalogo.grupos.filter((grupo) => grupo.produto_id === produto.id);
}

export function itensFixos(catalogo: Catalogo, produto: Produto): string[] {
    return catalogo.itens_do_combo
        .filter((item) => item.combo_id === produto.id)
        .map((item) => {
            const nome = catalogo.produtos.find((outro) => outro.id === item.produto_id)?.nome ?? 'Produto removido';
            return `${item.quantidade} ${nome}`;
        });
}

function regra(grupo: Grupo): string {
    if (grupo.minimo > 0) {
        return grupo.minimo === grupo.maximo
            ? `obrigatório, escolher ${grupo.minimo}`
            : `obrigatório, de ${grupo.minimo} a ${grupo.maximo}`;
    }
    return grupo.maximo === 1 ? 'opcional, até 1' : `opcional, até ${grupo.maximo}`;
}

function Opcoes({
    grupo,
    marcadas,
    aoMudar,
}: {
    grupo: Grupo;
    marcadas: number[];
    aoMudar: (marcadas: number[]) => void;
}) {
    const nome = useId();
    const unica = grupo.maximo === 1;
    const cheio = marcadas.length >= grupo.maximo;

    function alternar(opcao: Opcao) {
        if (unica) {
            aoMudar(marcadas.includes(opcao.id) && grupo.minimo === 0 ? [] : [opcao.id]);
        } else {
            aoMudar(marcadas.includes(opcao.id) ? marcadas.filter((id) => id !== opcao.id) : [...marcadas, opcao.id]);
        }
    }

    return (
        <fieldset className="flex flex-col gap-2">
            <legend className="mb-2 flex flex-wrap items-baseline gap-2">
                <span className="font-semibold">{grupo.nome}</span>
                <span className="text-chapa-suave">{regra(grupo)}</span>
            </legend>
            {grupo.opcoes.map((opcao) => {
                const marcada = marcadas.includes(opcao.id);
                return (
                    <label
                        key={opcao.id}
                        className="flex min-h-12 cursor-pointer items-center gap-3 rounded-ui border-2 border-linha bg-papel px-3 has-checked:border-chapa has-disabled:cursor-not-allowed has-disabled:opacity-60"
                    >
                        <input
                            type={unica ? 'radio' : 'checkbox'}
                            name={nome}
                            checked={marcada}
                            disabled={!unica && !marcada && cheio}
                            onChange={() => alternar(opcao)}
                            onClick={() => unica && marcada && alternar(opcao)}
                            className="size-5 accent-chapa"
                        />
                        <span className="flex-1">{opcao.nome}</span>
                        {/* Grátis aparece sem valor (H32 CA2). */}
                        {opcao.preco_centavos > 0 && (
                            <span className="numeros font-semibold">+ {reais(opcao.preco_centavos)}</span>
                        )}
                    </label>
                );
            })}
        </fieldset>
    );
}

export function PainelDeOpcoes({
    catalogo,
    produto,
    aoAdicionar,
    aoVoltar,
}: {
    catalogo: Catalogo;
    produto: Produto;
    aoAdicionar: (item: ItemMontado) => void;
    aoVoltar: () => void;
}) {
    const grupos = gruposDe(catalogo, produto);
    const inclui = produto.combo ? itensFixos(catalogo, produto) : [];
    const [marcadas, setMarcadas] = useState<Record<number, number[]>>({});
    const [observacao, setObservacao] = useState('');
    const campoObservacao = useId();

    const escolhas: Escolha[] = grupos.flatMap((grupo) =>
        grupo.opcoes
            .filter((opcao) => (marcadas[grupo.id] ?? []).includes(opcao.id))
            .map((opcao) => ({
                grupo_id: grupo.id,
                grupo: grupo.nome,
                opcao_id: opcao.id,
                nome: opcao.nome,
                preco_centavos: opcao.preco_centavos,
            })),
    );
    const faltando = grupos.filter((grupo) => (marcadas[grupo.id] ?? []).length < grupo.minimo);
    const preco = produto.preco_centavos + escolhas.reduce((soma, escolha) => soma + escolha.preco_centavos, 0);
    const adicionar = () =>
        aoAdicionar({ produto, escolhas, observacao: observacao.trim(), inclui, preco_centavos: preco });

    return (
        <section aria-label={`Montar ${produto.nome}`} className="flex flex-col gap-5 bg-papel p-5">
            <header className="flex flex-wrap items-baseline justify-between gap-2">
                <h2 className="placa text-secao">{produto.nome}</h2>
                <span className="numeros font-semibold">{reais(produto.preco_centavos)}</span>
            </header>
            {inclui.length > 0 && <p>Inclui {inclui.join(', ')}.</p>}
            {grupos.map((grupo) => (
                <Opcoes
                    key={grupo.id}
                    grupo={grupo}
                    marcadas={marcadas[grupo.id] ?? []}
                    aoMudar={(novas) => setMarcadas((atuais) => ({ ...atuais, [grupo.id]: novas }))}
                />
            ))}
            <div className="flex flex-col gap-1">
                <label htmlFor={campoObservacao} className="font-semibold">
                    Observação
                </label>
                <input
                    id={campoObservacao}
                    value={observacao}
                    maxLength={140}
                    autoComplete="off"
                    onChange={(evento) => setObservacao(evento.target.value)}
                    onKeyDown={(evento) => {
                        if (evento.key !== 'Enter' || faltando.length > 0) return;
                        evento.preventDefault();
                        adicionar();
                    }}
                    placeholder="Ex.: sem cebola; Enter adiciona"
                    className="min-h-12 rounded-ui border-2 border-chapa-suave bg-papel px-3 focus-visible:border-azulejo"
                />
            </div>
            {faltando.length > 0 && (
                <p className="text-chapa-suave">Falta escolher: {faltando.map((grupo) => grupo.nome).join(', ')}.</p>
            )}
            <div className="flex flex-wrap gap-3">
                <Botao onClick={aoVoltar}>Voltar</Botao>
                <Botao variante="principal" className="flex-1" disabled={faltando.length > 0} onClick={adicionar}>
                    Adicionar {reais(preco)}
                </Botao>
            </div>
        </section>
    );
}
