// Base de todos os testes de navegador (docs/relatorios/tempo-da-suite.md):
// - cada processo do Playwright fala com o próprio servidor, sobre o próprio banco, copiado do banco
//   migrado uma vez (scripts/servidor-e2e.sh); nada é compartilhado entre processos;
// - animações e transições desligadas, menos nos testes que conferem movimento
//   (`test.use({ animacoes: true })`).

import { test as base } from '@playwright/test';

export { expect, type Page } from '@playwright/test';

/** Porta do servidor do processo `indice` do Playwright. */
export const portaDoServidor = (indice: number) => 8100 + indice;

const SEM_ANIMACAO = `*, *::before, *::after {
    animation-duration: 0s !important;
    animation-delay: 0s !important;
    transition-duration: 0s !important;
    transition-delay: 0s !important;
    scroll-behavior: auto !important;
}`;

export const test = base.extend<{ animacoes: boolean }>({
    animacoes: [false, { option: true }],
    // O Playwright exige a desestruturação, mesmo sem usar outro fixture.
    // eslint-disable-next-line no-empty-pattern
    baseURL: async ({}, use, info) => {
        await use(`http://127.0.0.1:${portaDoServidor(info.parallelIndex)}`);
    },
    reducedMotion: async ({ animacoes }, use) => {
        await use(animacoes ? null : 'reduce');
    },
    context: async ({ context, animacoes }, use) => {
        if (!animacoes) {
            await context.addInitScript((css) => {
                const aplicar = () => {
                    const estilo = document.createElement('style');
                    estilo.textContent = css;
                    document.documentElement.append(estilo);
                };
                if (document.documentElement) aplicar();
                else document.addEventListener('readystatechange', aplicar, { once: true });
            }, SEM_ANIMACAO);
        }
        await use(context);
    },
});
