# Prova — service worker e PDV sem internet (D-07)

Data: 2026-12-07
Projeto de prova: `laravel-rust-prova/` (fora do Git)
Stack: Laravel for Rust 0.2.0, `@inertiajs/react` 3.8.0, `vite-plugin-pwa` 2.0.0 (Workbox), Vite Plus 8.3.
Navegador do teste: Brave (snap, Chromium) em modo headless, controlado por `playwright-core` 1.65.2.

**Resultado:** funciona com esta stack. A página `/` recarrega com o servidor desligado depois de um primeiro acesso online, em 3 de 3 execuções. O recarregamento por mudança de versão pode ser adiado enquanto há vendas pendentes, também em 3 de 3 execuções.

## 1. Estado encontrado

### Geração

- `vite-plugin-pwa` (já em `devDependencies`) gerava `public/build/sw.js` e `public/build/workbox-<hash>.js` no build.
- O script `pwa:root-sw` copiava `sw.js`, `workbox-*.js` e `manifest.webmanifest` de `public/build/` para `public/`. A cópia acumulava arquivos velhos: `public/workbox-12bd46aa.js` sobrava de um build anterior.
- A configuração tinha `runtimeCaching` para navegação (`pages-html-cache`) e para `X-Inertia` (`inertia-json-cache`), com `skipWaiting` e `clientsClaim`.

### Registro

- `resources/js/app.tsx` removia registros antigos com escopo `/build/` e registrava `/sw.js` com `scope: '/'`.

### Servimento

- O servidor do framework serve a pasta `public/` na raiz por `tower_http::ServeDir`, como reserva depois das rotas (`laravel-rust-http-0.2.0/src/routing/table.rs`, linhas 773-787). Portanto `/sw.js` responde `200` com `content-type: text/javascript`.
- Esse servidor de arquivos estáticos não permite cabeçalho de resposta por arquivo. Para enviar `Service-Worker-Allowed: /`, seria preciso uma rota Rust que leia o arquivo. Isso não foi necessário: com o arquivo na raiz, o escopo `/` já é permitido.

### Sintoma reproduzido antes da correção

Saída bruta do teste, com o estado encontrado:

```text
[2026-12-07T22:02:14.484Z] servidor ligado http://localhost:8000
[2026-12-07T22:02:16.302Z] 1. pagina aberta online controller=false
[2026-12-07T22:02:16.494Z] 2. service worker ativo {"scope":"http://localhost:8000/","state":"activating","script":"http://localhost:8000/sw.js"}
[2026-12-07T22:02:16.555Z] 3. recarregado online controller=http://localhost:8000/sw.js
[2026-12-07T22:02:16.571Z] 4. caches {"workbox-precache-v2-http://localhost:8000/":["/build/assets/terrain-DiIBo-cw.js","/build/assets/rolldown-runtime-WkwZ5CU-.js","/build/assets/jsx-runtime-BZi9cxqW.js","/build/assets/app-BZo6x26X.js","/build/assets/Welcome-BQL997W7.js","/build/assets/Error-CNqFv-Dn.js","/manifest.webmanifest"]}
[2026-12-07T22:02:16.574Z] 5. servidor desligado ping=false
[2026-12-07T22:02:16.583Z] FALHA page.reload: net::ERR_CONNECTION_REFUSED
[2026-12-07T22:02:17.111Z] RESULTADO: FALHOU
```

O registro e o escopo já estavam certos: o service worker controlava `/`. Mesmo assim, o cache `pages-html-cache` nunca era criado.

## 2. Causa

O `vite-plugin-pwa` define `workbox.navigateFallback = 'index.html'` por padrão. O `sw.js` gerado continha:

```js
e.precacheAndRoute([...]),
e.cleanupOutdatedCaches(),
e.registerRoute(new e.NavigationRoute(e.createHandlerBoundToURL("index.html"), {denylist:[/./]})),
e.registerRoute(({request:e}) => "navigate" === e.mode, new e.NetworkFirst({cacheName:"pages-html-cache", ...})),
```

O projeto não tem `index.html`: o HTML vem do backend. `createHandlerBoundToURL("index.html")` lança `WorkboxError('non-precached-url')` quando a URL não está no precache. A configuração anterior até tinha `navigateFallbackDenylist: [/./]`, mas o handler é criado antes, e o erro ocorre mesmo assim.

