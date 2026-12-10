// Entrega ou retirada no cardápio digital (H67, H68): endereço completo para entregar e a taxa da
// regra da loja, calculada pelo servidor e mostrada antes de confirmar.

import { useEffect, useId, useState } from 'react';

import { Aviso, Botao, Campo } from '@/components/ui';
import { reais } from '@/formatos';

export interface RegraDeEntrega {
    regra: 'fixa' | 'bairro' | 'distancia' | null;
    bairros: string[];
    /** Retirada é o preparo médio; entrega, preparo mais a faixa do meio até saber o endereço. */
    minutos: { retirada: number | null; entrega: [number, number] | null };
    /** Pedido mínimo da entrega, só no cardápio (H121); retirada não tem. */
    minimo_centavos?: number;
}

export type Endereco = {
    nome: string;
    telefone: string;
    logradouro: string;
    numero: string;
    bairro: string;
    cidade: string;
    referencia: string;
};

export interface EscolhaDeEntrega {
    tipo_de_entrega: 'entrega' | 'retirada';
    endereco: Endereco | null;
    latitude: number | null;
    longitude: number | null;
    /** Taxa calculada; null enquanto não há taxa válida para entregar. */
    taxa_centavos: number | null;
}

/** Cada escolha é uma faixa inteira tocável; a marcada fica com borda escura e fundo de balcão. */
export const OPCAO =
    'flex min-h-14 cursor-pointer items-center gap-3 rounded-ui border-[1.5px] border-linha px-4 font-semibold has-[:checked]:border-chapa has-[:checked]:bg-balcao';

const VAZIO: Endereco = { nome: '', telefone: '', logradouro: '', numero: '', bairro: '', cidade: '', referencia: '' };

