// Entrega ou retirada no cardápio digital (H67, H68): endereço completo para entregar e a taxa da
// regra da loja, calculada pelo servidor e mostrada antes de confirmar.

import { useEffect, useId, useState } from 'react';

import { enderecoDoPonto, MapaComPino, useCep, type EnderecoAchado, type Local } from '@/components/endereco-da-loja';
import type { ClienteDoCardapio, EnderecoSalvo } from '@/components/conta-do-cardapio';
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
    cep: string;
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
    /** Na retirada, a mesa onde a loja leva o pedido; "" é mesa escolhida sem número; null é balcão. */
    levar_na_mesa: string | null;
}

/** Cada escolha é uma faixa inteira tocável; a marcada fica com borda escura e fundo de balcão. */
export const OPCAO =
    'flex min-h-14 cursor-pointer items-center gap-3 rounded-ui border-[1.5px] border-linha px-4 font-semibold has-[:checked]:border-chapa has-[:checked]:bg-balcao';

const VAZIO: Endereco = {
    nome: '',
    telefone: '',
    cep: '',
    logradouro: '',
    numero: '',
    bairro: '',
    cidade: '',
    referencia: '',
};

const doSalvo = (salvo: EnderecoSalvo) => ({
    cep: salvo.cep ?? '',
    logradouro: salvo.logradouro,
    numero: salvo.numero,
    bairro: salvo.bairro,
    cidade: salvo.cidade,
    referencia: salvo.referencia ?? '',
});

/** Sem acento e sem caixa, para casar o bairro do mapa com a lista da loja. */
const comparavel = (texto: string) =>
    texto
        .normalize('NFD')
        .replace(/[\u0300-\u036f]/g, '')
        .toLowerCase()
        .trim();

