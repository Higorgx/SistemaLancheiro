import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import { wgslVitePlugin } from '@vgpu/wgsl/loader-vite';
import react from '@vitejs/plugin-react';
import { VitePWA } from 'vite-plugin-pwa';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**'],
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
            injectRegister: false,
            registerType: 'prompt',
            // Laravel builds into public/build, but the worker must live at the site root to control "/".
            outDir: 'public',
            integration: {
                // The web manifest is emitted into public/build with the Vite assets, not next to sw.js.
                beforeBuildServiceWorker: (options) => {
                    options.workbox.additionalManifestEntries = options.workbox.additionalManifestEntries?.map((entry) =>
                        typeof entry !== 'string' && entry.url === options.manifestFilename
                            ? { ...entry, url: `/build/${options.manifestFilename}` }
                            : entry,
                    );
                },
            },
            manifest: {
                name: 'Sistema Lancheiro',
                short_name: 'Lancheiro',
                description: 'Operacao de PDV e retaguarda para lanchonete.',
                theme_color: '#f53003',
                background_color: '#ffffff',
                display: 'standalone',
                start_url: '/',
                scope: '/',
                icons: [
                    {
                        src: '/favicon.ico',
                        sizes: '64x64 32x32 24x24 16x16',
                        type: 'image/x-icon',
                    },
                ],
            },
            workbox: {
                // Single file: no workbox-*.js next to sw.js to copy or clean up.
                inlineWorkboxRuntime: true,
                globDirectory: 'public',
                globPatterns: ['build/assets/**/*.{js,css,svg,webp,woff2}', 'favicon.ico'],
                modifyURLPrefix: { '': '/' },
                // The default 'index.html' is not precached here, so Workbox throws while
                // registering routes and every runtime route below is silently lost.
                navigateFallback: null,
                // Updates wait for the page to send SKIP_WAITING (RNF-16); the first install
                // has no waiting phase, and clientsClaim makes it control the open page.
                skipWaiting: false,
                clientsClaim: true,
                runtimeCaching: [
                    {
                        // Full page loads: HTML rendered by the backend. Same URL as Inertia JSON,
                        // so it gets its own cache and only text/html responses are stored.
                        urlPattern: ({ request }) => request.mode === 'navigate',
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
                            expiration: { maxEntries: 20 },
                        },
                    },
                    {
                        // Inertia visits (JSON) are never cached: a stale page object would carry an old
                        // asset version and old props. The PDV does not navigate (arquitetura 8.2).
                        urlPattern: ({ request }) => request.headers.get('x-inertia') === 'true',
                        handler: 'NetworkOnly',
                    },
                ],
            },
        }),
        tailwindcss(),
        wgslVitePlugin(),
    ]),
    server: {
        host: 'localhost',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
