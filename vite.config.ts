import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { VitePWA } from 'vite-plugin-pwa';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
    lint: {
        ignorePatterns: [
            'public/**',
            'bootstrap/ssr/**',
            'storage/**',
            'target/**',
            'laravel-rust-prova/**',
            'dashboard/**',
            'docs/**',
            '.github/**',
            '.vscode/**',
            '.claude/**',
            '.agents/**',
            '.cursor/**',
            '.windsurf/**',
            '.opencode/**',
            '.clinerules/**',
            'skills-lock.json',
        ],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: [
            '**/*.md',
            'resources/views/**',
            'public/**',
            'laravel-rust-prova/**',
            'dashboard/**',
            'docs/**',
            '.github/**',
            '.vscode/**',
            '.claude/**',
            '.agents/**',
            '.cursor/**',
            '.windsurf/**',
            '.opencode/**',
            '.clinerules/**',
            'skills-lock.json',
        ],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.tsx',
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        inertia(),
        react(),
        VitePWA({
            // Registro feito por resources/js/pwa.ts, que adia a troca de versão (RNF-16).
            injectRegister: false,
            registerType: 'prompt',
            // O build do Laravel vai para public/build; o worker precisa ficar na raiz para controlar "/".
            outDir: 'public',
            integration: {
                // O manifesto web sai em public/build junto com os assets, não ao lado do sw.js.
                beforeBuildServiceWorker: (opcoes) => {
                    opcoes.workbox.additionalManifestEntries = opcoes.workbox.additionalManifestEntries?.map(
                        (entrada) =>
                            typeof entrada !== 'string' && entrada.url === opcoes.manifestFilename
                                ? { ...entrada, url: `/build/${opcoes.manifestFilename}` }
                                : entrada,
                    );
                },
            },
            manifest: {
                name: 'Lancheiro',
                short_name: 'Lancheiro',
                description: 'PDV e retaguarda da lanchonete.',
                lang: 'pt-BR',
                // Cores de docs/design.md: chapa (trilho) e balcão (fundo).
                theme_color: '#16202a',
                background_color: '#eef1f4',
                display: 'standalone',
                start_url: '/pdv',
                scope: '/',
                icons: [
                    { src: '/icone.svg', sizes: 'any', type: 'image/svg+xml', purpose: 'any' },
                    { src: '/favicon.ico', sizes: '64x64 32x32 24x24 16x16', type: 'image/x-icon' },
                ],
            },
            workbox: {
                // Um arquivo só, sem workbox-*.js solto ao lado do sw.js.
                inlineWorkboxRuntime: true,
                globDirectory: 'public',
                globPatterns: ['build/assets/**/*.{js,css,svg,webp,woff2}', 'favicon.ico', 'icone.svg'],
                modifyURLPrefix: { '': '/' },
                // Sem isto o Workbox procura index.html no precache, falha ao registrar as rotas
                // e perde todo o runtimeCaching sem avisar.
                navigateFallback: null,
                // Versão nova espera a página mandar SKIP_WAITING; a primeira instalação assume a página.
                skipWaiting: false,
                clientsClaim: true,
                runtimeCaching: [
                    {
                        // Só o PDV abre sem rede (D-07). As outras telas falham em vez de mostrar HTML antigo.
                        urlPattern: ({ request, url }) => request.mode === 'navigate' && url.pathname === '/pdv',
                        handler: 'NetworkFirst',
                        options: {
                            cacheName: 'paginas-html',
                            networkTimeoutSeconds: 3,
                            plugins: [
                                {
                                    cacheWillUpdate: async ({ response }) =>
                                        response.status === 200 &&
                                        (response.headers.get('content-type') ?? '').startsWith('text/html')
                                            ? response
                                            : null,
                                },
                            ],
                            expiration: { maxEntries: 5 },
                        },
                    },
                    {
                        // Visita Inertia (JSON) nunca vem do cache: traria versão e props antigas.
                        urlPattern: ({ request }) => request.headers.get('x-inertia') === 'true',
                        handler: 'NetworkOnly',
                    },
                ],
            },
        }),
        tailwindcss(),
    ]),
    server: {
        host: 'localhost',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
