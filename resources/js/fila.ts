// Fila local de eventos do aparelho no IndexedDB (arquitetura, seção 8).
// Conta pendências e envia o que está pendente para `POST /sync/eventos` (H14).

import { useEffect, useSyncExternalStore } from 'react';

export const BANCO_LOCAL = 'lancheiro';
export const LOJA_EVENTOS = 'eventos';

export type EstadoEvento = 'pendente' | 'confirmado' | 'conflito' | 'rejeitado';

export interface EventoLocal {
    id: string;
    loja: number;
    /** Quem registrou: o evento só sobe na sessão dessa pessoa, nessa loja (o servidor grava o usuário da sessão). */
    usuario: number;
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

function pedido<T>(requisicao: IDBRequest<T>): Promise<T> {
    return new Promise((resolver, rejeitar) => {
        requisicao.onsuccess = () => resolver(requisicao.result);
        requisicao.onerror = () => rejeitar(requisicao.error);
    });
}

interface Sessao {
    loja: number;
    usuario: number;
}

/**
 * Pendentes desta pessoa nesta loja. Eventos de outra loja ou de outra pessoa ficam guardados no
 * aparelho e sobem quando ela voltar a essa loja (D-24); não contam aqui nem seguram a troca de versão.
 */
async function pendentesDa({ loja, usuario }: Sessao): Promise<EventoLocal[]> {
    const banco = await abrir();
    try {
        const todos = await pedido<EventoLocal[]>(
            banco.transaction(LOJA_EVENTOS, 'readonly').objectStore(LOJA_EVENTOS).index('estado').getAll('pendente'),
        );
        return todos
            .filter((evento) => evento.loja === loja && evento.usuario === usuario)
            .sort((a, b) => a.aparelho.localeCompare(b.aparelho) || a.sequencia - b.sequencia);
    } finally {
        banco.close();
    }
}

const CHAVE_APARELHO = 'lancheiro:aparelho';
const CHAVE_SEQUENCIA = 'lancheiro:sequencia';

/** Prefixo deste aparelho no número das vendas, criado na primeira venda e guardado nele. */
export function prefixoDoAparelho(): string {
    let prefixo = localStorage.getItem(CHAVE_APARELHO);
    if (!prefixo) {
        prefixo = crypto.randomUUID().replace(/-/g, '').slice(0, 4).toUpperCase();
        localStorage.setItem(CHAVE_APARELHO, prefixo);
    }
    return prefixo;
}

// ponytail: contador no localStorage, sem trava entre abas; duas abas do PDV no mesmo aparelho podem repetir o número.
/** Próximo número da sequência deste aparelho: ordena os eventos e numera as vendas. */
export function proximaSequencia(): number {
    const proxima = Number(localStorage.getItem(CHAVE_SEQUENCIA) ?? '0') + 1;
    localStorage.setItem(CHAVE_SEQUENCIA, String(proxima));
    return proxima;
}

/** Grava o evento no aparelho como pendente e tenta enviar já, se houver internet. */
export async function registrarEvento(evento: EventoLocal): Promise<void> {
    const banco = await abrir();
    try {
        const transacao = banco.transaction(LOJA_EVENTOS, 'readwrite');
        transacao.objectStore(LOJA_EVENTOS).put(evento);
        await new Promise<void>((resolver, rejeitar) => {
            transacao.oncomplete = () => resolver();
            transacao.onerror = () => rejeitar(transacao.error);
        });
    } finally {
        banco.close();
    }
    await atualizarPendentes();
    if (sessaoAtual) void enviarPendentes(sessaoAtual);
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

export function tokenCsrf(): string {
    const cookie = document.cookie.split('; ').find((parte) => parte.startsWith('XSRF-TOKEN='));
    return cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : '';
}

const TAMANHO_DO_LOTE = 100;
let enviando = false;

/**
 * Envia os eventos pendentes da loja ativa. O servidor responde o estado de cada um; reenvio do
 * mesmo evento é seguro (D-09). Sem internet, sem sessão ou com erro, tudo continua pendente.
 */
async function enviarPendentes(sessao: Sessao): Promise<void> {
    if (enviando || !navigator.onLine) return;
    enviando = true;
    try {
        const pendentes = await pendentesDa(sessao);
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
                    eventos: lote.map(({ estado: _estado, motivo: _motivo, usuario: _usuario, ...evento }) => evento),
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

// Pessoa e loja da sessão aberta nesta aba; sem sessão, nada conta como pendente.
let sessaoAtual: Sessao | null = null;

/** Mantém a fila desta pessoa nesta loja sendo enviada enquanto qualquer tela logada está aberta. */
export function useEnvioDaFila(loja: number | undefined, usuario: number | undefined) {
    useEffect(() => {
        if (loja === undefined || usuario === undefined) return;
        const sessao = { loja, usuario };
        sessaoAtual = sessao;
        const enviar = () => void enviarPendentes(sessao);
        enviar();
        const intervalo = window.setInterval(enviar, 5000);
        window.addEventListener('online', enviar);
        return () => {
            sessaoAtual = null;
            window.clearInterval(intervalo);
            window.removeEventListener('online', enviar);
        };
    }, [loja, usuario]);
}

// Contagem em memória, para decisões síncronas (adiar a troca de versão) e para o trilho.
let pendentes = 0;
const ouvintes = new Set<() => void>();

export function pendentesAgora(): number {
    return pendentes;
}

/** Venda e pagamento dela são uma venda a sincronizar: o pagamento só conta sozinho se a venda já subiu. */
export function contarPendentes(lista: EventoLocal[]): number {
    const vendas = new Set(lista.filter((evento) => evento.tipo === 'venda_criada').map((evento) => evento.id));
    return lista.filter(
        (evento) =>
            evento.tipo !== 'pagamento_registrado' || !vendas.has((evento.dados as { venda?: string }).venda ?? ''),
    ).length;
}

/** Limites da operação sem sincronizar, por aparelho (arquitetura 8.7, D-07): aviso em 80%, bloqueio no limite. */
export const LIMITE_DE_EVENTOS = 500;
export const LIMITE_DE_HORAS = 12;

export type SituacaoDoLimite = 'normal' | 'aviso' | 'bloqueio';

/** Situação da fila deste aparelho: eventos pendentes e horas desde o mais antigo. */
export function situacaoDoLimite(eventos: number, horas: number): SituacaoDoLimite {
    if (eventos >= LIMITE_DE_EVENTOS || horas >= LIMITE_DE_HORAS) return 'bloqueio';
    if (eventos >= LIMITE_DE_EVENTOS * 0.8 || horas >= LIMITE_DE_HORAS * 0.8) return 'aviso';
    return 'normal';
}

/** Todos os pendentes do aparelho, de qualquer loja ou pessoa: o limite é do aparelho. */
async function filaDoAparelho(): Promise<{ eventos: number; horas: number }> {
    const banco = await abrir();
    try {
        const todos = await pedido<EventoLocal[]>(
            banco.transaction(LOJA_EVENTOS, 'readonly').objectStore(LOJA_EVENTOS).index('estado').getAll('pendente'),
        );
        const maisAntigo = Math.min(...todos.map((evento) => Date.parse(evento.criado_em)));
        return {
            eventos: todos.length,
            horas: todos.length > 0 ? Math.max(0, (Date.now() - maisAntigo) / 3_600_000) : 0,
        };
    } finally {
        banco.close();
    }
}

// Retrato da fila do aparelho para o aviso de limite: "situação|eventos|horas inteiras".
let limite = 'normal|0|0';

export async function atualizarPendentes(): Promise<number> {
    const contagem = sessaoAtual ? contarPendentes(await pendentesDa(sessaoAtual)) : 0;
    const fila = await filaDoAparelho();
    const retrato = `${situacaoDoLimite(fila.eventos, fila.horas)}|${fila.eventos}|${Math.floor(fila.horas)}`;
    if (contagem !== pendentes || retrato !== limite) {
        pendentes = contagem;
        limite = retrato;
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

/** Situação do aparelho frente aos limites sem sincronizar (H60). */
export function useLimiteSemInternet(): { situacao: SituacaoDoLimite; eventos: number; horas: number } {
    const [situacao, eventos, horas] = useSyncExternalStore(
        assinar,
        () => limite,
        () => 'normal|0|0',
    ).split('|');
    return { situacao: situacao as SituacaoDoLimite, eventos: Number(eventos), horas: Number(horas) };
}
