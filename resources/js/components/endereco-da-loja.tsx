import type { Map as MapaLeaflet, Marker } from 'leaflet';
import { useEffect, useRef, useState } from 'react';

import { Campo } from '@/components/ui';

export interface EnderecoDaLoja {
    cep: string;
    logradouro: string;
    numero: string;
    bairro: string;
    cidade: string;
    uf: string;
}

const VAZIO: EnderecoDaLoja = { cep: '', logradouro: '', numero: '', bairro: '', cidade: '', uf: '' };

type Mapa = 'procurando' | 'achou' | 'nao_achou' | 'marcada' | null;

export interface Local {
    latitude: number;
    longitude: number;
}

// Centro do Brasil, para quando a loja ainda não tem ponto no mapa.
const BRASIL: [number, number] = [-14.235, -51.925];

/** Mapa do OpenStreetMap com um pino; tocar no mapa ou arrastar o pino muda o ponto. */
export function MapaComPino({ local, aoMarcar }: { local: Local | null; aoMarcar: (local: Local) => void }) {
    const caixa = useRef<HTMLDivElement>(null);
    const mapa = useRef<MapaLeaflet | null>(null);
    const pino = useRef<Marker | null>(null);
    const marcar = useRef(aoMarcar);
    marcar.current = aoMarcar;
    const [pronto, setPronto] = useState(false);

    useEffect(() => {
        let vivo = true;
        void Promise.all([import('leaflet'), import('leaflet/dist/leaflet.css')]).then(([{ default: L }]) => {
            if (!vivo || !caixa.current) return;
            // Com menos movimento, o CSS corta a transição de transform e o zoom animado do Leaflet trava.
            const animar = !window.matchMedia('(prefers-reduced-motion: reduce)').matches;
            const novo = L.map(caixa.current, {
                zoomAnimation: animar,
                fadeAnimation: animar,
                markerZoomAnimation: animar,
            }).setView(BRASIL, 4);
            L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', {
                maxZoom: 19,
                attribution: '&copy; OpenStreetMap',
            }).addTo(novo);
            const icone = L.divIcon({ className: 'pino-da-loja', iconSize: [28, 28], iconAnchor: [14, 34] });
            pino.current = L.marker(BRASIL, { draggable: true, icon: icone, keyboard: false });
            pino.current.on('dragend', () => {
                const { lat, lng } = pino.current!.getLatLng();
                marcar.current({ latitude: lat, longitude: lng });
            });
            novo.on('click', (evento) => marcar.current({ latitude: evento.latlng.lat, longitude: evento.latlng.lng }));
            mapa.current = novo;
            setPronto(true);
        });
        return () => {
            vivo = false;
            mapa.current?.remove();
            mapa.current = null;
        };
    }, []);

    useEffect(() => {
        if (!pronto || !mapa.current || !pino.current) return;
        if (!local) {
            pino.current.remove();
            return;
        }
        const ponto: [number, number] = [local.latitude, local.longitude];
        pino.current.setLatLng(ponto).addTo(mapa.current);
        mapa.current.setView(ponto, Math.max(mapa.current.getZoom(), 16), { animate: false });
    }, [pronto, local]);

    return <div ref={caixa} className="isolate h-72 rounded-ui border border-chapa-suave/30" />;
}

export interface EnderecoAchado {
    cep: string;
    logradouro: string;
    bairro: string;
    cidade: string;
    uf: string;
}

/** Com o CEP completo, busca rua, bairro e cidade no ViaCEP. */
export function useCep(cep: string, aoAchar: (achado: EnderecoAchado) => void) {
    const digitos = cep.replace(/\D/g, '');
    const achar = useRef(aoAchar);
    achar.current = aoAchar;
    useEffect(() => {
        if (digitos.length !== 8) return;
        const controle = new AbortController();
        fetch(`https://viacep.com.br/ws/${digitos}/json/`, { signal: controle.signal })
            .then((resposta) => resposta.json())
            .then((achado) => {
                if (achado.erro) return;
                achar.current({
                    cep: achado.cep ?? '',
                    logradouro: achado.logradouro ?? '',
                    bairro: achado.bairro ?? '',
                    cidade: achado.localidade ?? '',
                    uf: achado.uf ?? '',
                });
            })
            .catch(() => {});
        return () => controle.abort();
    }, [digitos]);
}

/** Endereço do ponto no mapa (Nominatim), sem o número: a numeração do mapa costuma errar. */
export async function enderecoDoPonto(local: Local, signal?: AbortSignal): Promise<EnderecoAchado | null> {
    const consulta = new URLSearchParams({
        format: 'json',
        addressdetails: '1',
        lat: String(local.latitude),
        lon: String(local.longitude),
    });
    const resposta = await fetch(`https://nominatim.openstreetmap.org/reverse?${consulta}`, {
        signal,
        headers: { Accept: 'application/json' },
    });
    const { address: achado } = await resposta.json();
    if (!achado) return null;
    return {
        cep: achado.postcode ?? '',
        logradouro: achado.road ?? achado.pedestrian ?? '',
        bairro: achado.suburb ?? achado.neighbourhood ?? achado.quarter ?? '',
        cidade: achado.city ?? achado.town ?? achado.village ?? achado.municipality ?? '',
        uf: (achado['ISO3166-2-lvl4'] ?? '').replace('BR-', ''),
    };
}