O erro não aparece porque o código do `sw.js` roda dentro do callback de `define(...)`, que é resolvido por uma Promise. A exceção vira uma Promise rejeitada, não um erro de avaliação do script. Por isso:

- o que vem antes da linha executa: `skipWaiting`, `clientsClaim` e o precache. O service worker instala, ativa e controla a página;
- o que vem depois nunca executa: as duas rotas de `runtimeCaching`. Sem rota para navegação, o pedido de `/` vai direto à rede e falha com o servidor desligado.

Isso explica tudo o que foi observado: controlador presente, só `workbox-precache-*` criado, e falha na rede sem passar pelo cache.

## 3. Configuração que funcionou

Arquivos alterados em `laravel-rust-prova/`:

| Arquivo | Mudança |
|---|---|
| `vite.config.ts` | `navigateFallback: null`, `sw.js` gerado direto em `public/`, runtime Workbox embutido, cache de navegação só para HTML, visitas Inertia sem cache, `skipWaiting: false` |
| `package.json` | Removido o script `pwa:root-sw` (cópia manual) |
| `resources/js/pwa.ts` | Novo: registro do service worker e adiamento da atualização |
| `resources/js/app.tsx` | Chama `setupPwa()`; expõe `window.lancheiroPwa` só para o teste |
| `.gitignore` | `/public/sw.js` e `/public/manifest.webmanifest` |
| `e2e/offline-sw.test.cjs`, `e2e/version-update.test.cjs` | Testes com navegador |
| `public/sw.js`, `public/workbox-*.js`, `public/manifest.webmanifest` | Cópias antigas apagadas; `sw.js` agora é gerado pelo build |

### `vite.config.ts` (trecho do plugin)

```ts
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
    manifest: { /* sem mudança: nome, cores, start_url '/', scope '/', ícone */ },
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
```

### Respostas às hipóteses

1. **Registro e escopo.** Já estavam certos. A correção troca a cópia manual por `outDir: 'public'`, que gera `public/sw.js` direto no build, servido na raiz pelo `ServeDir`. `inlineWorkboxRuntime` elimina os arquivos `workbox-*.js` soltos. O caminho com `Service-Worker-Allowed: /` exigiria uma rota Rust só para servir `/build/sw.js`, e foi descartado por ser desnecessário.
2. **HTML vindo do backend.** Usar `NetworkFirst` para `request.mode === 'navigate'`, em cache próprio (`paginas-html`). A mesma URL `/` responde HTML (navegação) ou JSON (`X-Inertia: true`). A separação tem três camadas:
   - uma requisição de navegação nunca leva `X-Inertia`;
   - o plugin só guarda respostas `200` com `text/html`;
   - visitas Inertia são `NetworkOnly` e nunca entram em cache.

   O servidor também envia `Vary: X-Inertia`, que o Cache Storage respeita. A sugestão de cache separado para JSON foi trocada por "sem cache": JSON antigo traria versão e props antigas, e o PDV não navega (seção 8.2).
3. **Ciclo de vida.** `clientsClaim: true` faz a primeira instalação controlar a página já aberta. `skipWaiting` automático foi desligado de propósito. Na primeira instalação ele não é necessário, porque não há versão anterior e o service worker ativa direto. Numa atualização, ele trocaria o service worker no meio do turno, e `cleanupOutdatedCaches` apagaria os arquivos da versão antiga que a página aberta ainda pode carregar sob demanda. Isso contraria o RNF-16. O Workbox gera o listener `SKIP_WAITING`, e a página o envia só com a fila vazia. O teste recarrega uma vez online antes de desligar o servidor.
4. **Versão dos arquivos.** Ver seção 5.

## 4. Saída bruta dos testes

Comando, em `laravel-rust-prova/`, com o servidor parado (o teste sobe e derruba o binário `target/debug/laravel-rust-prova`):

```bash
. "$HOME/.cargo/env"; . "$HOME/.config/laravel-cli/env.sh"
npm run build
export PW_CORE=<pasta>/node_modules/playwright-core
for i in 1 2 3; do node e2e/offline-sw.test.cjs; done
for i in 1 2 3; do node e2e/version-update.test.cjs; done
```

