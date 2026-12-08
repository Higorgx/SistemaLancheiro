import { spawn, type ChildProcess } from 'node:child_process';

/** Servidor próprio para testes que precisam desligar o servidor; usa o banco do servidor principal. */
export const BASE_PROPRIA = 'http://127.0.0.1:8101';

async function responde(): Promise<boolean> {
    try {
        return (await fetch(`${BASE_PROPRIA}/up`)).ok;
    } catch {
        return false;
    }
}

async function esperar(condicao: () => Promise<boolean>, prazo: number) {
    const fim = Date.now() + prazo;
    while (Date.now() < fim) {
        if (await condicao()) return;
        await new Promise((resolver) => setTimeout(resolver, 200));
    }
    throw new Error('o servidor de teste não mudou de estado no prazo');
}

export async function ligar(): Promise<ChildProcess> {
    if (await responde()) throw new Error(`${BASE_PROPRIA} já responde: pare o servidor antes do teste`);
    const servidor = spawn('scripts/servidor-e2e.sh', [], {
        env: { ...process.env, E2E_PORTA: '8101', E2E_SEM_MIGRAR: '1' },
        stdio: 'ignore',
    });
    await esperar(responde, 120_000);
    return servidor;
}

export async function desligar(servidor: ChildProcess) {
    servidor.kill('SIGTERM');
    await esperar(async () => !(await responde()), 15_000);
}
