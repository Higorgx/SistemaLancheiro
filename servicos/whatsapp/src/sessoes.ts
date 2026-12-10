// Sessões por loja (H95 CA1, CA4, CA5; H97 CA3): abre e devolve o QR Code, informa o estado, envia uma
// mensagem a um número e encerra. Sem regra de negócio e sem envio em lote: quem decide é o Lancheiro.

import { createHmac } from 'node:crypto';

import { DisconnectReason } from 'baileys';
import type { AuthenticationState, ConnectionState, WAMessage } from 'baileys';

import type { Cofre, Guardado } from './cofre.ts';

export type Estado = 'conectando' | 'qrcode' | 'conectado' | 'reconectando' | 'desconectado';

/** Parte do socket do Baileys que o serviço usa; os testes trocam por uma conexão simulada. */
export interface Conexao {
    ev: {
        on(evento: 'connection.update', ouvinte: (mudanca: Partial<ConnectionState>) => void): void;
        on(evento: 'creds.update', ouvinte: () => void): void;
        on(evento: 'messages.upsert', ouvinte: (lote: { messages: WAMessage[]; type: string }) => void): void;
    };
    sendMessage(jid: string, conteudo: { text: string }): Promise<unknown>;
    logout(): Promise<void>;
    end(erro: Error | undefined): void;
}

export type Conectar = (state: AuthenticationState) => Conexao;

interface Sessao {
    estado: Estado;
    qr: string | null;
    conexao: Conexao | null;
    tentativas: number;
    guardado: Guardado;
    salvar: () => Promise<void>;
    encerrando: boolean;
}

/** Espera antes da reconexão: dobra a cada tentativa, até 1 minuto. */
export const espera = (tentativa: number) => Math.min(60_000, 1_000 * 2 ** tentativa);

export const assinar = (corpo: string, segredo: string) => createHmac('sha256', segredo).update(corpo).digest('hex');

/** Telefone de quem escreveu, só de conversa individual; grupo e status ficam de fora. */
export function telefone(mensagem: WAMessage): string | null {
    const { remoteJid, remoteJidAlt } = mensagem.key;
    const jid = [remoteJid, remoteJidAlt].find((outro) => outro?.endsWith('@s.whatsapp.net'));
    return jid ? jid.split('@')[0].split(':')[0] : null;
}

export function texto(mensagem: WAMessage): string | null {
    return mensagem.message?.conversation ?? mensagem.message?.extendedTextMessage?.text ?? null;
}

/** Tentativas de entregar um aviso ao webhook antes de desistir. */
export const TENTATIVAS_DO_WEBHOOK = 4;

export class Sessoes {
    private readonly sessoes = new Map<string, Sessao>();
    private readonly cofre: Cofre;
    private readonly conectar: Conectar;
    private readonly agendar: (funcao: () => void, ms: number) => void;

    constructor(
        cofre: Cofre,
        conectar: Conectar,
        agendar: (funcao: () => void, ms: number) => void = (funcao, ms) => void setTimeout(funcao, ms),
    ) {
        this.cofre = cofre;
        this.conectar = conectar;
        this.agendar = agendar;
    }

    /** Reabre as sessões gravadas, sem novo QR Code (CA3). */
    async retomar(): Promise<void> {
        for (const loja of await this.cofre.lojas()) {
            // Arquivo corrompido ou de outra chave não derruba as outras lojas.
            try {
                const guardado = await this.cofre.ler(loja);
                if (guardado?.creds) await this.iniciar(loja, guardado);
            } catch (erro) {
                console.error(`sessão da loja ${loja} não reabriu: ${String(erro)}`);
            }
        }
    }

    async abrir(loja: string, webhook: string, segredo: string): Promise<{ estado: Estado; qr: string | null }> {
        const atual = this.sessoes.get(loja);
        if (atual && atual.estado !== 'desconectado') {
            atual.guardado.webhook = webhook;
            atual.guardado.segredo = segredo;
            await atual.salvar();
            return this.estado(loja);
        }
        const guardado = (await this.cofre.ler(loja)) ?? { webhook, segredo };
        await this.iniciar(loja, { ...guardado, webhook, segredo });
        // O QR Code chega pela conexão logo depois de abrir: espera um pouco para já devolver.
        for (let espera = 0; espera < 100 && this.estado(loja).estado === 'conectando'; espera++) {
            await new Promise((pronto) => setTimeout(pronto, 100));
        }
        return this.estado(loja);
    }

    estado(loja: string): { estado: Estado; qr: string | null } {
        const sessao = this.sessoes.get(loja);
        return { estado: sessao?.estado ?? 'desconectado', qr: sessao?.qr ?? null };
    }

    /** Uma mensagem para um número. Não existe envio para vários de uma vez. */
    async enviar(loja: string, numero: string, conteudo: string): Promise<boolean> {
        const sessao = this.sessoes.get(loja);
        if (sessao?.estado !== 'conectado' || !sessao.conexao) return false;
        await sessao.conexao.sendMessage(`${numero.replace(/\D/g, '')}@s.whatsapp.net`, { text: conteudo });
        return true;
    }

