// Pedido novo na fila (H109 CA1): destaque por alguns segundos e um bipe curto, na cozinha e nas
// entregas. O navegador só toca som depois de um toque na página, então o som é ligado por botão e
// a escolha fica no aparelho.

import { Volume2, VolumeX } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import { Botao } from '@/components/ui';

const CHAVE = 'lancheiro:som-de-pedido';
const DESTAQUE_MS = 8_000;

let audio: AudioContext | null = null;

/** Dois tons curtos, gerados na hora: sem arquivo de som para baixar nem guardar. */
function bipar() {
    audio ??= new AudioContext();
    const inicio = audio.currentTime;
    [0, 0.18].forEach((atraso, vez) => {
        const tom = audio!.createOscillator();
        const volume = audio!.createGain();
        tom.frequency.value = vez === 0 ? 880 : 1320;
        volume.gain.setValueAtTime(0.25, inicio + atraso);
        volume.gain.exponentialRampToValueAtTime(0.001, inicio + atraso + 0.15);
        tom.connect(volume).connect(audio!.destination);
        tom.start(inicio + atraso);
        tom.stop(inicio + atraso + 0.16);
    });
}

/** Ids que chegaram depois da primeira leitura da fila, enquanto estão em destaque. */
export function usePedidoNovo(ids: number[]) {
    const [som, setSom] = useState(() => localStorage.getItem(CHAVE) === 'ligado');
    const [novos, setNovos] = useState<Set<number>>(new Set());
    const conhecidos = useRef<Set<number> | null>(null);
    const chave = ids.join(',');

    useEffect(() => {
        const atuais = new Set(ids);
        if (conhecidos.current === null) {
            conhecidos.current = atuais;
            return;
        }
        const chegaram = ids.filter((id) => !conhecidos.current!.has(id));
        conhecidos.current = atuais;
        if (chegaram.length === 0) return;
        if (som) bipar();
        setNovos((antes) => new Set([...antes, ...chegaram]));
        // Sem limpar na próxima leitura: o destaque de cada leva dura o tempo todo.
        window.setTimeout(
            () => setNovos((antes) => new Set([...antes].filter((id) => !chegaram.includes(id)))),
            DESTAQUE_MS,
        );
        // A lista muda de identidade a cada leitura; a chave só muda quando os ids mudam.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [chave]);

    const alternarSom = () => {
        const ligado = !som;
        localStorage.setItem(CHAVE, ligado ? 'ligado' : 'desligado');
        setSom(ligado);
        if (ligado) bipar();
    };

    return { novos, som, alternarSom };
}

export function BotaoDoSom({ som, aoAlternar }: { som: boolean; aoAlternar: () => void }) {
    return (
        <Botao aria-pressed={som} onClick={aoAlternar}>
            {som ? <Volume2 aria-hidden className="size-5" /> : <VolumeX aria-hidden className="size-5" />}
            {som ? 'Som de pedido novo ligado' : 'Ligar o som de pedido novo'}
        </Botao>
    );
}
