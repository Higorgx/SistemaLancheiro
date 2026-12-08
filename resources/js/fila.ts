// Fila local de eventos do aparelho no IndexedDB (arquitetura, seção 8).
// Conta pendências e envia o que está pendente para `POST /sync/eventos` (H14).

import { useEffect, useSyncExternalStore } from 'react';

export const BANCO_LOCAL = 'lancheiro';
export const LOJA_EVENTOS = 'eventos';

export type EstadoEvento = 'pendente' | 'confirmado' | 'conflito' | 'rejeitado';

export interface EventoLocal {
    id: string;
    loja: number;
    tipo: string;
    aparelho: string;
    sequencia: number;
    estado: EstadoEvento;
    criado_em: string;
    dados: unknown;
    /** Motivo informado pelo servidor quando o evento fica em conflito ou rejeitado. */
    motivo?: string | null;
}

interface ResultadoDoServidor {
    id: string;
    estado: Exclude<EstadoEvento, 'pendente'>;
    motivo: string | null;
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

function pedido<T>(requisicao: IDBRequest<T>): Promise<T> {
    return new Promise((resolver, rejeitar) => {
        requisicao.onsuccess = () => resolver(requisicao.result);
        requisicao.onerror = () => rejeitar(requisicao.error);
    });
}

async function pendentesDa(loja: number): Promise<EventoLocal[]> {
    const banco = await abrir();
    try {
        const todos = await pedido<EventoLocal[]>(
            banco.transaction(LOJA_EVENTOS, 'readonly').objectStore(LOJA_EVENTOS).index('estado').getAll('pendente'),
        );
        return todos
            .filter((evento) => evento.loja === loja)
            .sort((a, b) => a.aparelho.localeCompare(b.aparelho) || a.sequencia - b.sequencia);
    } finally {
        banco.close();
    }
}

async function registrarResultados(eventos: EventoLocal[], resultados: ResultadoDoServidor[]) {
    const porId = new Map(resultados.map((resultado) => [resultado.id, resultado]));
    const banco = await abrir();
    try {
        const transacao = banco.transaction(LOJA_EVENTOS, 'readwrite');
        for (const evento of eventos) {
            const resultado = porId.get(evento.id);
            if (resultado) {
                transacao
                    .objectStore(LOJA_EVENTOS)
                    .put({ ...evento, estado: resultado.estado, motivo: resultado.motivo });
            }
        }
        await new Promise<void>((resolver, rejeitar) => {
            transacao.oncomplete = () => resolver();
            transacao.onerror = () => rejeitar(transacao.error);
        });
    } finally {
        banco.close();
    }
}

function tokenCsrf(): string {
    const cookie = document.cookie.split('; ').find((parte) => parte.startsWith('XSRF-TOKEN='));
    return cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : '';
}

const TAMANHO_DO_LOTE = 100;
let enviando = false;

/**
 * Envia os eventos pendentes da loja ativa. O servidor responde o estado de cada um; reenvio do
 * mesmo evento é seguro (D-09). Sem internet, sem sessão ou com erro, tudo continua pendente.
 */
export async function enviarPendentes(loja: number): Promise<void> {
    if (enviando || !navigator.onLine) return;
    enviando = true;
    try {
        const pendentes = await pendentesDa(loja);
        for (let inicio = 0; inicio < pendentes.length; inicio += TAMANHO_DO_LOTE) {
            const lote = pendentes.slice(inicio, inicio + TAMANHO_DO_LOTE);
            const resposta = await fetch('/sync/eventos', {
                method: 'POST',
                credentials: 'same-origin',
                headers: {
                    Accept: 'application/json',
                    'Content-Type': 'application/json',
                    'X-XSRF-TOKEN': tokenCsrf(),
                },
                body: JSON.stringify({
                    eventos: lote.map(({ estado: _estado, motivo: _motivo, ...evento }) => evento),
                }),
            });
            if (!resposta.ok) return;
            await registrarResultados(lote, (await resposta.json()) as ResultadoDoServidor[]);
        }
    } catch {
        // Rede caiu no meio do envio: os eventos seguem pendentes para a próxima tentativa.
    } finally {
        enviando = false;
        await atualizarPendentes();
    }
}

/** Mantém a fila da loja sendo enviada enquanto qualquer tela logada está aberta. */
export function useEnvioDaFila(loja: number | undefined) {
    useEffect(() => {
        if (loja === undefined) return;
        const enviar = () => void enviarPendentes(loja);
        enviar();
        const intervalo = window.setInterval(enviar, 5000);
        window.addEventListener('online', enviar);
        return () => {
            window.clearInterval(intervalo);
            window.removeEventListener('online', enviar);
        };
    }, [loja]);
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