```text
### offline-sw.test.cjs execucao 1
[2026-12-07T22:06:03.263Z] servidor ligado http://localhost:8000
[2026-12-07T22:06:04.258Z] 1. pagina aberta online controller=false
[2026-12-07T22:06:04.514Z] 2. service worker ativo {"scope":"http://localhost:8000/","state":"activated","script":"http://localhost:8000/sw.js"}
[2026-12-07T22:06:04.575Z] 3. recarregado online controller=http://localhost:8000/sw.js
[2026-12-07T22:06:04.601Z] 4. caches {"workbox-precache-v2-http://localhost:8000/":["/build/assets/terrain-DiIBo-cw.js","/build/assets/rolldown-runtime-WkwZ5CU-.js","/build/assets/jsx-runtime-BZi9cxqW.js","/build/assets/app-BGLU1MT9.js","/build/assets/Welcome-DHNgiav2.js","/build/assets/Error-CNqFv-Dn.js","/favicon.ico","/build/manifest.webmanifest"],"paginas-html":["/"]}
[2026-12-07T22:06:04.604Z] 5. servidor desligado ping=false
[2026-12-07T22:06:04.633Z] 6. recarregado offline status=200 fromServiceWorker=true url=http://localhost:8000/
[2026-12-07T22:06:04.644Z] 7. conteudo offline {"component":"Welcome","appChildren":1,"footerVisible":true}
[2026-12-07T22:06:04.938Z] RESULTADO: PASSOU
exit=0
### offline-sw.test.cjs execucao 2
[2026-12-07T22:06:05.677Z] servidor ligado http://localhost:8000
[2026-12-07T22:06:06.833Z] 1. pagina aberta online controller=false
[2026-12-07T22:06:07.044Z] 2. service worker ativo {"scope":"http://localhost:8000/","state":"activated","script":"http://localhost:8000/sw.js"}
[2026-12-07T22:06:07.105Z] 3. recarregado online controller=http://localhost:8000/sw.js
[2026-12-07T22:06:07.113Z] 4. caches {"workbox-precache-v2-http://localhost:8000/":["/build/assets/terrain-DiIBo-cw.js","/build/assets/rolldown-runtime-WkwZ5CU-.js","/build/assets/jsx-runtime-BZi9cxqW.js","/build/assets/app-BGLU1MT9.js","/build/assets/Welcome-DHNgiav2.js","/build/assets/Error-CNqFv-Dn.js","/favicon.ico","/build/manifest.webmanifest"],"paginas-html":["/"]}
[2026-12-07T22:06:07.119Z] 5. servidor desligado ping=false
[2026-12-07T22:06:07.156Z] 6. recarregado offline status=200 fromServiceWorker=true url=http://localhost:8000/
[2026-12-07T22:06:07.165Z] 7. conteudo offline {"component":"Welcome","appChildren":1,"footerVisible":true}
[2026-12-07T22:06:07.508Z] RESULTADO: PASSOU
exit=0
### offline-sw.test.cjs execucao 3
[2026-12-07T22:06:08.285Z] servidor ligado http://localhost:8000
[2026-12-07T22:06:09.334Z] 1. pagina aberta online controller=false
[2026-12-07T22:06:09.593Z] 2. service worker ativo {"scope":"http://localhost:8000/","state":"activated","script":"http://localhost:8000/sw.js"}
[2026-12-07T22:06:09.655Z] 3. recarregado online controller=http://localhost:8000/sw.js
[2026-12-07T22:06:09.669Z] 4. caches {"workbox-precache-v2-http://localhost:8000/":["/build/assets/terrain-DiIBo-cw.js","/build/assets/rolldown-runtime-WkwZ5CU-.js","/build/assets/jsx-runtime-BZi9cxqW.js","/build/assets/app-BGLU1MT9.js","/build/assets/Welcome-DHNgiav2.js","/build/assets/Error-CNqFv-Dn.js","/favicon.ico","/build/manifest.webmanifest"],"paginas-html":["/"]}
[2026-12-07T22:06:09.673Z] 5. servidor desligado ping=false
[2026-12-07T22:06:09.705Z] 6. recarregado offline status=200 fromServiceWorker=true url=http://localhost:8000/
[2026-12-07T22:06:09.718Z] 7. conteudo offline {"component":"Welcome","appChildren":1,"footerVisible":true}
[2026-12-07T22:06:10.117Z] RESULTADO: PASSOU
exit=0
### version-update.test.cjs execucao 1
[2026-12-07T22:06:12.214Z] 1. pagina controlada controller=true versao=ac359942f39031d4
[2026-12-07T22:06:12.222Z] 2. vendas pendentes simuladas hasPendingSales=true
[2026-12-07T22:06:12.438Z] 3. deploy simulado manifest.json alterado e servidor reiniciado
[2026-12-07T22:06:12.459Z] 4. visita Inertia status=409 x-inertia-location=http://localhost:8000/ x-inertia-version=2f454ac3de04bc3a
[2026-12-07T22:06:14.463Z] 5. depois de 2 s com vendas pendentes {"marcador":"pagina-antiga","updateAvailable":true}
[2026-12-07T22:06:14.465Z] 6. applyUpdate() com vendas pendentes aplicou=false
[2026-12-07T22:06:14.509Z] 7. applyUpdate() com fila vazia {"marcador":null,"versao":"2f454ac3de04bc3a"}
[2026-12-07T22:06:14.758Z] RESULTADO: PASSOU
exit=0
### version-update.test.cjs execucao 2
[2026-12-07T22:06:16.809Z] 1. pagina controlada controller=true versao=ac359942f39031d4
[2026-12-07T22:06:16.815Z] 2. vendas pendentes simuladas hasPendingSales=true
[2026-12-07T22:06:17.030Z] 3. deploy simulado manifest.json alterado e servidor reiniciado
[2026-12-07T22:06:17.045Z] 4. visita Inertia status=409 x-inertia-location=http://localhost:8000/ x-inertia-version=2f454ac3de04bc3a
[2026-12-07T22:06:19.049Z] 5. depois de 2 s com vendas pendentes {"marcador":"pagina-antiga","updateAvailable":true}
[2026-12-07T22:06:19.051Z] 6. applyUpdate() com vendas pendentes aplicou=false
[2026-12-07T22:06:19.107Z] 7. applyUpdate() com fila vazia {"marcador":null,"versao":"2f454ac3de04bc3a"}
[2026-12-07T22:06:19.363Z] RESULTADO: PASSOU
exit=0
### version-update.test.cjs execucao 3
[2026-12-07T22:06:21.453Z] 1. pagina controlada controller=true versao=ac359942f39031d4
[2026-12-07T22:06:21.460Z] 2. vendas pendentes simuladas hasPendingSales=true
[2026-12-07T22:06:21.675Z] 3. deploy simulado manifest.json alterado e servidor reiniciado
[2026-12-07T22:06:21.690Z] 4. visita Inertia status=409 x-inertia-location=http://localhost:8000/ x-inertia-version=2f454ac3de04bc3a
[2026-12-07T22:06:23.694Z] 5. depois de 2 s com vendas pendentes {"marcador":"pagina-antiga","updateAvailable":true}
[2026-12-07T22:06:23.696Z] 6. applyUpdate() com vendas pendentes aplicou=false
[2026-12-07T22:06:23.751Z] 7. applyUpdate() com fila vazia {"marcador":null,"versao":"2f454ac3de04bc3a"}
[2026-12-07T22:06:24.103Z] RESULTADO: PASSOU
exit=0
```

