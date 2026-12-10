// Serviço de WhatsApp com a conexão do Baileys simulada (H95 CA1 a CA5).

import assert from 'node:assert/strict';
import { createHmac, randomBytes } from 'node:crypto';
import { EventEmitter } from 'node:events';
import { mkdtemp, readFile, readdir, writeFile } from 'node:fs/promises';
import { createServer, type Server } from 'node:http';
import type { AddressInfo } from 'node:net';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, beforeEach, test } from 'node:test';

import { DisconnectReason } from 'baileys';
import type { AuthenticationState } from 'baileys';

import { Cofre } from '../src/cofre.ts';
import { servidor } from '../src/servidor.ts';
import { espera, Sessoes, type Conexao } from '../src/sessoes.ts';

const SEGREDO = 'segredo-compartilhado-de-teste';
const SEGREDO_DA_LOJA = 'segredo-da-loja';

class ConexaoSimulada extends EventEmitter {
    enviadas: [string, string][] = [];
    saiu = false;
    readonly state: AuthenticationState;
    constructor(state: AuthenticationState) {
        super();
        this.state = state;
    }
    get ev() {
        return this as unknown as Conexao['ev'];
    }
    async sendMessage(jid: string, conteudo: { text: string }) {
        this.enviadas.push([jid, conteudo.text]);
        return {};
    }
    async logout() {
        this.saiu = true;
    }
    end() {}
}

let pasta: string;
let cofre: Cofre;
let conexoes: ConexaoSimulada[];
let agendadas: [() => void, number][];
let sessoes: Sessoes;
let api: Server;
let base: string;
let webhook: Server;
let recebidos: { corpo: string; assinatura: string }[];
let enderecoDoWebhook: string;
/** Quantas chamadas seguintes o webhook simulado recusa com 429. */
let recusarProximos = 0;

const novasSessoes = () =>
    new Sessoes(
        cofre,
        (state) => {
            const conexao = new ConexaoSimulada(state);
            conexoes.push(conexao);
            // Como o Baileys: o QR Code ou a abertura chegam depois que a conexão começa.
            setTimeout(
                () => conexao.emit('connection.update', state.creds.me ? { connection: 'open' } : { qr: 'QR-1' }),
                5,
            );
            return conexao as unknown as Conexao;
        },
        (funcao, ms) => void agendadas.push([funcao, ms]),
    );

const chamar = (caminho: string, opcoes: RequestInit = {}, segredo: string | null = SEGREDO) =>
    fetch(`${base}${caminho}`, {
        ...opcoes,
        headers: { 'content-type': 'application/json', ...(segredo ? { 'x-lancheiro-segredo': segredo } : {}) },
    });

const abrir = () =>
    chamar('/lojas/7/sessao', {
        method: 'POST',
        body: JSON.stringify({ webhook: enderecoDoWebhook, segredo: SEGREDO_DA_LOJA }),
    });

/** Espera o webhook receber um corpo com `tipo` e devolve o primeiro deles. */
const esperarWebhook = async (tipo: string, estado?: string) => {
    const procura = () =>
        recebidos.find(({ corpo }) => {
            const dados = JSON.parse(corpo) as Record<string, string>;
            return dados.tipo === tipo && (estado === undefined || dados.estado === estado);
        });
    for (let vez = 0; vez < 100 && !procura(); vez++) await new Promise((pronto) => setTimeout(pronto, 10));
    const achado = procura();
    assert.ok(achado, `webhook ${tipo} ${estado ?? ''} não chegou`);
    return achado;
};

before(async () => {
    webhook = createServer(async (request, response) => {
        let corpo = '';
        for await (const parte of request) corpo += parte;
        if (recusarProximos > 0) {
            recusarProximos--;
            response.statusCode = 429;
            response.end('devagar');
            return;
        }
        recebidos.push({ corpo, assinatura: String(request.headers['x-lancheiro-assinatura']) });
        response.end('ok');
    }).listen(0, '127.0.0.1');
    await new Promise((pronto) => webhook.once('listening', pronto));
    enderecoDoWebhook = `http://127.0.0.1:${(webhook.address() as AddressInfo).port}/webhooks/whatsapp/loja`;
});

