import { usePage } from '@inertiajs/react';
import { Menu } from 'lucide-react';
import { useEffect, useState, type ReactNode } from 'react';

import AvisoAtualizacao from '@/components/AvisoAtualizacao';
import AvisoDeLimite from '@/components/aviso-de-limite';
import { EstadoDaLoja } from '@/components/abertura-da-loja';
import FaixaDaAssinatura from '@/components/faixa-da-assinatura';
import FaixaDoSuporte from '@/components/faixa-do-suporte';
import { Gaveta } from '@/components/navegacao';
import { useMudouDeConexao, useOnline } from '@/conexao';
import { usePendentes } from '@/fila';
import { Moldura } from '@/layouts/moldura';

const WHATSAPP: Record<string, string> = {
    conectado: 'WhatsApp conectado',
    conectando: 'WhatsApp conectando',
    qrcode: 'WhatsApp esperando o QR Code',
    reconectando: 'WhatsApp reconectando',
    desconectado: 'WhatsApp desconectado',
};

function vendasASincronizar(quantidade: number) {
    return quantidade === 1 ? '1 venda a sincronizar' : `${quantidade} vendas a sincronizar`;
}

/**
 * O trilho (docs/design.md, 5.2 e 12.2): botão do menu, depois loja e caixa, conexão, vendas a
 * sincronizar e operador. Sempre nesta ordem. Com o WhatsApp por QR Code, o estado dele entra antes
 * do operador (H97 CA3).
 */
export function Trilho({ aoAbrirMenu, menuAberto }: { aoAbrirMenu: () => void; menuAberto: boolean }) {
    const { auth } = usePage().props;
    const online = useOnline();
    const pulsa = useMudouDeConexao(online);
    const pendentes = usePendentes();

    const loja = auth.loja ? [auth.loja.nome, auth.caixa].filter(Boolean).join(', ') : 'Nenhuma loja escolhida';

    return (
        <header
            aria-label="Trilho"
            className="sticky top-0 z-30 flex flex-wrap items-stretch bg-trilho text-corpo text-trilho-texto max-md:text-apoio [&>*]:max-md:px-3 [&>*]:max-md:py-2"
        >
            <button
                type="button"
                aria-expanded={menuAberto}
                aria-controls="gaveta"
                onClick={aoAbrirMenu}
                className="pressiona inline-flex min-h-12 items-center gap-2 px-4 font-bold hover:bg-trilho-texto/10"
            >
                <Menu aria-hidden className="size-5" />
                Menu
            </button>
            <p className="min-w-0 border-l border-trilho-texto/20 px-4 py-3 font-bold break-words">{loja}</p>
            <p
                key={online ? 'online' : 'offline'}
                data-conexao={online ? 'online' : 'offline'}
                className={`border-l border-trilho-texto/20 px-4 py-3 font-semibold ${pulsa ? 'animate-pulso' : ''} ${online ? '' : 'bg-ketchup text-sobre-ketchup'}`}
            >
                {online ? 'Online' : 'Sem internet'}
            </p>
            <p
                data-pendentes={pendentes}
                className={`numeros border-l border-trilho-texto/20 px-4 py-3 font-semibold ${pendentes > 0 ? 'bg-mostarda text-sobre-mostarda' : ''}`}
            >
                {vendasASincronizar(pendentes)}
            </p>
            {auth.whatsapp && (
                <p
                    data-whatsapp={auth.whatsapp}
                    className={`border-l border-trilho-texto/20 px-4 py-3 font-semibold ${auth.whatsapp === 'conectado' ? '' : 'bg-ketchup text-sobre-ketchup'}`}
                >
                    {WHATSAPP[auth.whatsapp]}
                </p>
            )}
            <div className="ml-auto flex items-center border-l border-trilho-texto/20 px-3 py-1">
                <EstadoDaLoja />
            </div>
            <p className="border-l border-trilho-texto/20 px-4 py-3">
                Operador: {auth.usuario?.nome ?? 'ninguém conectado'}
            </p>
        </header>
    );
}

/** Modo de operação em tela cheia (docs/design.md, 12.2): só o trilho; o menu abre como gaveta. */
export default function Operacao({ children }: { children: ReactNode }) {
    const [gaveta, setGaveta] = useState(false);

    // Movimento mais curto em toda a tela de operação, inclusive na gaveta e nos avisos (design.md, 15).
    useEffect(() => {
        document.documentElement.dataset.modo = 'operacao';
        return () => {
            delete document.documentElement.dataset.modo;
        };
    }, []);

    return (
        <Moldura>
            <div className="flex min-h-dvh flex-col">
                <Trilho aoAbrirMenu={() => setGaveta(true)} menuAberto={gaveta} />
                <AvisoAtualizacao />
                <AvisoDeLimite />
                <FaixaDoSuporte />
                <FaixaDaAssinatura naOperacao />
                <main id="conteudo" className="flex flex-1 flex-col">
                    {children}
                </main>
                <Gaveta aberta={gaveta} aoMudar={setGaveta} />
            </div>
        </Moldura>
    );
}

export const naOperacao = (pagina: ReactNode) => <Operacao>{pagina}</Operacao>;