Leitura: no passo 4, `paginas-html` contém `/`. No passo 6, a resposta offline veio do service worker (`fromServiceWorker=true`). No passo 7, o componente React foi montado sem servidor.

## 5. Inertia e mudança de versão dos arquivos

### Como funciona nesta versão

- **Servidor** (`laravel-rust-http` 0.2.0, `inertia/mod.rs`): a versão padrão é um hash FNV-1a de `public/build/manifest.json` (`laravel-vite-rust::manifest_hash`). Em visita Inertia `GET` com `X-Inertia-Version` diferente, a resposta é `409 Conflict` com `X-Inertia-Location` e `X-Inertia-Version`. `POST` e outros métodos não são verificados. Uma carga completa (não Inertia) nunca recebe `409`.
- **Cliente** (`@inertiajs/core` 3.8.0, `locationVisit`): ao receber o `409`, dispara o evento cancelável `inertia:location` com `detail.versionChange`. Se ninguém cancelar, executa `window.location.reload()`.

### Como adiar

```ts
document.addEventListener('inertia:location', (event) => {
    const { versionChange } = (event as CustomEvent<{ versionChange: boolean }>).detail;
    if (versionChange && hasPendingSales()) {
        event.preventDefault();
        markUpdateAvailable(); // mostra "nova versão disponível"
    }
});
```

