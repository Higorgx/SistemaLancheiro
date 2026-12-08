# Status — Sistema Lancheiro
Atualizado em: 2026-12-07

Etapa atual: execução — Fase 0 (Etapa C)
Versão da arquitetura: 0.3, revisada em 2026-12-07 (serviço de WhatsApp por QR Code, D-17)
Último gate aprovado: Gate 6 em 2026-12-07 (Gates 4 e 5 com aprovação antecipada conferida)
Última história concluída: H13 (adaptadores fiscal e Pix com provedor falso)
Em andamento: H14 — sincronização idempotente de eventos do aparelho
Bloqueios: nenhum
- D-07 não está bloqueada: prova offline 3/3 e atualização adiada 3/3 (`docs/provas/service-worker.md`).
- D-05 (tempo real em produção) segue [A], adiada pelo usuário; desenvolvimento usa Reverb local.
Aguardando do usuário: ver `docs/pendencias-do-usuario.md` (nenhuma pendência bloqueia as Fases 0 a 11 e 14)

Ambiente desta máquina:
- Repositório: `SistemaLancheiro/` (pasta com `.git`).
- PostgreSQL 18 em container `lancheiro-pg`, 127.0.0.1:55432, papel `lancheiro_dev` (D-11). Subir com `docker start lancheiro-pg`.
- Ferramentas: `. "$HOME/.cargo/env"; . "$HOME/.config/laravel-cli/env.sh"` antes de `cargo` e `laravel`.
- Suíte completa: `scripts/suite.sh`, com o Vite de desenvolvimento desligado (o arquivo `public/hot` desvia os assets dos testes de navegador). Servidor para o usuário testar sem Vite: `npm run build` e `cargo run` (porta 8000). Bancos e papéis: `scripts/preparar-banco.sh`. Testes de navegador sobem o servidor sozinhos (`scripts/servidor-e2e.sh`, porta 8100, banco `lancheiro_e2e`).
- Acesso ao banco: sempre por `tenant::em_loja` ou `tenant::na_plataforma` (`src/tenant.rs`). Tabela de loja nova: `lancheiro_proteger_tabela_de_loja` na migration e uma linha em `TABELAS` de `tests/cruzamento_lojas.rs`.
- Usuários de demonstração (seeder): `vendedor@lancheriadoze.test`, `contador@lancheiro.test` e os demais perfis; senha `lancheiro123`.
- Agente de impressão: `cargo run --release --example agente_impressao` com as variáveis descritas em `examples/agente_impressao.rs`; impressora simulada grava ESC/POS no arquivo de `LANCHEIRO_SAIDA`.
- Documentação do framework instalado: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/laravel-rust-0.2.0/docs`.

Requisito novo (2026-12-07): RF-17 com conexão de WhatsApp por QR Code (D-17), histórias H95 a H98 na Fase 11. A mensagem do usuário chegou cortada em "Testes automáticos do"; ver diário.

Próximos passos:
  1. H14 e H15 (Fase 0; o seeder da H15 já existe, faltam os testes dela), na ordem de docs/plano.md.
  2. Ao fim da Fase 0: revisão independente, relatório docs/relatorios/fase-0.md, tag fase-0.
Versões: PRD 1.2 · arquitetura 0.3 · Laravel for Rust 0.2.0
