import { BarraSemInternet } from '@/components/barra-sem-internet';
import { usePage } from '@inertiajs/react';
import { MotionConfig } from 'motion/react';
import type { ReactNode } from 'react';

import { AvisosRapidos } from '@/components/retorno';
import { PularParaConteudo } from '@/components/ui';
import { useEnvioDaFila } from '@/fila';
import { useTema } from '@/tema';

/** O que as duas molduras têm em comum: tema, fila, avisos e o respeito a menos movimento. */
export function Moldura({ children }: { children: ReactNode }) {
    const { props } = usePage();
    useTema(props.auth.usuario?.id);
    useEnvioDaFila(props.auth.loja?.id, props.auth.usuario?.id);

    return (
        <MotionConfig reducedMotion="user">
            <PularParaConteudo />
            {children}
            <AvisosRapidos />
            <BarraSemInternet />
        </MotionConfig>
    );
}
