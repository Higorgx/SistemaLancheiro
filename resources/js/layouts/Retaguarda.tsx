import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AvisoAtualizacao from '@/components/AvisoAtualizacao';
import { PularParaConteudo } from '@/components/ui';
import { esquecerPaginasGuardadas } from '@/pwa';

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
                <div className="ml-auto flex flex-wrap items-center gap-x-4 gap-y-1">
                    {props.auth.loja && <p className="font-semibold">{props.auth.loja.nome}</p>}
                    {props.auth.lojas.length > 1 && (
                        <Link
                            href="/lojas"
                            className="inline-flex min-h-11 items-center text-chapa-suave underline hover:text-chapa"
                        >
                            Trocar loja
                        </Link>
                    )}
                    {props.auth.usuario && <p className="text-chapa-suave">{props.auth.usuario.nome}</p>}
                    <Form action="/logout" method="post" onBefore={() => void esquecerPaginasGuardadas()}>
                        <button
                            type="submit"
                            className="min-h-11 font-semibold text-chapa-suave underline hover:text-chapa"
                        >
                            Sair
                        </button>
                    </Form>
                </div>
            </header>
            <AvisoAtualizacao />
            <main id="conteudo" className="mx-auto flex w-full max-w-6xl flex-1 flex-col gap-6 px-6 py-8">
                <h1 className="placa text-placa">{titulo}</h1>
                {children}
            </main>
        </div>
    );
}
