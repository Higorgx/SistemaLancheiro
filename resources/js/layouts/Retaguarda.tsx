import type { ReactNode } from 'react';

import Aplicacao from '@/layouts/Aplicacao';

export default function Retaguarda({ titulo, children }: { titulo: string; children: ReactNode }) {
    return (
        <Aplicacao>
            <main id="conteudo" className="mx-auto flex w-full max-w-6xl flex-1 flex-col gap-6 px-6 py-8">
                <h1 className="placa text-placa">{titulo}</h1>
                {children}
            </main>
        </Aplicacao>
    );
}
