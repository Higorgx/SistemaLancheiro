// Registro do service worker e troca de versão segura (D-07, RNF-16).
//
// Uma versão nova chega de dois jeitos:
// - Inertia: visita com versão de assets antiga recebe 409 e o cliente recarrega a página,
//   disparando antes o evento cancelável `inertia:location`.
// - Service worker: um sw.js novo instala e fica em espera até a página pedir SKIP_WAITING.
// Com venda pendente ou venda aberta no PDV, os dois ficam adiados; aplicarAtualizacao() troca
// quando a fila esvazia e não há venda aberta (H63).

import { router } from '@inertiajs/react';
import { useSyncExternalStore } from 'react';

import { acompanharPendentes, atualizarPendentes, pendentesAgora } from '@/fila';

let disponivel = false;
let vendaAberta = false;

/** O PDV avisa quando tem itens lançados e ainda não recebidos: a troca de versão espera (H63). */
export function marcarVendaAberta(aberta: boolean) {
    vendaAberta = aberta;
}
const ouvintes = new Set<() => void>();

function marcarDisponivel() {
    disponivel = true;
    ouvintes.forEach((avisar) => avisar());
}

export function useAtualizacaoDisponivel(): boolean {
    return useSyncExternalStore(
        (avisar) => {
            ouvintes.add(avisar);
            return () => ouvintes.delete(avisar);
        },
        () => disponivel,
        () => false,
    );
}

/** Troca para a versão nova. Recusa, dizendo o motivo, com venda aberta ou venda pendente. */
export async function aplicarAtualizacao(): Promise<'aplicada' | 'venda_aberta' | 'pendentes'> {
    if (vendaAberta) {
        return 'venda_aberta';
    }
    if ((await atualizarPendentes()) > 0) {
        return 'pendentes';
    }

    const registro = await navigator.serviceWorker?.getRegistration();
    if (registro?.waiting) {
        navigator.serviceWorker.addEventListener('controllerchange', () => window.location.reload(), { once: true });
        registro.waiting.postMessage({ type: 'SKIP_WAITING' });
    } else {
        window.location.reload();
    }
    return 'aplicada';
}

// Instalação (H18): o navegador oferece pelo evento `beforeinstallprompt`, que guardamos até a pessoa
// tocar em "Instalar o Lancheiro". Instalado, o evento some e o botão também.
interface PedidoDeInstalacao extends Event {
    prompt: () => Promise<unknown>;
}

let instalacao: PedidoDeInstalacao | null = null;
const ouvintesDaInstalacao = new Set<() => void>();

function mudarInstalacao(pedido: PedidoDeInstalacao | null) {
    instalacao = pedido;
    ouvintesDaInstalacao.forEach((avisar) => avisar());
}

/** Verdadeiro quando o navegador oferece instalar o aplicativo. */
export function usePodeInstalar(): boolean {
    return useSyncExternalStore(
        (avisar) => {
            ouvintesDaInstalacao.add(avisar);
            return () => ouvintesDaInstalacao.delete(avisar);
        },
        () => instalacao !== null,
        () => false,
    );
}

export async function instalar() {
    const pedido = instalacao;
    // O navegador aceita o pedido uma vez só; depois de usado, o botão some.
    mudarInstalacao(null);
    await pedido?.prompt();
}

/**
 * Guarda a cópia do PDV assim que a pessoa está numa loja, sem esperar que ela abra /pdv com a
 * página inteira: quem entra pelo login e navega pelo Inertia também abre o PDV sem servidor.
 */
async function guardarPdv() {
    if (!('caches' in window) || !navigator.serviceWorker?.controller) return;
    const cache = await caches.open('paginas-html');
    if (await cache.match('/pdv')) return;
    const resposta = await fetch('/pdv', { headers: { Accept: 'text/html' } });
    const html = (resposta.headers.get('content-type') ?? '').startsWith('text/html');
    // Sem permissão de PDV (403) ou sessão vencida (redireciona ao login): nada a guardar.
    if (resposta.ok && !resposta.redirected && html) {
        await cache.put('/pdv', resposta);
    }
}

export function iniciarPwa() {
    acompanharPendentes();

    router.on('navigate', (evento) => {
        if (evento.detail.page.props.auth?.loja) {
            void guardarPdv().catch(() => {});
        }
    });

    window.addEventListener('beforeinstallprompt', (evento) => {
        evento.preventDefault();
        mudarInstalacao(evento as PedidoDeInstalacao);
    });
    window.addEventListener('appinstalled', () => mudarInstalacao(null));

    document.addEventListener('inertia:location', (evento) => {
        const { versionChange } = (evento as CustomEvent<{ versionChange: boolean }>).detail;
        if (versionChange && (vendaAberta || pendentesAgora() > 0)) {
            evento.preventDefault();
            marcarDisponivel();
        }
    });

    if (!('serviceWorker' in navigator)) {
        return;
    }

    void navigator.serviceWorker
        .register('/sw.js', { scope: '/' })
        .then((registro) => {
            const acompanhar = (worker: ServiceWorker | null) => {
                worker?.addEventListener('statechange', () => {
                    if (worker.state === 'installed' && navigator.serviceWorker.controller) {
                        marcarDisponivel();
                    }
                });
            };

            if (registro.waiting && navigator.serviceWorker.controller) {
                marcarDisponivel();
            }
            acompanhar(registro.installing);
            registro.addEventListener('updatefound', () => acompanhar(registro.installing));
        })
        .catch((erro: unknown) => console.error('Falha ao registrar o service worker', erro));
}

/** Ao sair, a cópia do PDV guardada para uso sem internet não pode ficar com os dados de quem saiu. */
export async function esquecerPaginasGuardadas() {
    if ('caches' in window) {
        await caches.delete('paginas-html');
    }
}
