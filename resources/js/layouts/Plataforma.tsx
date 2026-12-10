import { Link, usePage } from '@inertiajs/react';
import { ChartColumn, ClipboardList, Layers, Megaphone, Store, Users, type LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { EscolhaDeTema, MenuDaPessoa } from '@/components/navegacao';
import { Moldura } from '@/layouts/moldura';

type Papel = 'dono' | 'financeiro' | 'suporte';

interface Area {
    href: string;
    rotulo: string;
    icone: LucideIcon;
    papeis: Papel[];
}

const AREAS: Area[] = [
    {
        href: '/plataforma/visao-geral',
        rotulo: 'Visão geral',
        icone: ChartColumn,
        papeis: ['dono', 'financeiro', 'suporte'],
    },
    { href: '/plataforma', rotulo: 'Lojas', icone: Store, papeis: ['dono', 'financeiro', 'suporte'] },
    { href: '/plataforma/planos', rotulo: 'Planos', icone: Layers, papeis: ['dono'] },
    { href: '/plataforma/comunicados', rotulo: 'Comunicados', icone: Megaphone, papeis: ['dono'] },
    { href: '/plataforma/equipe', rotulo: 'Equipe', icone: Users, papeis: ['dono'] },
    { href: '/plataforma/auditoria', rotulo: 'Auditoria', icone: ClipboardList, papeis: ['dono'] },
];

const NOME_DO_PAPEL: Record<Papel, string> = {
    dono: 'Dono da plataforma',
    financeiro: 'Financeiro',
    suporte: 'Suporte',
};

/**
 * Moldura do painel da plataforma (H150). A barra escura do trilho deixa claro que aqui se age
 * sobre todas as lojas, e não dentro de uma.
 */
export default function Plataforma({ children }: { children: ReactNode }) {
    const { url, props } = usePage();
    const papel = props.auth.plataforma;
    const atual = url.split('?')[0];
    const areas = AREAS.filter((area) => papel && area.papeis.includes(papel));

    return (
        <Moldura>
            <div className="flex min-h-dvh flex-col">
                <header className="sticky top-0 z-30 flex min-h-14 flex-wrap items-center gap-3 bg-trilho px-4 text-trilho-texto">
                    <Link href="/plataforma" translate="no" className="placa text-secao">
                        Lancheiro · Plataforma
                    </Link>
                    {papel && <span className="text-apoio opacity-80">{NOME_DO_PAPEL[papel]}</span>}
                    <div className="ml-auto flex items-center gap-2 rounded-ui bg-papel text-chapa">
                        <Link href="/lojas" className="min-h-11 content-center px-3 font-semibold underline">
                            Minhas lojas
                        </Link>
                        <EscolhaDeTema local="barra" />
                        <MenuDaPessoa />
                    </div>
                </header>
                <div className="flex flex-1 flex-col md:flex-row">
                    <nav
                        aria-label="Áreas da plataforma"
                        className="border-b border-linha bg-papel md:w-56 md:shrink-0 md:border-r md:border-b-0"
                    >
                        <ul className="flex gap-1 overflow-x-auto p-2 md:flex-col">
                            {areas.map((area) => {
                                const ativa =
                                    area.href === '/plataforma'
                                        ? atual === '/plataforma' || atual.startsWith('/plataforma/lojas')
                                        : atual.startsWith(area.href);
                                return (
                                    <li key={area.href}>
                                        <Link
                                            href={area.href}
                                            aria-current={ativa ? 'page' : undefined}
                                            className="flex min-h-11 items-center gap-3 rounded-ui px-3 font-semibold whitespace-nowrap text-chapa hover:bg-balcao aria-[current=page]:bg-balcao aria-[current=page]:text-chapa"
                                        >
                                            <area.icone aria-hidden className="size-5" />
                                            {area.rotulo}
                                        </Link>
                                    </li>
                                );
                            })}
                        </ul>
                    </nav>
                    <main
                        id="conteudo"
                        key={atual}
                        className="flex min-w-0 flex-1 animate-tela flex-col gap-6 px-4 py-6 md:px-6 lg:px-8 lg:py-8"
                    >
                        {children}
                    </main>
                </div>
            </div>
        </Moldura>
    );
}

export const naPlataforma = (pagina: ReactNode) => <Plataforma>{pagina}</Plataforma>;
