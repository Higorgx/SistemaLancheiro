import { Head, Link } from '@inertiajs/react';

import { Vazio } from '@/components/ui';

interface LojaDaPlataforma {
    id: number;
    nome: string;
    criada_em: string;
    pessoas: number;
}

export default function Lojas({ lojas }: { lojas: LojaDaPlataforma[] }) {
    return (
        <main id="conteudo" className="flex min-h-dvh animate-tela flex-col gap-6 px-6 py-12 md:px-16">
            <Head title="Lojas da plataforma" />
            <p translate="no" className="placa text-secao">
                Lancheiro · Administração
            </p>
            <h1 className="placa text-placa">Lojas da plataforma</h1>
            {lojas.length === 0 ? (
                <Vazio titulo="Nenhuma loja cadastrada ainda.">As lojas aparecem aqui quando alguém se cadastra.</Vazio>
            ) : (
                <table className="w-full max-w-3xl border-t border-linha text-left">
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
                                <td className="px-2 py-3 tabular-nums">{loja.criada_em}</td>
                                <td className="px-2 py-3 text-right tabular-nums">{loja.pessoas}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            )}
            <Link
                href="/lojas"
                className="min-h-11 self-start font-semibold underline underline-offset-4 hover:text-chapa"
            >
                Voltar às lojas
            </Link>
        </main>
    );
}
