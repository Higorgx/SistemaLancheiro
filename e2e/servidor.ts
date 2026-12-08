import { spawn, type ChildProcess } from 'node:child_process';

import { test } from './base';

/**
 * Servidor próprio para testes que precisam desligar o servidor; usa o banco do processo do
 * Playwright que roda o teste (scripts/servidor-e2e.sh), numa porta só dele.
 */
export const basePropria = () => `http://127.0.0.1:${8200 + test.info().parallelIndex}`;

async function responde(base: string): Promise<boolean> {
    try {
        return (await fetch(`${base}/up`)).ok;
    } catch {
        return false;
    }
}

async function esperar(condicao: () => Promise<boolean>, prazo: number) {
    const fim = Date.now() + prazo;
    while (Date.now() < fim) {
        if (await condicao()) return;
        await new Promise((resolver) => setTimeout(resolver, 100));
    }
    throw new Error('o servidor de teste não mudou de estado no prazo');
}

export async function ligar(variaveis: Record<string, string> = {}): Promise<ChildProcess> {
    const base = basePropria();
    if (await responde(base)) throw new Error(`${base} já responde: pare o servidor antes do teste`);
    const servidor = spawn('scripts/servidor-e2e.sh', [], {
        env: {
            ...process.env,
            E2E_PORTA: new URL(base).port,
            E2E_BANCO: `lancheiro_e2e_${test.info().parallelIndex}`,
            E2E_SEM_MIGRAR: '1',
            ...variaveis,
        },
        stdio: 'ignore',
    });
    await esperar(() => responde(base), 120_000);
    return servidor;
}

export async function desligar(servidor: ChildProcess) {
    const base = basePropria();
    servidor.kill('SIGTERM');
    await esperar(async () => !(await responde(base)), 15_000);
}
