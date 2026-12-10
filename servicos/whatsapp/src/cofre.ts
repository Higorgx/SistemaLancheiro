// Sessão do WhatsApp de cada loja num arquivo só, cifrado com AES-256-GCM (H95 CA3): nada da
// sessão fica em texto puro no disco, e o reinício do serviço reabre sem novo QR Code.

import { createCipheriv, createDecipheriv, randomBytes } from 'node:crypto';
import { mkdir, readFile, readdir, rename, rm, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

import { BufferJSON, initAuthCreds, proto } from 'baileys';
import type { AuthenticationState, SignalDataTypeMap } from 'baileys';

export interface Guardado {
    /** Webhook da loja no Lancheiro e o segredo que assina o que vai para ele. */
    webhook: string;
    segredo: string;
    creds?: unknown;
    chaves?: Record<string, Record<string, unknown>>;
}

export class Cofre {
    private readonly pasta: string;
    private readonly chave: Buffer;

    constructor(pasta: string, chave: Buffer) {
        if (chave.length !== 32) throw new Error('a chave do cofre precisa de 32 bytes');
        this.pasta = pasta;
        this.chave = chave;
    }

    private arquivo(loja: string): string {
        return join(this.pasta, `${loja}.sessao`);
    }

    async lojas(): Promise<string[]> {
        await mkdir(this.pasta, { recursive: true });
        return (await readdir(this.pasta)).filter((nome) => nome.endsWith('.sessao')).map((nome) => nome.slice(0, -7));
    }

    async ler(loja: string): Promise<Guardado | null> {
        let cifrado: Buffer;
        try {
            cifrado = await readFile(this.arquivo(loja));
        } catch {
            return null;
        }
        const decifra = createDecipheriv('aes-256-gcm', this.chave, cifrado.subarray(0, 12));
        decifra.setAuthTag(cifrado.subarray(12, 28));
        const claro = Buffer.concat([decifra.update(cifrado.subarray(28)), decifra.final()]);
        return JSON.parse(claro.toString('utf8'), BufferJSON.reviver) as Guardado;
    }

    // O Baileys grava várias chaves ao mesmo tempo no pareamento: em paralelo, duas gravações
    // disputavam o mesmo `.tmp` e o rename da segunda falhava. Uma de cada vez por loja.
    private readonly gravando = new Map<string, Promise<void>>();

    gravar(loja: string, dados: Guardado): Promise<void> {
        const anterior = this.gravando.get(loja) ?? Promise.resolve();
        const esta = anterior.catch(() => {}).then(() => this.gravarAgora(loja, dados));
        this.gravando.set(loja, esta);
        return esta;
    }

    private async gravarAgora(loja: string, dados: Guardado): Promise<void> {
        await mkdir(this.pasta, { recursive: true });
        const iv = randomBytes(12);
        const cifra = createCipheriv('aes-256-gcm', this.chave, iv);
        const corpo = Buffer.concat([cifra.update(JSON.stringify(dados, BufferJSON.replacer), 'utf8'), cifra.final()]);
        const temporario = `${this.arquivo(loja)}.tmp`;
        await writeFile(temporario, Buffer.concat([iv, cifra.getAuthTag(), corpo]), { mode: 0o600 });
        await rename(temporario, this.arquivo(loja));
    }

    async apagar(loja: string): Promise<void> {
        await rm(this.arquivo(loja), { force: true });
    }

    /** Estado de autenticação do Baileys que grava cifrado a cada mudança. */
    // ponytail: regrava o arquivo inteiro a cada chave nova; basta para uma sessão por loja.
    async autenticacao(
        loja: string,
        guardado: Guardado,
    ): Promise<{ state: AuthenticationState; salvar: () => Promise<void> }> {
        guardado.creds ??= initAuthCreds();
        const chaves = (guardado.chaves ??= {});
        const salvar = () => this.gravar(loja, guardado);
        const state: AuthenticationState = {
            creds: guardado.creds as AuthenticationState['creds'],
            keys: {
                get: async <T extends keyof SignalDataTypeMap>(tipo: T, ids: string[]) => {
                    const achados: { [id: string]: SignalDataTypeMap[T] } = {};
                    for (const id of ids) {
                        let valor = chaves[tipo]?.[id];
                        if (valor === undefined) continue;
                        if (tipo === 'app-state-sync-key')
                            valor = proto.Message.AppStateSyncKeyData.fromObject(valor as object);
                        achados[id] = valor as SignalDataTypeMap[T];
                    }
                    return achados;
                },
                set: async (novos) => {
                    for (const [tipo, valores] of Object.entries(novos)) {
                        const doTipo = (chaves[tipo] ??= {});
                        for (const [id, valor] of Object.entries(valores ?? {})) {
                            if (valor === null || valor === undefined) delete doTipo[id];
                            else doTipo[id] = valor;
                        }
                    }
                    await salvar();
                },
            },
        };
        return { state, salvar };
    }
}