after(() => {
    webhook.closeAllConnections();
    webhook.close();
    api.closeAllConnections();
    api.close();
});

beforeEach(async () => {
    api?.closeAllConnections();
    api?.close();
    pasta = await mkdtemp(join(tmpdir(), 'whatsapp-'));
    cofre = new Cofre(pasta, randomBytes(32));
    conexoes = [];
    agendadas = [];
    recebidos = [];
    recusarProximos = 0;
    sessoes = novasSessoes();
    api = servidor(sessoes, SEGREDO).listen(0, '127.0.0.1');
    await new Promise((pronto) => api.once('listening', pronto));
    base = `http://127.0.0.1:${(api.address() as AddressInfo).port}`;
});

void test('recusa chamada sem o segredo compartilhado (CA2)', async () => {
    assert.equal((await chamar('/lojas/7/estado', {}, null)).status, 401);
    assert.equal((await chamar('/lojas/7/estado', {}, 'segredo-errado-de-teste-xx')).status, 401);
    assert.throws(() => servidor(sessoes, 'curto'));
});

void test('abre a sessão com QR Code, informa o estado e encerra (CA1)', async () => {
    const aberta = await abrir();
    assert.deepEqual(await aberta.json(), { estado: 'qrcode', qr: 'QR-1' });
    conexoes[0].emit('connection.update', { connection: 'open' });
    assert.deepEqual(await (await chamar('/lojas/7/estado')).json(), { estado: 'conectado', qr: null });

    assert.equal((await chamar('/lojas/7/sessao', { method: 'DELETE' })).status, 200);
    assert.ok(conexoes[0].saiu);
    assert.deepEqual(await (await chamar('/lojas/7/estado')).json(), { estado: 'desconectado', qr: null });
    assert.deepEqual(await readdir(pasta), []);
});

void test('envia uma mensagem a um número e não tem envio em lote (CA1)', async () => {
    await abrir();
    const corpo = JSON.stringify({ telefone: '+55 51 98765-4321', texto: 'Seu pedido saiu.' });
    assert.equal((await chamar('/lojas/7/mensagem', { method: 'POST', body: corpo })).status, 409);
    conexoes[0].emit('connection.update', { connection: 'open' });
    assert.equal((await chamar('/lojas/7/mensagem', { method: 'POST', body: corpo })).status, 200);
    assert.deepEqual(conexoes[0].enviadas, [['5551987654321@s.whatsapp.net', 'Seu pedido saiu.']]);
    assert.equal((await chamar('/lojas/7/mensagens', { method: 'POST', body: corpo })).status, 404);
});

void test('sessão fica cifrada no disco e o reinício reabre sem QR Code (CA3)', async () => {
    await abrir();
    conexoes[0].state.creds.me = { id: '5551999990000:1@s.whatsapp.net' };
    conexoes[0].emit('creds.update');
    conexoes[0].emit('connection.update', { connection: 'open' });
    await new Promise((pronto) => setTimeout(pronto, 20));
    const [arquivo] = await readdir(pasta);
    const bruto = (await readFile(join(pasta, arquivo))).toString('latin1');
    for (const claro of ['noiseKey', 'registrationId', '5551999990000', 'webhooks', SEGREDO_DA_LOJA]) {
        assert.ok(!bruto.includes(claro), `${claro} em texto puro`);
    }

    const reiniciado = novasSessoes();
    await reiniciado.retomar();
    await new Promise((pronto) => setTimeout(pronto, 20));
    assert.equal(conexoes[1].state.creds.registrationId, conexoes[0].state.creds.registrationId);
    assert.deepEqual(reiniciado.estado('7'), { estado: 'conectado', qr: null });
});