/** Endereço com o CEP preenchendo o resto (ViaCEP) e a localização pelo mapa (OpenStreetMap). */
export function EnderecoDaLoja({
    inicial,
    erros,
    localInicial = null,
}: {
    inicial?: Partial<EnderecoDaLoja> | null;
    erros: Record<string, string | undefined>;
    localInicial?: Local | null;
}) {
    const [endereco, setEndereco] = useState<EnderecoDaLoja>({ ...VAZIO, ...inicial });
    const [local, setLocal] = useState<Local | null>(localInicial);
    const [mapa, setMapa] = useState<Mapa>(null);

    useCep(endereco.cep, (achado) =>
        setEndereco((atual) => ({
            ...atual,
            logradouro: achado.logradouro || atual.logradouro,
            bairro: achado.bairro || atual.bairro,
            cidade: achado.cidade || atual.cidade,
            uf: achado.uf || atual.uf,
        })),
    );

    const { logradouro, numero, cidade, uf } = endereco;
    // Ao abrir com o ponto já guardado, não procura de novo: o pino pode ter sido acertado à mão.
    const enderecoGuardado = useRef(localInicial ? `${logradouro}|${numero}|${cidade}|${uf}` : null);
    useEffect(() => {
        if (!logradouro || !numero || !cidade || uf.length !== 2) return;
        if (enderecoGuardado.current === `${logradouro}|${numero}|${cidade}|${uf}`) return;
        enderecoGuardado.current = null;
        const controle = new AbortController();
        const espera = setTimeout(() => {
            setMapa('procurando');
            const consulta = new URLSearchParams({
                format: 'json',
                limit: '1',
                countrycodes: 'br',
                street: `${numero} ${logradouro}`,
                city: cidade,
                state: uf,
            });
            fetch(`https://nominatim.openstreetmap.org/search?${consulta}`, {
                signal: controle.signal,
                headers: { Accept: 'application/json' },
            })
                .then((resposta) => resposta.json())
                .then((achados: { lat: string; lon: string }[]) => {
                    if (achados.length === 0) {
                        setLocal(null);
                        setMapa('nao_achou');
                        return;
                    }
                    setLocal({ latitude: Number(achados[0].lat), longitude: Number(achados[0].lon) });
                    setMapa('achou');
                })
                .catch(() => {
                    if (!controle.signal.aborted) setMapa('nao_achou');
                });
        }, 800);
        return () => {
            clearTimeout(espera);
            controle.abort();
        };
    }, [logradouro, numero, cidade, uf]);

    const campo = (nome: keyof EnderecoDaLoja) => ({
        name: `endereco[${nome}]`,
        value: endereco[nome],
        erro: erros[`endereco.${nome}`],
        onChange: (evento: { target: { value: string } }) =>
            setEndereco((atual) => ({ ...atual, [nome]: evento.target.value })),
    });

    return (
        <fieldset className="flex flex-col gap-4">
            <legend className="mb-2 font-semibold">Endereço da loja</legend>
            <div className="grid gap-4 sm:grid-cols-[10rem_1fr]">
                <Campo rotulo="CEP" mascara="cep" autoComplete="postal-code" required {...campo('cep')} />
                <Campo rotulo="Rua" autoComplete="address-line1" required {...campo('logradouro')} />
            </div>
            <div className="grid gap-4 sm:grid-cols-[8rem_1fr]">
                <Campo rotulo="Número" required {...campo('numero')} />
                <Campo rotulo="Bairro" required {...campo('bairro')} />
            </div>
            <div className="grid gap-4 sm:grid-cols-[1fr_5rem]">
                <Campo rotulo="Cidade" autoComplete="address-level2" required {...campo('cidade')} />
                <Campo rotulo="UF" maxLength={2} autoComplete="address-level1" required {...campo('uf')} />
            </div>
            <MapaComPino
                local={local}
                aoMarcar={(marcado) => {
                    setLocal(marcado);
                    setMapa('marcada');
                }}
            />
            {local && (
                <>
                    <input type="hidden" name="endereco[latitude]" value={local.latitude} />
                    <input type="hidden" name="endereco[longitude]" value={local.longitude} />
                </>
            )}
            <p aria-live="polite" className="text-apoio text-chapa-suave">
                {mapa === 'procurando' && 'Procurando a loja no mapa…'}
                {mapa === 'achou' &&
                    'Loja encontrada no mapa. Se o pino não estiver na porta da loja, arraste-o ou toque no lugar certo.'}
                {mapa === 'marcada' && 'Ponto marcado. Salve o endereço para a entrega calcular a partir daqui.'}
                {mapa === 'nao_achou' && 'Não achamos este endereço no mapa. Toque no mapa para marcar a loja.'}
                {mapa === null &&
                    (local
                        ? 'A entrega calcula a distância a partir do pino. Arraste-o para acertar.'
                        : 'Preencha o CEP e o número: a loja aparece no mapa. Ou toque no mapa para marcar.')}
            </p>
        </fieldset>
    );
}