export function EntregaDoPedido({
    regra,
    aoMudar,
}: {
    regra: RegraDeEntrega;
    aoMudar: (escolha: EscolhaDeEntrega) => void;
}) {
    const entrega = regra.regra !== null;
    const [tipo, setTipo] = useState<'entrega' | 'retirada'>(entrega ? 'entrega' : 'retirada');
    const [endereco, setEndereco] = useState<Endereco>(VAZIO);
    const [local, setLocal] = useState<{ latitude: number; longitude: number } | null>(null);
    const [taxa, setTaxa] = useState<number | null>(null);
    const [minutos, setMinutos] = useState<[number, number] | null>(null);
    const [motivo, setMotivo] = useState<string | null>(null);
    const [buscandoLocal, setBuscandoLocal] = useState(false);
    const nomeDoGrupo = useId();

    // Pergunta a taxa ao servidor quando muda o que ela depende (bairro ou localização).
    useEffect(() => {
        if (tipo !== 'entrega') return;
        if (regra.regra === 'bairro' && !endereco.bairro) return;
        if (regra.regra === 'distancia' && !local) return;
        const parametros = new URLSearchParams();
        if (endereco.bairro) parametros.set('bairro', endereco.bairro);
        if (local) {
            parametros.set('latitude', String(local.latitude));
            parametros.set('longitude', String(local.longitude));
        }
        const controle = new AbortController();
        fetch(`${window.location.pathname}/taxa?${parametros}`, {
            signal: controle.signal,
            headers: { Accept: 'application/json' },
        })
            .then(async (resposta) => {
                const corpo = await resposta.json();
                if (resposta.ok) {
                    setTaxa(corpo.taxa_centavos);
                    setMinutos(corpo.minutos ?? null);
                    setMotivo(null);
                } else {
                    setTaxa(null);
                    setMinutos(null);
                    setMotivo(corpo.motivo ?? 'Não foi possível calcular a taxa.');
                }
            })
            .catch(() => {
                if (!controle.signal.aborted) setMotivo('Sem conexão para calcular a taxa.');
            });
        return () => controle.abort();
    }, [tipo, regra.regra, endereco.bairro, local]);

    useEffect(() => {
        aoMudar({
            tipo_de_entrega: tipo,
            endereco: tipo === 'entrega' ? endereco : null,
            latitude: tipo === 'entrega' ? (local?.latitude ?? null) : null,
            longitude: tipo === 'entrega' ? (local?.longitude ?? null) : null,
            taxa_centavos: tipo === 'entrega' ? taxa : 0,
        });
    }, [tipo, endereco, local, taxa, aoMudar]);

    const campo = (nome: keyof Endereco) => ({
        value: endereco[nome],
        onChange: (evento: { target: { value: string } }) =>
            setEndereco((atual) => ({ ...atual, [nome]: evento.target.value })),
    });

    const usarLocalizacao = () => {
        setBuscandoLocal(true);
        navigator.geolocation.getCurrentPosition(
            (posicao) => {
                setLocal({ latitude: posicao.coords.latitude, longitude: posicao.coords.longitude });
                setBuscandoLocal(false);
            },
            () => {
                setMotivo('Não deu para ler a localização. Libere o acesso no navegador e tente de novo.');
                setBuscandoLocal(false);
            },
            { enableHighAccuracy: true, timeout: 15_000 },
        );
    };

    return (
        <section aria-label="Entrega" className="flex flex-col gap-4">
            <fieldset className="flex flex-col gap-2">
                <legend className="mb-2 text-produto font-bold">Como quer receber?</legend>
                {entrega && (
                    <label className={OPCAO}>
                        <input
                            type="radio"
                            className="size-5 accent-chapa"
                            name={nomeDoGrupo}
                            checked={tipo === 'entrega'}
                            onChange={() => setTipo('entrega')}
                        />
                        Entrega
                    </label>
                )}
                <label className={OPCAO}>
                    <input
                        type="radio"
                        className="size-5 accent-chapa"
                        name={nomeDoGrupo}
                        checked={tipo === 'retirada'}
                        onChange={() => setTipo('retirada')}
                    />
                    Retirar no balcão
                </label>
            </fieldset>
            <TempoEstimado minutos={tipo === 'entrega' ? (minutos ?? regra.minutos.entrega) : regra.minutos.retirada} />
            {tipo === 'entrega' && (
                <div className="flex flex-col gap-3">
                    <Campo rotulo="Seu nome" autoComplete="name" required {...campo('nome')} />
                    <Campo
                        rotulo="Celular com DDD"
                        type="tel"
                        autoComplete="tel"
                        required
                        ajuda="Se você já falou com a loja pelo WhatsApp, avisamos por lá quando sair."
                        {...campo('telefone')}
                    />
                    <Campo rotulo="Rua" autoComplete="address-line1" required {...campo('logradouro')} />
                    <Campo rotulo="Número" required {...campo('numero')} />
                    {regra.regra === 'bairro' ? (
                        <label className="flex flex-col gap-1">
                            <span className="font-semibold">Bairro</span>
                            <select
                                required
                                className="min-h-12 rounded-ui border-2 border-chapa-suave bg-papel px-3"
                                {...campo('bairro')}
                            >
                                <option value="">Escolha o bairro</option>
                                {regra.bairros.map((bairro) => (
                                    <option key={bairro}>{bairro}</option>
                                ))}
                            </select>
                        </label>
                    ) : (
                        <Campo rotulo="Bairro" required {...campo('bairro')} />
                    )}
                    <Campo rotulo="Cidade" autoComplete="address-level2" required {...campo('cidade')} />
                    <Campo rotulo="Referência (opcional)" {...campo('referencia')} />
                    {regra.regra === 'distancia' && (
                        <Botao onClick={usarLocalizacao} disabled={buscandoLocal}>
                            {local ? 'Localização lida. Ler de novo' : 'Usar minha localização para a taxa'}
                        </Botao>
                    )}
                    {taxa !== null && (
                        <p className="text-produto font-semibold" aria-live="polite">
                            Taxa de entrega: <span className="numeros">{reais(taxa)}</span>
                        </p>
                    )}
                    {motivo && (
                        <Aviso tom="erro">
                            <p>{motivo}</p>
                        </Aviso>
                    )}
                </div>
            )}
        </section>
    );
}

export function textoDosMinutos(minutos: number | [number, number] | null): string | null {
    if (minutos === null) return null;
    const [minimo, maximo] = Array.isArray(minutos) ? minutos : [minutos, minutos];
    return minimo === maximo ? `${minimo} min` : `${minimo} a ${maximo} min`;
}

function TempoEstimado({ minutos }: { minutos: number | [number, number] | null }) {
    const texto = textoDosMinutos(minutos);
    if (!texto) return null;
    return <p className="text-apoio text-chapa-suave">Tempo estimado: {texto}.</p>;
}
