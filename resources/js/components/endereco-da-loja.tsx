import { useEffect, useState } from 'react';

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

type Mapa = 'procurando' | 'achou' | 'nao_achou' | null;

/** Endereço com o CEP preenchendo o resto (ViaCEP) e a localização pelo mapa (OpenStreetMap). */
export function EnderecoDaLoja({
    inicial,
    erros,
    localizada = false,
}: {
    inicial?: Partial<EnderecoDaLoja> | null;
    erros: Record<string, string | undefined>;
    localizada?: boolean;
}) {
    const [endereco, setEndereco] = useState<EnderecoDaLoja>({ ...VAZIO, ...inicial });
    const [local, setLocal] = useState<{ latitude: number; longitude: number } | null>(null);
    const [mapa, setMapa] = useState<Mapa>(null);
    const cep = endereco.cep.replace(/\D/g, '');

    useEffect(() => {
        if (cep.length !== 8) return;
        const controle = new AbortController();
        fetch(`https://viacep.com.br/ws/${cep}/json/`, { signal: controle.signal })
            .then((resposta) => resposta.json())
            .then((achado) => {
                if (achado.erro) return;
                setEndereco((atual) => ({
                    ...atual,
                    logradouro: achado.logradouro || atual.logradouro,
                    bairro: achado.bairro || atual.bairro,
                    cidade: achado.localidade || atual.cidade,
                    uf: achado.uf || atual.uf,
                }));
            })
            .catch(() => {});
        return () => controle.abort();
    }, [cep]);

    const { logradouro, numero, cidade, uf } = endereco;
    useEffect(() => {
        if (!logradouro || !numero || !cidade || uf.length !== 2) return;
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
                <Campo rotulo="CEP" inputMode="numeric" autoComplete="postal-code" required {...campo('cep')} />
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
            {local && (
                <>
                    <input type="hidden" name="endereco[latitude]" value={local.latitude} />
                    <input type="hidden" name="endereco[longitude]" value={local.longitude} />
                </>
            )}
            <p aria-live="polite" className="text-apoio text-chapa-suave">
                {mapa === 'procurando' && 'Procurando a loja no mapa…'}
                {mapa === 'achou' && 'Loja encontrada no mapa: a entrega calcula a distância a partir daqui.'}
                {mapa === 'nao_achou' &&
                    'Não achamos este endereço no mapa. Sem a localização, o tempo de entrega usa a faixa do meio.'}
                {mapa === null &&
                    (localizada
                        ? 'A loja já tem localização no mapa.'
                        : 'Com o endereço completo, a loja é localizada no mapa para calcular a entrega.')}
            </p>
        </fieldset>
    );
}
