import { defineConfig } from '@playwright/test';

// Mesma porta de scripts/servidor-e2e.sh.
const base = 'http://127.0.0.1:8100';

export default defineConfig({
    testDir: 'e2e',
    fullyParallel: false,
    workers: 1,
    retries: 0,
    reporter: [['list']],
    use: {
        baseURL: base,
        // Chrome instalado na máquina; o Chromium baixado pelo Playwright não é necessário (D-14).
        channel: 'chrome',
        trace: 'retain-on-failure',
    },
    webServer: {
        command: 'scripts/servidor-e2e.sh',
        url: `${base}/up`,
        reuseExistingServer: false,
        timeout: 600_000,
        stdout: 'ignore',
        stderr: 'pipe',
    },
});
