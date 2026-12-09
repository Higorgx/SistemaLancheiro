// API do serviço (H95 CA1, CA2): quatro operações por loja e nada mais. Só o backend chama,
// pelo endereço local e com o segredo compartilhado.

import { timingSafeEqual } from 'node:crypto';
import { createServer, type IncomingMessage, type Server } from 'node:http';

import type { Sessoes } from './sessoes.ts';

const CABECALHO_DO_SEGREDO = 'x-lancheiro-segredo';

function confere(recebido: string | string[] | undefined, segredo: string): boolean {
    if (typeof recebido !== 'string') return false;
    const a = Buffer.from(recebido);
    const b = Buffer.from(segredo);
    return a.length === b.length && timingSafeEqual(a, b);
}

async function corpo(request: IncomingMessage): Promise<Record<string, unknown>> {
    const partes: Buffer[] = [];
    let tamanho = 0;
    for await (const parte of request) {
        tamanho += (parte as Buffer).length;
        if (tamanho > 64 * 1024) throw new Error('corpo grande demais');
        partes.push(parte as Buffer);
    }
    const texto = Buffer.concat(partes).toString('utf8');
    return texto ? (JSON.parse(texto) as Record<string, unknown>) : {};
}

const textoObrigatorio = (dados: Record<string, unknown>, campo: string) => {
    const valor = dados[campo];
    return typeof valor === 'string' && valor.trim() !== '' ? valor : null;
};

export function servidor(sessoes: Sessoes, segredo: string): Server {
    if (segredo.length < 16) throw new Error('o segredo compartilhado precisa de 16 caracteres ou mais');
    return createServer(async (request, response) => {
        const responder = (status: number, dados: unknown) => {
            response.writeHead(status, { 'content-type': 'application/json' });
            response.end(JSON.stringify(dados));
        };
        if (!confere(request.headers[CABECALHO_DO_SEGREDO], segredo)) return responder(401, { erro: 'segredo' });
        const rota = /^\/lojas\/([\w-]{1,64})\/(sessao|estado|mensagem)$/.exec(request.url ?? '');
        if (!rota) return responder(404, { erro: 'rota' });
        const [, loja, recurso] = rota;
        try {
            if (recurso === 'sessao' && request.method === 'POST') {
                const dados = await corpo(request);
                const webhook = textoObrigatorio(dados, 'webhook');
                const segredoDaLoja = textoObrigatorio(dados, 'segredo');
                if (!webhook || !segredoDaLoja) return responder(422, { erro: 'webhook e segredo' });
                return responder(200, await sessoes.abrir(loja, webhook, segredoDaLoja));
            }
            if (recurso === 'sessao' && request.method === 'DELETE') {
                await sessoes.encerrar(loja);
                return responder(200, { estado: 'desconectado' });
            }
            if (recurso === 'estado' && request.method === 'GET') return responder(200, sessoes.estado(loja));
            if (recurso === 'mensagem' && request.method === 'POST') {
                const dados = await corpo(request);
                const numero = textoObrigatorio(dados, 'telefone');
                const conteudo = textoObrigatorio(dados, 'texto');
                if (!numero || !conteudo) return responder(422, { erro: 'telefone e texto' });
                return (await sessoes.enviar(loja, numero, conteudo))
                    ? responder(200, { enviada: true })
                    : responder(409, { erro: 'desconectado' });
            }
            return responder(405, { erro: 'método' });
        } catch (erro) {
            return responder(400, { erro: String(erro) });
        }
    });
}
