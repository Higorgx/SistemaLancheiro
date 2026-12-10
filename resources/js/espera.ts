import { useEffect, useState } from 'react';

/** Segundos até o botão poder ser usado de novo (zero quando liberado) e a função que começa a espera. */
export function useEspera(segundos: number) {
    const [ate, setAte] = useState(0);
    const [agora, setAgora] = useState(() => Date.now());
    useEffect(() => {
        if (ate <= agora) return;
        const relogio = setInterval(() => setAgora(Date.now()), 1000);
        return () => clearInterval(relogio);
    }, [ate, agora]);
    const comecar = () => {
        setAgora(Date.now());
        setAte(Date.now() + segundos * 1000);
    };
    return [Math.max(0, Math.ceil((ate - agora) / 1000)), comecar] as const;
}
