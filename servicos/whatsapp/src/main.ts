// Serviço de WhatsApp por QR Code (D-17). Escuta só em 127.0.0.1.
//   WHATSAPP_SERVICO_SEGREDO  segredo compartilhado com o backend (16+ caracteres)
//   WHATSAPP_SERVICO_CHAVE    chave do cofre das sessões, 32 bytes em hexadecimal
//   WHATSAPP_SERVICO_PORTA    porta local (padrão 3456)
//   WHATSAPP_SERVICO_PASTA    pasta das sessões cifradas (padrão ./sessoes)

import { makeWASocket } from 'baileys';

import { Cofre } from './cofre.ts';
import { servidor } from './servidor.ts';
import { Sessoes } from './sessoes.ts';

const exigir = (nome: string) => {
    const valor = process.env[nome];
    if (!valor) throw new Error(`defina ${nome}`);
    return valor;
};

const cofre = new Cofre(
    process.env.WHATSAPP_SERVICO_PASTA ?? 'sessoes',
    Buffer.from(exigir('WHATSAPP_SERVICO_CHAVE'), 'hex'),
);
const sessoes = new Sessoes(cofre, (auth) => makeWASocket({ auth, browser: ['Lancheiro', 'Chrome', '1.0'] }));
await sessoes.retomar();
const porta = Number(process.env.WHATSAPP_SERVICO_PORTA ?? 3456);
servidor(sessoes, exigir('WHATSAPP_SERVICO_SEGREDO')).listen(porta, '127.0.0.1', () =>
    console.log(`serviço de WhatsApp em 127.0.0.1:${porta}`),
);
