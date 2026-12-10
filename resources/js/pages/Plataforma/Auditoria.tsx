import { Head } from '@inertiajs/react';

import { CabecalhoPagina, Vazio } from '@/components/ui';
import { naPlataforma } from '@/layouts/Plataforma';

interface Registro {
    id: number;
    quando: string;
    pessoa: string;
    acao: string;
    loja: string | null;
    motivo: string;
    detalhes: Record<string, unknown>;
}

const ACOES: Record<string, string> = {
    equipe_incluir: 'Incluiu na equipe',
    equipe_alterar: 'Alterou acesso na equipe',
};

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
                <div className="overflow-x-auto">
                    <table className="w-full min-w-[44rem] text-left">
                        <caption className="sr-only">Ações da equipe, da mais nova para a mais antiga</caption>
                        <thead>
                            <tr className="border-b border-linha text-apoio text-chapa-suave">
                                <th scope="col" className="px-2 py-3 font-semibold">
                                    Quando
                                </th>
                                <th scope="col" className="px-2 py-3 font-semibold">
                                    Quem
                                </th>
                                <th scope="col" className="px-2 py-3 font-semibold">
                                    Ação
                                </th>
                                <th scope="col" className="px-2 py-3 font-semibold">
                                    Loja
                                </th>
                                <th scope="col" className="px-2 py-3 font-semibold">
                                    Motivo
                                </th>
                            </tr>
                        </thead>
                        <tbody>
                            {registros.map((registro) => (
                                <tr key={registro.id} className="border-b border-linha align-top">
                                    <td className="numeros px-2 py-3 whitespace-nowrap">{registro.quando}</td>
                                    <td className="px-2 py-3">{registro.pessoa}</td>
                                    <td className="px-2 py-3 font-semibold">{ACOES[registro.acao] ?? registro.acao}</td>
                                    <td className="px-2 py-3">{registro.loja ?? '—'}</td>
                                    <td className="max-w-prose px-2 py-3">{registro.motivo}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </>
    );
}

Auditoria.layout = naPlataforma;
