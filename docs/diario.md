# Diário de desenvolvimento — Sistema Lancheiro

Uma entrada por história, da mais recente para a mais antiga.

## 2026-12-07 — H08 Lojas, usuários, perfis e vínculos com RLS forçada

O que foi feito:
- Migrations `isolamento_por_loja` (permissão do dono para assumir os papéis, função `loja_atual()` que falha sem loja, função `lancheiro_proteger_tabela_de_loja`) e `lojas_perfis_vinculos` (lojas da plataforma; perfis e vínculos como tabelas de loja; FK composta garante que o perfil do vínculo é da mesma loja).
- `src/tenant.rs` com `em_loja` e `na_plataforma`, únicos pontos de acesso com papel e loja definidos.
- Models `Loja`, `Perfil`, `Vinculo`.
- Testes rodam como dono e trocam de papel com `SET LOCAL ROLE` (D-13); `PLATFORM_DATABASE_URL` vazio em `src/testing.rs`.

Testes: `tests/isolamento.rs` (CA1 papéis separados e sem BYPASSRLS; CA2 toda tabela com `tenant_id` com RLS forçada e política; CA3 sem loja a consulta falha e o dono não vê linhas; CA5 plataforma lê vínculos das duas lojas e não lê perfis), `tests/cruzamento_lojas.rs` (CA4 por SQL direto em cada tabela de loja: ler, atualizar, apagar, inserir e mover para a outra loja; por model e query builder em perfis; lista de tabelas igual ao catálogo). Mutação conferida: com a política trocada por `USING (true)` os testes de cruzamento falham. Suíte completa passou.

Decisões: nenhuma nova (aplicação da D-10 e da D-13). `users` do framework fica no lugar de `usuarios` da arquitetura; registrado na seção 6.4.

Dúvidas: nenhuma.

## 2026-12-07 — H07 Tokens de design, fonte Archivo e layouts base

O que foi feito:
- `resources/css/app.css` é o único arquivo de cor, tipografia, espaço e forma: as 10 cores do `docs/design.md`, paleta padrão do Tailwind desligada (`--color-*: initial`), escala de texto (placa, seção, produto, corpo, apoio), raio de 3 px, sem sombras, comanda com base serrilhada.
- Fonte Archivo variável (peso e largura) empacotada pelo `@fontsource-variable/archivo`; removidas as fontes externas e a página de boas-vindas gerada (WebGPU, imagens).
- Componentes base em `resources/js/components/ui.tsx`: botão principal, secundário e destrutivo, campo com rótulo/ajuda/erro, selo de estado, aviso, comanda, carregando, vazio e link para pular ao conteúdo.
- Layout de operação com o trilho (loja e caixa, conexão, vendas a sincronizar, operador) e layout de retaguarda com menu. Páginas `Painel/Index` e `PDV/Index` com estado vazio; página de erro em português.
- Revisão `web-design-guidelines`: aplicados link para pular ao conteúdo, hover só em botão ativo, `touch-action`, `scroll-padding-top` por causa do trilho fixo, `Intl.NumberFormat` para valores e `name`/`autocomplete` no campo. Não aplicado: título em caixa de título (o `docs/design.md` pede frase normal em português) e `theme-color` (entra com o manifesto na H10).

Testes: `tests/interface.rs` (3: nenhuma cor fora do `app.css`, tokens do design presentes, detector de cor), `e2e/interface.spec.ts` (6: fonte só do próprio servidor, trilho na ordem e "Sem internet" offline, menu da retaguarda, componentes no PDV com um só botão principal, página de erro, pular para o conteúdo). Suíte completa passou.

Decisões: nenhuma nova. O trilho lê os dados compartilhados `auth.loja`, `auth.caixa` e `auth.usuario`, nulos até a H09.

Dúvidas: nenhuma.

## 2026-12-07 — H06 Projeto real, versão fixada e suíte completa

O que foi feito:
- Projeto gerado com `laravel new` (Laravel for Rust 0.2.0, Inertia + React + TS + Vite + Tailwind) e trazido para a raiz, preservando `docs/`, `dashboard/`, `.github/` e `.claude/`.
- `Cargo.toml` fixa `laravel-rust = "=0.2.0"`; `Cargo.lock` versionado.
- Bancos `lancheiro_desenvolvimento`, `lancheiro_teste` e `lancheiro_e2e` e papéis `lancheiro_app_loja` e `lancheiro_app_plataforma` criados por `scripts/preparar-banco.sh` com o papel `lancheiro_dev` (senhas só no `.env`).
- Migration `papeis_da_aplicacao`: cria os papéis se faltarem e dá acesso às tabelas do framework (sessões, cache, filas; `users` só leitura para o papel de loja).
- `src/config/database.rs`: conexão `plataforma` registrada quando `PLATFORM_DATABASE_URL` existe (D-10, D-13).
- `scripts/suite.sh` (fmt, testes Rust, tipos, lint, build, Playwright) e `scripts/servidor-e2e.sh`.
- Playwright como dependência de desenvolvimento, com o Chrome da máquina (D-14).

Testes: `tests/projeto.rs` (5: `/up`, versão no `Cargo.toml` e no `Cargo.lock`, `.env` fora do Git e `.env.example` sem segredo, ordem e parada da suíte), `e2e/projeto.spec.ts` (abre a aplicação sem erro de script). Suíte completa passou.

Decisões: D-13 [A] (papéis por `SET LOCAL ROLE` nos testes), D-14 [A] (Chrome da máquina e servidor de e2e próprio).

Dúvidas: nenhuma. O CA3 do plano foi ajustado: a exigência de login na página inicial é da H09 (CA5).
