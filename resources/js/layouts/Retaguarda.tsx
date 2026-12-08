import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { PularParaConteudo } from '@/components/ui';

const MENU = [
    { href: '/', rotulo: 'Painel' },
    { href: '/pdv', rotulo: 'PDV' },
];

export default function Retaguarda({ titulo, children }: { titulo: string; children: ReactNode }) {
    const { url, props } = usePage();
    const atual = url.split('?')[0];

    return (
        <div className="flex min-h-dvh flex-col">
            <PularParaConteudo />
            <header className="flex flex-wrap items-center gap-x-8 gap-y-2 border-b border-linha bg-papel px-6 py-3">
                <p className="placa text-secao">Lancheiro</p>
                <nav aria-label="Menu principal">
                    <ul className="flex flex-wrap gap-1">
                        {MENU.map((item) => (
                            <li key={item.href}>
                                <Link
                                    href={item.href}
                                    aria-current={atual === item.href ? 'page' : undefined}
                                    className="inline-flex min-h-11 items-center rounded-ui px-3 font-semibold text-chapa-suave hover:text-chapa aria-[current=page]:text-chapa aria-[current=page]:underline aria-[current=page]:decoration-2 aria-[current=page]:underline-offset-8"
                                >
                                    {item.rotulo}
                                </Link>
                            </li>
                        ))}
                    </ul>
                </nav>
                {props.auth.loja && <p className="ml-auto text-chapa-suave">{props.auth.loja.nome}</p>}
            </header>
            <main id="conteudo" className="mx-auto flex w-full max-w-6xl flex-1 flex-col gap-6 px-6 py-8">
                <h1 className="placa text-placa">{titulo}</h1>
                {children}
            </main>
        </div>
    );
}
