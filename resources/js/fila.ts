// Fila local de eventos do aparelho no IndexedDB (arquitetura, seção 8).
// Nesta fase só conta pendências; o envio ao servidor entra na H14.

import { useSyncExternalStore } from 'react';

export const BANCO_LOCAL = 'lancheiro';
export const LOJA_EVENTOS = 'eventos';

export type EstadoEvento = 'pendente' | 'confirmado' | 'rejeitado';

export interface EventoLocal {
    id: string;
    tipo: string;
    estado: EstadoEvento;
    criado_em: string;
    dados: unknown;
}

function abrir(): Promise<IDBDatabase> {
    return new Promise((resolver, rejeitar) => {
        const pedido = indexedDB.open(BANCO_LOCAL, 1);
        pedido.onupgradeneeded = () => {
            const eventos = pedido.result.createObjectStore(LOJA_EVENTOS, { keyPath: 'id' });
            eventos.createIndex('estado', 'estado');
        };
        pedido.onsuccess = () => resolver(pedido.result);
        pedido.onerror = () => rejeitar(pedido.error);
    });
}

export async function contarPendentes(): Promise<number> {
    const banco = await abrir();
    try {
        return await new Promise((resolver, rejeitar) => {
            const pedido = banco
                .transaction(LOJA_EVENTOS, 'readonly')
                .objectStore(LOJA_EVENTOS)
                .index('estado')
                .count('pendente');
            pedido.onsuccess = () => resolver(pedido.result);
            pedido.onerror = () => rejeitar(pedido.error);
        });
    } finally {
        banco.close();
    }
}

// Contagem em memória, para decisões síncronas (adiar a troca de versão) e para o trilho.
let pendentes = 0;
const ouvintes = new Set<() => void>();

export function pendentesAgora(): number {
    return pendentes;
}

export async function atualizarPendentes(): Promise<number> {
    const contagem = await contarPendentes();
    if (contagem !== pendentes) {
        pendentes = contagem;
        ouvintes.forEach((avisar) => avisar());
    }
    return contagem;
}

// ponytail: leitura periódica a cada segundo; trocar por aviso da própria fila quando ela gravar eventos (H14).
let acompanhando = false;

/** Mantém a contagem em dia em qualquer tela, inclusive para adiar a troca de versão. */
export function acompanharPendentes() {
    if (acompanhando) return;
    acompanhando = true;
    void atualizarPendentes();
    window.setInterval(() => void atualizarPendentes(), 1000);
}

function assinar(avisar: () => void) {
    ouvintes.add(avisar);
    return () => ouvintes.delete(avisar);
}

export function usePendentes(): number {
    return useSyncExternalStore(assinar, pendentesAgora, () => 0);
}
