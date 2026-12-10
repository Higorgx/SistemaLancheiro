import { Head } from '@inertiajs/react';

import { type Registro, TabelaDeAuditoria } from '@/components/plataforma';
import { CabecalhoPagina, Vazio } from '@/components/ui';
import { naPlataforma } from '@/layouts/Plataforma';

export default function Auditoria({ registros }: { registros: Registro[] }) {
    return (
        <>
            <Head title="Auditoria da plataforma" />
            <CabecalhoPagina
                titulo="Auditoria"
                apoio="Toda ação da equipe da plataforma, com o motivo. Nada aqui pode ser alterado ou apagado."
            />
            {registros.length === 0 ? (
                <Vazio titulo="Nenhuma ação registrada ainda." />
            ) : (
                <TabelaDeAuditoria registros={registros} />
            )}
        </>
    );
}

Auditoria.layout = naPlataforma;