    async encerrar(loja: string): Promise<void> {
        const sessao = this.sessoes.get(loja);
        if (sessao) {
            sessao.encerrando = true;
            await sessao.conexao?.logout().catch(() => undefined);
            sessao.conexao?.end(undefined);
            this.sessoes.delete(loja);
        }
        await this.cofre.apagar(loja);
    }

    private async iniciar(loja: string, guardado: Guardado): Promise<void> {
        const sessao: Sessao = this.sessoes.get(loja) ?? {
            estado: 'conectando',
            qr: null,
            conexao: null,
            tentativas: 0,
            guardado,
            salvar: async () => undefined,
            encerrando: false,
        };
        sessao.guardado = guardado;
        this.sessoes.set(loja, sessao);
        const { state, salvar } = await this.cofre.autenticacao(loja, guardado);
        sessao.salvar = salvar;
        await salvar();
        const conexao = this.conectar(state);
        sessao.conexao = conexao;
        conexao.ev.on('creds.update', () => void salvar());
        conexao.ev.on('connection.update', (mudanca) => void this.mudou(loja, sessao, conexao, mudanca));
        conexao.ev.on('messages.upsert', ({ messages, type }) => {
            if (type !== 'notify') return;
            for (const mensagem of messages) {
                const numero = telefone(mensagem);
                const conteudo = texto(mensagem);
                if (mensagem.key.fromMe || !numero || !conteudo || !mensagem.key.id) continue;
                // O nome do perfil ajuda a loja a reconhecer quem escreveu e a cadastrar o cliente.
                const nome = mensagem.pushName?.trim().slice(0, 100) || null;
                void this.avisar(sessao, {
                    tipo: 'mensagem',
                    id: mensagem.key.id,
                    telefone: numero,
                    texto: conteudo,
                    nome,
                });
            }
        });
    }

    private async mudou(loja: string, sessao: Sessao, conexao: Conexao, mudanca: Partial<ConnectionState>) {
        if (sessao.conexao !== conexao || sessao.encerrando) return;
        if (mudanca.qr) {
            sessao.estado = 'qrcode';
            sessao.qr = mudanca.qr;
        }
        if (mudanca.connection === 'open') {
            sessao.estado = 'conectado';
            sessao.qr = null;
            sessao.tentativas = 0;
            await this.avisar(sessao, { tipo: 'estado', estado: 'conectado' });
        }
        if (mudanca.connection !== 'close') return;
        const codigo = (mudanca.lastDisconnect?.error as { output?: { statusCode?: number } } | undefined)?.output
            ?.statusCode;
        if (codigo === DisconnectReason.loggedOut) {
            sessao.estado = 'desconectado';
            sessao.qr = null;
            sessao.conexao = null;
            await this.cofre.apagar(loja);
            await this.avisar(sessao, { tipo: 'estado', estado: 'desconectado' });
            return;
        }
        const primeiraQueda = sessao.estado !== 'reconectando';
        sessao.estado = 'reconectando';
        const ms = espera(sessao.tentativas++);
        this.agendar(() => {
            if (this.sessoes.get(loja) === sessao && !sessao.encerrando) {
                this.iniciar(loja, sessao.guardado).catch((erro: unknown) =>
                    console.error(`loja ${loja} não reconectou: ${String(erro)}`),
                );
            }
        }, ms);
        if (primeiraQueda) await this.avisar(sessao, { tipo: 'estado', estado: 'reconectando' });
    }

    /**
     * Repassa ao webhook da loja, assinado com o segredo dela (CA4, CA5). Resposta de erro (429, 5xx)
     * ou falha de rede tenta de novo algumas vezes; o webhook não duplica, porque confere o id.
     */
    private async avisar(sessao: Sessao, dados: Record<string, string | null>): Promise<void> {
        const corpo = JSON.stringify(dados);
        for (let tentativa = 0; tentativa < TENTATIVAS_DO_WEBHOOK; tentativa++) {
            if (tentativa > 0) await new Promise((pronto) => setTimeout(pronto, 500 * 2 ** tentativa));
            try {
                const resposta = await fetch(sessao.guardado.webhook, {
                    method: 'POST',
                    headers: {
                        'content-type': 'application/json',
                        'x-lancheiro-assinatura': assinar(corpo, sessao.guardado.segredo),
                    },
                    body: corpo,
                });
                // 4xx que não é limite (assinatura errada, loja desligada) não melhora repetindo.
                if (resposta.ok || (resposta.status < 500 && resposta.status !== 429)) return;
                console.error(`webhook da loja respondeu ${resposta.status}`);
            } catch (erro) {
                console.error(`webhook da loja falhou: ${String(erro)}`);
            }
        }
    }
}
