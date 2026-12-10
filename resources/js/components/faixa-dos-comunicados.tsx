import { usePage } from '@inertiajs/react';
import { X } from 'lucide-react';
import { useState } from 'react';

import { Aviso } from '@/components/ui';

const FECHADOS = 'comunicados-fechados';

function fechadosNestaSessao(): number[] {
    try {
        return JSON.parse(sessionStorage.getItem(FECHADOS) ?? '[]');
    } catch {
        return [];
    }
}

/**
 * Comunicados da plataforma no ar para a loja (H158), no topo da retaguarda. O X esconde até a
 * pessoa abrir o sistema de novo: a lista de fechados vive só nesta aba.
 */
export default function FaixaDosComunicados() {
    const { comunicados } = usePage().props.auth;
    const [fechados, setFechados] = useState(fechadosNestaSessao);

    function fechar(id: number) {
        const agora = [...fechados, id];
        sessionStorage.setItem(FECHADOS, JSON.stringify(agora));
        setFechados(agora);
    }

    return comunicados
        .filter((comunicado) => !fechados.includes(comunicado.id))
        .map((comunicado) => (
            <Aviso
                key={comunicado.id}
                tom="informacao"
                acao={
                    <button
                        type="button"
                        aria-label="Fechar aviso"
                        onClick={() => fechar(comunicado.id)}
                        className="pressiona ml-auto inline-flex size-11 items-center justify-center rounded-ui text-chapa-suave hover:bg-balcao hover:text-chapa"
                    >
                        <X aria-hidden className="size-4" />
                    </button>
                }
            >
                <p>
                    <span className="font-semibold">Aviso do Lancheiro: </span>
                    {comunicado.texto}
                </p>
            </Aviso>
        ));
}
