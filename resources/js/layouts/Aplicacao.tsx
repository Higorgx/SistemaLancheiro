import { Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';

import AvisoAtualizacao from '@/components/AvisoAtualizacao';
import Sair from '@/components/Sair';
import { PularParaConteudo } from '@/components/ui';

const MENU = [
    { href: '/', rotulo: 'Painel' },
    { href: '/pdv', rotulo: 'PDV' },
];

const PREFERENCIA = 'lancheiro.menu-lateral';
const TELA_LARGA = '(min-width: 64rem)';

function IconeMenu({ aberto }: { aberto: boolean }) {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 20 20"
            className="size-5"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
        >
            {aberto ? <path d="M4 4l12 12M16 4L4 16" /> : <path d="M3 5h14M3 10h14M3 15h14" />}
        </svg>
    );
}

/** Tela larga abre com o menu lateral como a pessoa deixou da última vez; tela estreita abre fechado. */
function useMenuLateral() {
    const [aberto, setAberto] = useState(false);
    const [larga, setLarga] = useState(false);

    useEffect(() => {
        const consulta = window.matchMedia(TELA_LARGA);
        const aplicar = () => {
            setLarga(consulta.matches);
            setAberto(consulta.matches && localStorage.getItem(PREFERENCIA) !== 'fechado');
        };
        aplicar();
        consulta.addEventListener('change', aplicar);
        return () => consulta.removeEventListener('change', aplicar);
    }, []);

    const alternar = () => {
        const novo = !aberto;
        setAberto(novo);
        if (larga) localStorage.setItem(PREFERENCIA, novo ? 'aberto' : 'fechado');
    };

    return { aberto, larga, alternar, fechar: () => setAberto(false) };
}

/**
 * Estrutura comum a todas as telas logadas (D-18): barra superior com o botão do menu lateral,
 * a marca, a loja, a pessoa e o Sair; menu lateral à esquerda. `faixa` entra fixa logo abaixo
 * da barra (o trilho da operação).
 */
export default function Aplicacao({ faixa, children }: { faixa?: ReactNode; children: ReactNode }) {
    const { url, props } = usePage();
    const { loja, lojas, usuario } = props.auth;
    const atual = url.split('?')[0];
    const menu = useMenuLateral();
    const { larga, fechar } = menu;

    // Na tela estreita o menu cobre o conteúdo: fecha quando o endereço muda.
    const [ultimo, setUltimo] = useState(atual);
    if (ultimo !== atual) {
        setUltimo(atual);
        if (!larga) fechar();
    }

    // No celular o menu cobre a tela: o foco entra nele ao abrir e volta ao botão ao fechar.
    const botaoMenu = useRef<HTMLButtonElement>(null);
    const botaoFechar = useRef<HTMLButtonElement>(null);
    const [abriuCobrindo, setAbriuCobrindo] = useState(false);
    useEffect(() => {
        if (menu.aberto && !larga) {
            botaoFechar.current?.focus();
            setAbriuCobrindo(true);
        } else if (abriuCobrindo) {
            botaoMenu.current?.focus();
            setAbriuCobrindo(false);
        }
    }, [menu.aberto, larga, abriuCobrindo]);

    useEffect(() => {
        if (larga || !menu.aberto) return;
        const aoTeclar = (evento: KeyboardEvent) => evento.key === 'Escape' && fechar();
        window.addEventListener('keydown', aoTeclar);
        return () => window.removeEventListener('keydown', aoTeclar);
    }, [larga, menu.aberto, fechar]);

    const lojaEPessoa = (
        <>
            {loja && (
                <div className="flex min-w-0 flex-wrap items-baseline gap-x-3">
                    <p className="max-w-64 truncate font-bold text-chapa">{loja.nome}</p>
                    {lojas.length > 1 && (
                        <Link
                            href="/lojas"
                            className="inline-flex min-h-11 items-center text-apoio text-chapa-suave underline underline-offset-4 hover:text-chapa"
                        >
                            Trocar loja
                        </Link>
                    )}
                </div>
            )}
            {usuario && <p className="max-w-56 truncate text-apoio text-chapa-suave">{usuario.nome}</p>}
        </>
    );

    return (
        <div className="flex min-h-dvh flex-col">
            <PularParaConteudo />
            <div className="sticky top-0 z-20">
                <header className="flex min-h-14 items-stretch gap-4 border-b border-linha bg-papel pr-4 lg:pr-6">
                    <button
                        ref={botaoMenu}
                        type="button"
                        aria-expanded={menu.aberto}
                        aria-controls="menu-lateral"
                        onClick={menu.alternar}
                        className="inline-flex min-h-11 items-center gap-2 border-r border-linha px-4 font-bold text-chapa hover:bg-balcao"
                    >
                        <IconeMenu aberto={menu.aberto} />
                        Menu
                    </button>
                    <Link href="/" translate="no" className="placa flex items-center text-secao text-chapa">
                        Lancheiro
                    </Link>
                    <div className="ml-auto flex min-w-0 items-center gap-6">
                        <div className="hidden min-w-0 items-center gap-6 md:flex">{lojaEPessoa}</div>
                        <Sair className="inline-flex min-h-11 items-center self-center rounded-ui border-[1.5px] border-chapa px-4 font-bold text-chapa hover:bg-balcao" />
                    </div>
                </header>
                {faixa}
            </div>
            <AvisoAtualizacao />
            <div className="relative flex flex-1">
                {menu.aberto && !larga && (
                    <button
                        type="button"
                        aria-label="Fechar menu"
                        tabIndex={-1}
                        onClick={fechar}
                        className="fixed inset-0 z-20 bg-chapa/40"
                    />
                )}
                <aside
                    id="menu-lateral"
                    hidden={!menu.aberto}
                    className="fixed inset-y-0 left-0 z-30 w-64 overflow-y-auto overscroll-contain border-r border-linha bg-papel pt-4 lg:static lg:z-0 lg:w-56 lg:shrink-0 lg:pt-6"
                >
                    {!larga && (
                        <button
                            ref={botaoFechar}
                            type="button"
                            onClick={fechar}
                            className="mx-4 mb-4 inline-flex min-h-11 items-center gap-2 rounded-ui border-[1.5px] border-chapa px-3 font-bold text-chapa"
                        >
                            <IconeMenu aberto />
                            Fechar
                        </button>
                    )}
                    <div className="flex flex-col gap-1 border-b border-linha px-4 pb-4 md:hidden">{lojaEPessoa}</div>
                    <nav aria-label="Menu principal">
                        <ul className="flex flex-col py-2">
                            {MENU.map((item) => (
                                <li key={item.href}>
                                    <Link
                                        href={item.href}
                                        aria-current={atual === item.href ? 'page' : undefined}
                                        className="flex min-h-14 items-center border-l-4 border-transparent px-5 text-produto font-semibold text-chapa-suave hover:bg-balcao hover:text-chapa aria-[current=page]:border-chapa aria-[current=page]:bg-balcao aria-[current=page]:font-bold aria-[current=page]:text-chapa"
                                    >
                                        {item.rotulo}
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    </nav>
                </aside>
                <div className="flex min-w-0 flex-1 flex-col">{children}</div>
            </div>
        </div>
    );
}