`applyUpdate()` (em `resources/js/pwa.ts`) recusa enquanto houver vendas pendentes. Com a fila vazia, ele ativa o service worker em espera (`SKIP_WAITING`) ou recarrega a página. O teste `version-update` prova esse caminho: `409` recebido, página mantida com vendas pendentes, recarregamento só depois de a fila esvaziar.

### Outro caminho de atualização: o próprio service worker

Um `sw.js` novo instala e fica em espera, porque `skipWaiting` é `false`. `pwa.ts` detecta isso (`updatefound` → `installed` com controlador) e marca a atualização como disponível. A troca só ocorre por `applyUpdate()`. Esse caminho **não foi coberto por teste automatizado** nesta prova. Ele depende do comportamento padrão do navegador e do Workbox.

### Observação para o PDV

Ele não faz visitas Inertia durante a venda (seção 8.2), então o `409` só aparece se o operador navegar. Com o servidor fora do ar, uma navegação recebe o HTML guardado, com a versão antiga, até a conexão voltar.

## 6. O que replicar no sistema real

1. Configuração do `VitePWA` da seção 3, com `navigateFallback: null`, `outDir: 'public'`, `inlineWorkboxRuntime: true`, `skipWaiting: false` e `clientsClaim: true`.
2. `.gitignore`: `/public/sw.js` e `/public/manifest.webmanifest`. Script `build` sem cópia manual.
3. `resources/js/pwa.ts` com registro em `/sw.js` e escopo `/`, listener de `inertia:location` e `applyUpdate()`. Ligar `setPendingSalesCheck` à fila real de eventos no IndexedDB. Uma venda aberta não confirmada também conta como pendente.
4. Não expor `window.lancheiroPwa` (nem `router`): é gancho só da prova.
5. Restringir o cache de navegação à rota do PDV (por exemplo, `url.pathname === '/pdv'`). Hoje ele vale para toda navegação, mas a D-07 limita o modo sem internet à estação de caixa. Outras telas devem falhar sem rede, não exibir HTML antigo.
6. O HTML guardado leva as props da última carga (`data-page`). O PDV deve ler catálogo e caixa do IndexedDB, não das props, para não exibir dados velhos como atuais.
7. Fontes externas (`fonts.bunny.net` no layout gerado) não carregam sem internet. Hospedar as fontes no build para entrarem no precache, que já aceita `woff2`.
8. Tela de aviso "nova versão disponível" ouvindo `pwa:update-available`, com o botão chamando `applyUpdate()`.
9. Testes `e2e/` no CI, ou equivalentes com `@playwright/test` como dependência de desenvolvimento.
10. Nenhuma mudança no servidor Rust foi necessária: o `ServeDir` de `public/` já serve `/sw.js` na raiz.

## 7. Dependências

- Nenhuma dependência nova no projeto. `vite-plugin-pwa` já estava em `devDependencies`.
- `playwright-core` 1.65.2 foi instalado **fora** do projeto, na pasta temporária da sessão, só para rodar os testes. Os testes recebem o caminho por `PW_CORE` e usam o Brave já instalado (`/snap/bin/brave`). O perfil temporário do navegador fica em `~/snap/brave/common/`, por causa do confinamento do snap, e é apagado no fim de cada teste.

## 8. Limites desta prova

- Testado só em Brave/Chromium headless no Linux. Safari (iPhone/iPad) e Firefox não foram testados. O Safari tem regras próprias de expiração de cache e service worker.
- A página é a `Welcome` gerada pelo framework, não um PDV com IndexedDB.
- Sessão e CSRF depois de um longo período sem internet não foram testados (seção 8.5 da arquitetura).
- `npm run check` (`vp check`) falha com "Expected at least one target file". O erro já existia: é da configuração de lint e formatação da prova, não destas mudanças. `npm run types:check` passa.
