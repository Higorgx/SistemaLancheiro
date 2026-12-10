import { usePage } from '@inertiajs/react';

import { Aviso } from '@/components/ui';

/** Comunicados da plataforma no ar para a loja (H158), no topo da retaguarda. */
export default function FaixaDosComunicados() {
    const { comunicados } = usePage().props.auth;
    return comunicados.map((comunicado) => (
        <Aviso key={comunicado.id} tom="informacao">
            <p>
                <span className="font-semibold">Aviso do Lancheiro: </span>
                {comunicado.texto}
            </p>
        </Aviso>
    ));
}
