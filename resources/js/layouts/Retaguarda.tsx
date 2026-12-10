import { Link, usePage } from '@inertiajs/react';
import { PanelLeftClose, PanelLeftOpen } from 'lucide-react';
import { useState, type ReactNode } from 'react';

import AvisoAtualizacao from '@/components/AvisoAtualizacao';
import {
    EscolhaDeTema,
    Gaveta,
    IndicadorConexao,
    MenuDaPessoa,
    Navegacao,
    SeletorDeLoja,
    useTelaLarga,
} from '@/components/navegacao';
import { Moldura } from '@/layouts/moldura';
import { useMenuRecolhido } from '@/tema';
import { EstadoDaLoja } from '@/components/abertura-da-loja';
import FaixaDaAssinatura from '@/components/faixa-da-assinatura';
import FaixaDosComunicados from '@/components/faixa-dos-comunicados';
import FaixaDoSuporte from '@/components/faixa-do-suporte';

/**
 * Moldura da retaguarda (docs/design.md, 12.1): barra superior fixa, menu lateral recolhível e o
 * conteúdo na largura toda. Layout persistente: barra e menu ficam parados entre as páginas.
 */
export default function Retaguarda({ children }: { children: ReactNode }) {
    const { url, props } = usePage();
    const larga = useTelaLarga();
    const [recolhido, alternarRecolhido] = useMenuRecolhido(props.auth.usuario?.id);
    const [gaveta, setGaveta] = useState(false);
    const atual = url.split('?')[0];

    const expandido = larga ? !recolhido : gaveta;
    const IconeMenu = expandido ? PanelLeftClose : PanelLeftOpen;

    return (
        <Moldura>
            <div className="flex min-h-dvh flex-col">
                <header className="sticky top-0 z-30 flex h-14 items-center gap-1 border-b border-linha bg-papel pr-2 pl-2 sm:gap-2 lg:pr-4">
                    <button
                        type="button"
                        aria-label="Menu"
                        aria-expanded={expandido}
                        aria-controls={larga ? 'menu-lateral' : 'gaveta'}
                        title={larga ? (recolhido ? 'Abrir o menu' : 'Recolher o menu') : 'Abrir o menu'}
                        onClick={() => (larga ? alternarRecolhido() : setGaveta(true))}
                        className="pressiona inline-flex size-11 shrink-0 items-center justify-center rounded-ui text-chapa hover:bg-balcao"
                    >
                        <IconeMenu aria-hidden className="size-5" />
                    </button>
                    <Link
                        href="/"
                        translate="no"
                        className="placa inline-flex min-h-11 items-center px-1 text-secao text-chapa sm:px-2"
                    >
                        Lancheiro
                    </Link>
                    <span aria-hidden className="mx-1 hidden h-6 w-px bg-linha md:block" />
                    <div className="hidden min-w-0 md:block">
                        <SeletorDeLoja />
                    </div>
                    <div className="ml-auto flex items-center gap-1 sm:gap-2 lg:gap-3">
                        <IndicadorConexao />
                        <div className="hidden md:block">
                            <EscolhaDeTema local="barra" />
                        </div>
                        <EstadoDaLoja />
                        <MenuDaPessoa />
                    </div>
                </header>
                <div className="flex flex-1">
                    <aside
                        id="menu-lateral"
                        aria-label="Menu lateral"
                        data-recolhido={recolhido || undefined}
                        className={`sticky top-14 hidden h-[calc(100dvh-3.5rem)] shrink-0 overflow-x-hidden overflow-y-auto [scrollbar-width:thin] border-r border-linha bg-papel transition-[width] duration-(--duracao-tela) ease-toque lg:block ${recolhido ? 'w-16' : 'w-60'}`}
                    >
                        <Navegacao local="lateral" recolhido={recolhido} />
                    </aside>
                    <main id="conteudo" className="flex min-w-0 flex-1 flex-col">
                        <AvisoAtualizacao />
                        <FaixaDoSuporte />
                        <FaixaDaAssinatura />
                        <FaixaDosComunicados />
                        <div
                            key={atual}
                            className="flex flex-1 animate-tela flex-col gap-6 px-4 py-6 md:px-6 lg:px-8 lg:py-8"
                        >
                            {children}
                        </div>
                    </main>
                </div>
                {!larga && <Gaveta aberta={gaveta} aoMudar={setGaveta} />}
            </div>
        </Moldura>
    );
}

export const naRetaguarda = (pagina: ReactNode) => <Retaguarda>{pagina}</Retaguarda>;