void test('reconecta com espera crescente e avisa quando o WhatsApp encerra (CA4)', async () => {
    await abrir();
    const caiu = {
        lastDisconnect: { error: Object.assign(new Error('caiu'), { output: { statusCode: 428 } }), date: new Date() },
    };
    conexoes[0].emit('connection.update', { connection: 'close', ...caiu });
    assert.equal(sessoes.estado('7').estado, 'reconectando');
    assert.equal(agendadas[0][1], 1_000);
    agendadas[0][0]();
    await new Promise((pronto) => setTimeout(pronto, 20));
    conexoes[1].emit('connection.update', { connection: 'close', ...caiu });
    assert.equal(agendadas[1][1], 2_000);
    assert.equal(espera(10), 60_000);

    agendadas[1][0]();
    await new Promise((pronto) => setTimeout(pronto, 20));
    const saiu = { output: { statusCode: DisconnectReason.loggedOut } };
    conexoes[2].emit('connection.update', {
        connection: 'close',
        lastDisconnect: { error: Object.assign(new Error('saiu'), saiu), date: new Date() },
    });
    const reconectando = await esperarWebhook('estado', 'reconectando');
    const encerrada = await esperarWebhook('estado', 'desconectado');
    assert.equal(sessoes.estado('7').estado, 'desconectado');
    assert.ok(recebidos.indexOf(reconectando) < recebidos.indexOf(encerrada));
    assert.equal(encerrada.assinatura, createHmac('sha256', SEGREDO_DA_LOJA).update(encerrada.corpo).digest('hex'));
    assert.deepEqual(await readdir(pasta), []);
});

void test('repassa a mensagem recebida ao webhook da loja, assinada (CA5)', async () => {
    await abrir();
    const mensagem = (remoteJid: string, fromMe = false, id = 'ABC1') => ({
        key: { remoteJid, fromMe, id },
        pushName: 'Ana Paula',
        message: { conversation: 'Quero um X-Salada' },
    });
    conexoes[0].emit('messages.upsert', {
        type: 'notify',
        messages: [
            mensagem('5551987654321@s.whatsapp.net'),
            mensagem('5551987654321@s.whatsapp.net', true, 'ABC2'),
            mensagem('123456@g.us', false, 'ABC3'),
        ],
    });
    const recebida = await esperarWebhook('mensagem');
    assert.deepEqual(JSON.parse(recebida.corpo), {
        tipo: 'mensagem',
        id: 'ABC1',
        telefone: '5551987654321',
        texto: 'Quero um X-Salada',
        nome: 'Ana Paula',
    });
    assert.equal(recebida.assinatura, createHmac('sha256', SEGREDO_DA_LOJA).update(recebida.corpo).digest('hex'));
    assert.equal(recebidos.filter(({ corpo }) => JSON.parse(corpo).tipo === 'mensagem').length, 1);
});

void test('webhook que responde 429 recebe de novo, sem perder a mensagem', async () => {
    await abrir();
    recusarProximos = 1;
    conexoes[0].emit('messages.upsert', {
        type: 'notify',
        messages: [
            {
                key: { remoteJid: '5551987654321@s.whatsapp.net', fromMe: false, id: 'R1' },
                message: { conversation: 'Oi' },
            },
        ],
    });
    for (let vez = 0; vez < 300 && !recebidos.some(({ corpo }) => corpo.includes('"R1"')); vez++) {
        await new Promise((pronto) => setTimeout(pronto, 10));
    }
    assert.equal(recebidos.filter(({ corpo }) => corpo.includes('"R1"')).length, 1);
    assert.equal(recusarProximos, 0);
});

void test('sessão corrompida no disco não impede as outras de reabrir', async () => {
    await abrir();
    conexoes[0].state.creds.me = { id: '5551999990000:1@s.whatsapp.net' };
    conexoes[0].emit('creds.update');
    await new Promise((pronto) => setTimeout(pronto, 20));
    await writeFile(join(pasta, '0-quebrada.sessao'), randomBytes(64));
    const reiniciado = novasSessoes();
    await reiniciado.retomar();
    await new Promise((pronto) => setTimeout(pronto, 20));
    assert.deepEqual(reiniciado.estado('7'), { estado: 'conectado', qr: null });
    assert.equal(reiniciado.estado('0-quebrada').estado, 'desconectado');
});

void test('gravações simultâneas da mesma sessão não derrubam o serviço e guardam a última', async () => {
    const gravacoes = Array.from({ length: 20 }, (_, i) =>
        cofre.gravar('9', { webhook: 'http://127.0.0.1/w', segredo: `s${i}` }),
    );
    await Promise.all(gravacoes);
    assert.equal((await cofre.ler('9'))?.segredo, 's19');
});
