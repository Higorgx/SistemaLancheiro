import { Head } from '@inertiajs/react';

import { CabecalhoPagina, Vazio } from '@/components/ui';
import { naPlataforma } from '@/layouts/Plataforma';

interface LojaDaPlataforma {
    id: number;
    nome: string;
    criada_em: string;
    pessoas: number;
}

export default function Lojas({ lojas }: { lojas: LojaDaPlataforma[] }) {
    return (
        <>
            <Head title="Lojas da plataforma" />
            <CabecalhoPagina titulo="Lojas" apoio="Todas as lojas da plataforma, da mais nova para a mais antiga." />
            {lojas.length === 0 ? (
                <Vazio titulo="Nenhuma loja cadastrada ainda.">As lojas aparecem aqui quando alguém se cadastra.</Vazio>
            ) : (
                <table className="w-full max-w-4xl text-left">
                    <caption className="sr-only">Lojas cadastradas, da mais nova para a mais antiga</caption>
                    <thead>
                        <tr className="border-b border-linha text-apoio text-chapa-suave">
                            <th scope="col" className="px-2 py-3 font-semibold">
                                Loja
                            </th>
                            <th scope="col" className="px-2 py-3 font-semibold">
                                Criada em
                            </th>
                            <th scope="col" className="px-2 py-3 text-right font-semibold">
                                Pessoas
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {lojas.map((loja) => (
                            <tr key={loja.id} className="border-b border-linha">
                                <td className="px-2 py-3 font-bold">{loja.nome}</td>
                                <td className="numeros px-2 py-3">{loja.criada_em}</td>
                                <td className="numeros px-2 py-3 text-right">{loja.pessoas}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            )}
        </>
    );
}

Lojas.layout = naPlataforma;
