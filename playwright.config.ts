import { defineConfig } from '@playwright/test';

// Um processo do Playwright por servidor, cada um com o próprio banco (scripts/servidor-e2e.sh e
// e2e/base.ts). E2E_PROCESSOS muda a quantidade.
const processos = Number(process.env.E2E_PROCESSOS ?? 6);

export default defineConfig({
    testDir: 'e2e',
    // Os testes de um arquivo rodam em ordem, no mesmo processo; os arquivos se dividem entre os processos.
    fullyParallel: false,
    workers: processos,
    retries: 0,
    reporter: [['list'], ['json', { outputFile: 'test-results/tempos.json' }]],
    use: {
        // Chrome instalado na máquina; o Chromium baixado pelo Playwright não é necessário (D-14).
        channel: 'chrome',
        trace: 'retain-on-failure',
    },
    webServer: {
        command: 'scripts/servidor-e2e.sh',
        env: { E2E_SERVIDORES: String(processos) },
        url: 'http://127.0.0.1:8100/up',
        reuseExistingServer: false,
        timeout: 600_000,
        stdout: 'ignore',
        stderr: 'pipe',
    },
});