export function EntregaDoPedido({
    regra,
    mesas,
    soRetirada = false,
    cliente = null,
    aoMudar,
}: {
    regra: RegraDeEntrega;
    /** Só pelo QR do balcão (`?no_local=1`): mesas para onde a loja leva a retirada. */
    mesas: string[];
    /** QR do balcão: quem está na loja não pede entrega. */
    soRetirada?: boolean;
    /** Cliente que entrou na conta (D-124): nome, celular e endereço já vêm preenchidos. */
    cliente?: ClienteDoCardapio | null;
    aoMudar: (escolha: EscolhaDeEntrega) => void;
}) {
    const entrega = regra.regra !== null && !soRetirada;
    const [tipo, setTipo] = useState<'entrega' | 'retirada'>(entrega ? 'entrega' : 'retirada');
    const [endereco, setEndereco] = useState<Endereco>(VAZIO);
    const [local, setLocal] = useState<Local | null>(null);
    // O pino veio do aparelho ou do toque no mapa: o endereço digitado não o move mais.
    const [pinoDoCliente, setPinoDoCliente] = useState(false);
    const [mesa, setMesa] = useState<string | null>(null);
    const nomeDaRetirada = useId();
    const levaNaMesa = mesas.length > 0;
    const [taxa, setTaxa] = useState<number | null>(null);
    const [minutos, setMinutos] = useState<[number, number] | null>(null);
    const [motivo, setMotivo] = useState<string | null>(null);
    const [buscandoLocal, setBuscandoLocal] = useState(false);
    const nomeDoGrupo = useId();

    useEffect(() => {
        if (!cliente) return;
        setPinoDoCliente(false);
        setEndereco((atual) => ({
            ...atual,
            nome: atual.nome || cliente.nome,
            telefone: atual.telefone || cliente.telefone,
            ...(cliente.enderecos[0] ? doSalvo(cliente.enderecos[0]) : {}),
        }));
    }, [cliente]);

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
            levar_na_mesa: tipo === 'retirada' ? mesa : null,
        });
    }, [tipo, endereco, local, taxa, mesa, aoMudar]);

    const preencher = (achado: Partial<EnderecoAchado>, comCep: boolean) =>
        setEndereco((atual) => {
            const bairro =
                regra.regra === 'bairro'
                    ? (regra.bairros.find((opcao) => comparavel(opcao) === comparavel(achado.bairro ?? '')) ??
                      atual.bairro)
                    : achado.bairro || atual.bairro;
            return {
                ...atual,
                cep: comCep && achado.cep ? achado.cep : atual.cep,
                logradouro: achado.logradouro || atual.logradouro,
                bairro,
                cidade: achado.cidade || atual.cidade,
            };
        });

    useCep(endereco.cep, (achado) => preencher(achado, false));

    // Endereço digitado põe o pino no mapa (e a taxa por distância sai sem o GPS).
    const { logradouro, numero, bairro, cidade } = endereco;
    useEffect(() => {
        if (tipo !== 'entrega' || pinoDoCliente || !logradouro || !numero || !cidade) return;
        const controle = new AbortController();
        const espera = setTimeout(() => {
            const consulta = new URLSearchParams({
                format: 'json',
                limit: '1',
                countrycodes: 'br',
                q: [`${logradouro}, ${numero}`, bairro, cidade].filter(Boolean).join(', '),
            });
            fetch(`https://nominatim.openstreetmap.org/search?${consulta}`, {
                signal: controle.signal,
                headers: { Accept: 'application/json' },
            })
                .then((resposta) => resposta.json())
                .then((achados: { lat: string; lon: string }[]) => {
                    if (achados.length > 0)
                        setLocal({ latitude: Number(achados[0].lat), longitude: Number(achados[0].lon) });
                })
                .catch(() => {});
        }, 800);
        return () => {
            clearTimeout(espera);
            controle.abort();
        };
    }, [tipo, pinoDoCliente, logradouro, numero, bairro, cidade]);

    // Ponto marcado pelo cliente: o endereço vem do mapa, menos o número.
    const marcar = (ponto: Local) => {
        setLocal(ponto);
        setPinoDoCliente(true);
        enderecoDoPonto(ponto)
            .then((achado) => achado && preencher(achado, true))
            .catch(() => {});
    };

    const campo = (nome: keyof Endereco) => ({
        value: endereco[nome],
        onChange: (evento: { target: { value: string } }) =>
            setEndereco((atual) => ({ ...atual, [nome]: evento.target.value })),
    });

    const usarLocalizacao = () => {
        setBuscandoLocal(true);
        navigator.geolocation.getCurrentPosition(
            (posicao) => {
                marcar({ latitude: posicao.coords.latitude, longitude: posicao.coords.longitude });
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
                    {levaNaMesa ? 'Retirar na loja' : 'Retirar no balcão'}
                </label>
            </fieldset>
            {tipo === 'retirada' && levaNaMesa && (
                <fieldset className="flex flex-col gap-2">
                    <legend className="mb-2 text-produto font-bold">Onde quer receber?</legend>
                    <label className={OPCAO}>
                        <input
                            type="radio"
                            className="size-5 accent-chapa"
                            name={nomeDaRetirada}
                            checked={mesa === null}
                            onChange={() => setMesa(null)}
                        />
                        Retiro no balcão
                    </label>
                    <label className={OPCAO}>
                        <input
                            type="radio"
                            className="size-5 accent-chapa"
                            name={nomeDaRetirada}
                            checked={mesa !== null}
                            onChange={() => setMesa('')}
                        />
                        Levem na minha mesa
                    </label>
                    {mesa !== null && (
                        <label className="flex flex-col gap-1">
                            <span className="font-semibold">Sua mesa</span>
                            <select
                                required
                                className="min-h-12 rounded-ui border-2 border-chapa-suave bg-papel px-3"
                                value={mesa}
                                onChange={(evento) => setMesa(evento.target.value)}
                            >
                                <option value="">Escolha a mesa</option>
                                {mesas.map((nome) => (
                                    <option key={nome}>{nome}</option>
                                ))}
                            </select>
                        </label>
                    )}
                    {mesa && (
                        <Aviso tom="informacao">
                            <p className="font-semibold">Vamos levar na mesa {mesa}. Você precisa estar na loja.</p>
                        </Aviso>
                    )}
                </fieldset>
            )}
            <TempoEstimado minutos={tipo === 'entrega' ? (minutos ?? regra.minutos.entrega) : regra.minutos.retirada} />
            {tipo === 'entrega' && (
                <div className="flex flex-col gap-3">
                    <Campo rotulo="Seu nome" autoComplete="name" required {...campo('nome')} />
                    <Campo
                        rotulo="Celular com DDD"
                        mascara="telefone"
                        autoComplete="tel"
                        required
                        ajuda="Se você já falou com a loja pelo WhatsApp, avisamos por lá quando sair."
                        {...campo('telefone')}
                    />
                    {cliente && cliente.enderecos.length > 1 && (
                        <label className="flex flex-col gap-1">
                            <span className="font-semibold">Endereço salvo</span>
                            <select
                                className="min-h-12 rounded-ui border-2 border-chapa-suave bg-papel px-3"
                                onChange={(evento) => {
                                    const salvo = cliente.enderecos.find(
                                        (outro) => String(outro.id) === evento.target.value,
                                    );
                                    if (!salvo) return;
                                    setPinoDoCliente(false);
                                    setEndereco((atual) => ({ ...atual, ...doSalvo(salvo) }));
                                }}
                            >
                                {cliente.enderecos.map((salvo) => (
                                    <option key={salvo.id} value={salvo.id}>
                                        {salvo.logradouro}, {salvo.numero} – {salvo.bairro}
                                    </option>
                                ))}
                            </select>
                        </label>
                    )}
                    <Botao onClick={usarLocalizacao} disabled={buscandoLocal} className="self-start">
                        {buscandoLocal
                            ? 'Lendo a localização…'
                            : pinoDoCliente
                              ? 'Ler minha localização de novo'
                              : 'Usar minha localização'}
                    </Botao>
                    <Campo
                        rotulo="CEP"
                        mascara="cep"
                        autoComplete="postal-code"
                        ajuda="Preenche rua, bairro e cidade."
                        {...campo('cep')}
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
                    <MapaComPino local={local} aoMarcar={marcar} />
                    <p className="text-apoio text-chapa-suave" aria-live="polite">
                        {local
                            ? 'Confira o pino. Se não estiver na sua porta, arraste-o ou toque no lugar certo.'
                            : 'Toque no mapa para marcar onde entregar.'}
                    </p>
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
