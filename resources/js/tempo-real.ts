// Camada única de atualização em tempo real (D-05, H11). Nenhuma outra parte do frontend importa
// Echo ou Pusher: quando a D-05 for decidida para produção, só este arquivo muda.

import { configureEcho, useEcho } from '@laravel/echo-react';

let ligado = false;

/** Liga o Echo ao Reverb local quando a chave existe no build; sem ela, as telas usam só recarga. */
export function iniciarTempoReal() {
    const chave = import.meta.env.VITE_REVERB_APP_KEY as string | undefined;
    if (!chave) return;

    configureEcho({
        broadcaster: 'reverb',
        namespace: false,
        key: chave,
        wsHost: import.meta.env.VITE_REVERB_HOST as string,
        wsPort: Number(import.meta.env.VITE_REVERB_PORT),
        wssPort: Number(import.meta.env.VITE_REVERB_PORT),
        forceTLS: import.meta.env.VITE_REVERB_SCHEME === 'https',
        enabledTransports: ['ws', 'wss'],
    });
    ligado = true;
}

export function tempoRealLigado() {
    return ligado;
}

export interface PedidoConfirmado {
    pedido_id: string;
    numero: string;
}

/** Pedidos confirmados da cozinha da loja. Só pode ser usado quando tempoRealLigado(). */
export function useCozinha(lojaId: number, aoConfirmar: (pedido: PedidoConfirmado) => void) {
    useEcho<PedidoConfirmado>(`loja.${lojaId}.cozinha`, 'PedidoConfirmado', aoConfirmar);
}

export interface ChamadoDaMesa {
    mesa: string;
    tipo: 'garcom' | 'conta';
}

/** Mesa chamou o garçom ou pediu a conta pelo QR (H122). Só pode ser usado quando tempoRealLigado(). */
export function useMesas(lojaId: number, aoChamar: (chamado: ChamadoDaMesa) => void) {
    useEcho<ChamadoDaMesa>(`loja.${lojaId}.mesas`, 'ChamadoDaMesa', aoChamar);
}
