# Status — Sistema Lancheiro
Atualizado em: 2026-12-08

Etapa atual: execução — Fase 4 (Etapa C)
Versão da arquitetura: 0.4, revisada em 2026-12-07 (Pix pela chave, D-23; serviço de WhatsApp por QR Code, D-17)
Último gate aprovado: Gate 6 em 2026-12-07 (Gates 4 e 5 com aprovação antecipada conferida)
Última história concluída: H30 (catálogo versionado para o PDV)
Em andamento: Fase 4 (H31 a H35, PDV de balcão). Fases 0 a 3 fechadas com as tags `fase-0` a `fase-3` (relatórios em `docs/relatorios/`).
Bloqueios: nenhum
- D-07 não está bloqueada: prova offline 3/3 e atualização adiada 3/3 (`docs/provas/service-worker.md`).
- D-05 (tempo real em produção) segue [A], adiada pelo usuário; desenvolvimento usa Reverb local.
Aguardando do usuário: ver `docs/pendencias-do-usuario.md` (nenhuma pendência bloqueia as Fases 0 a 11 e 14)

Ambiente desta máquina:
- Repositório: `SistemaLancheiro/` (pasta com `.git`).
- PostgreSQL 18 em container `lancheiro-pg`, 127.0.0.1:55432, papel `lancheiro_dev` (D-11). Subir com `docker start lancheiro-pg`.
- Ferramentas: `. "$HOME/.cargo/env"; . "$HOME/.config/laravel-cli/env.sh"` antes de `cargo` e `laravel`.
- Suíte completa: `scripts/suite.sh`, com o Vite de desenvolvimento desligado (o arquivo `public/hot` desvia os assets dos testes de navegador). Servidor para o usuário testar sem Vite: `npm run build` e `cargo run` (porta 8000). Última suíte completa: 115 testes Rust e 40 de navegador passando. Bancos e papéis: `scripts/preparar-banco.sh`. Testes de navegador sobem o servidor sozinhos (`scripts/servidor-e2e.sh`, porta 8100, banco `lancheiro_e2e`).
- Acesso ao banco: sempre por `tenant::em_loja` ou `tenant::na_plataforma` (`src/tenant.rs`). Tabela de loja nova: `lancheiro_proteger_tabela_de_loja` na migration e uma linha em `TABELAS` de `tests/cruzamento_lojas.rs`.
- Usuários de demonstração (seeder): `proprietario@lancheriadoze.test` (José Almeida), `gerente@lancheriadoze.test` (Ana Souza), `vendedor@lancheriadoze.test` (Bruno Lima), `contador@lancheiro.test` (Carla Mendes, nas duas lojas) e os da Hamburgueria Centro; senha `lancheiro123`.
- Catálogo: tabelas de loja `categorias`, `produtos`, `grupos_de_opcoes`, `opcoes` e `itens_do_combo`; regras de venda em `src/catalogo.rs`; a versão sobe por gatilho no banco (`versoes_do_catalogo`) e o PDV lê `GET /sync/catalogo?versao=N`.
- Permissões: matriz em `src/permissoes.rs`; toda rota de loja confere com `acesso::exigir` (ou `acesso::autorizar` no `authorize` do formulário).
- Interface: toda tela nova nasce em `layouts/Retaguarda.tsx` ou `layouts/Operacao.tsx` (D-19), entra no menu em `components/navegacao.tsx` só quando existe, com os perfis que podem abrir, e passa por `e2e/telas.spec.ts` nos dois temas.
- Agente de impressão: `cargo run --release --example agente_impressao` com as variáveis descritas em `examples/agente_impressao.rs`; impressora simulada grava ESC/POS no arquivo de `LANCHEIRO_SAIDA`.
- Documentação do framework instalado: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/laravel-rust-0.2.0/docs`.

Requisito novo (2026-12-07): RF-17 com conexão de WhatsApp por QR Code (D-17), histórias H95 a H98 na Fase 11. A mensagem do usuário chegou cortada em "Testes automáticos do"; ver diário.
Requisito novo (2026-12-07): Pix em dois modos por loja (RN-15, RN-16, D-23). Modo 1 (Pix pela chave) entra no RF-10 e na Fase 5 como H100 a H102; modo 2 é o RF-11 da Fase 12. PRD 1.3, arquitetura 0.4. E-mail real dos avisos: PU-015.

Próximos passos:
  1. Fase 4: H31 em diante (PDV de balcão), usando as regras de `src/catalogo.rs` e o catálogo de `/sync/catalogo` guardado no aparelho; com C-005, C-008 e C-009.
Versões: PRD 1.3 · arquitetura 0.4 · Laravel for Rust 0.2.0
