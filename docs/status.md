# Status — Sistema Lancheiro
Atualizado em: 2026-12-08

Etapa atual: execução — Fase 9 (Etapa C)
Versão da arquitetura: 0.4, revisada em 2026-12-07 (Pix pela chave, D-23; serviço de WhatsApp por QR Code, D-17)
Último gate aprovado: Gate 6 em 2026-12-07 (Gates 4 e 5 com aprovação antecipada conferida)
Última história concluída: H63 (atualização com PDV real). Parciais: H59 (C-013): trilho e operações que exigem servidor; desconto, link, Pix automático e NFC-e ganham o desligamento sem internet nas próprias histórias (F12, F13, PU-016). H42 parcial (C-010): cupom fiscal, retirada e pré-conta ainda não são gerados; entram nas F13, F10 e F11
Em andamento: Fase 9 (operação com internet instável), H59 a H63 feitas (H59 parcial); fechamento da fase a seguir, com C-005, C-006 e C-012. Outra sessão faz a F14 em paralelo (diário). Fases 0 a 8 fechadas com as tags `fase-0` a `fase-8` (relatórios em `docs/relatorios/`).
Fase 14 (financeiro e relatórios), em paralelo por outra sessão: H84 e H85 feitas (contas a pagar e a receber, baixa parcial e cancelamento); a seguir H86.
Bloqueios: nenhum
- D-07 não está bloqueada: prova offline 3/3 e atualização adiada 3/3 (`docs/provas/service-worker.md`).
- D-05 (tempo real em produção) segue [A], adiada pelo usuário; desenvolvimento usa Reverb local.
Aguardando do usuário: ver `docs/pendencias-do-usuario.md` (nenhuma pendência bloqueia as Fases 0 a 11 e 14)

Ambiente desta máquina:
- Repositório: `SistemaLancheiro/` (pasta com `.git`).
- PostgreSQL 18 em container `lancheiro-pg`, 127.0.0.1:55432, papel `lancheiro_dev` (D-11). Subir com `docker start lancheiro-pg`.
- Ferramentas: `. "$HOME/.cargo/env"; . "$HOME/.config/laravel-cli/env.sh"` antes de `cargo` e `laravel`.
- Suíte completa: `scripts/suite.sh` (pode rodar com o Vite de desenvolvimento ligado). Servidor para o usuário testar sem Vite: `npm run build`, a migration com `MIGRATION_DATABASE_URL` e três processos: `cargo run` (porta 8000), `cargo run -- queue:work` e `cargo run -- reverb:start`. Última suíte completa: 240 testes Rust e 80 de navegador passando em 218 s (fechamento da Fase 8). Os testes de navegador usam uma raiz sem `public/hot` (`target/e2e-raiz`), então rodam com o `npm run dev` ligado. Conjunto rápido, por história: `scripts/rapido.sh` (cerca de 27 s). Bancos e papéis: `scripts/preparar-banco.sh`. Testes de navegador sobem os servidores sozinhos (`scripts/servidor-e2e.sh`): 6 processos, portas 8100 a 8105, bancos `lancheiro_e2e_0` a `_5` copiados de `lancheiro_e2e_modelo` (docs/relatorios/tempo-da-suite.md). Testes Rust de integração num binário só, em `tests/integracao/`.
- Acesso ao banco: sempre por `tenant::em_loja` ou `tenant::na_plataforma` (`src/tenant.rs`). Tabela de loja nova: `lancheiro_proteger_tabela_de_loja` na migration e uma linha em `TABELAS` de `tests/integracao/cruzamento_lojas.rs`.
- Usuários de demonstração (seeder): `proprietario@lancheriadoze.test` (José Almeida), `gerente@lancheriadoze.test` (Ana Souza), `vendedor@lancheriadoze.test` (Bruno Lima), `contador@lancheiro.test` (Carla Mendes, nas duas lojas) e os da Hamburgueria Centro; senha `lancheiro123`.
- Vendas: o PDV grava a venda no aparelho e manda `venda_criada` pela fila (`resources/js/fila.ts`); o servidor confere pela cópia do catálogo da versão usada (`catalogos_servidos`, D-33) em `src/vendas.rs` e grava `vendas` e `itens_da_venda`. Cozinha em `/cozinha`, com aviso no canal `loja.{id}.cozinha`.
- Caixa e recebimento: `caixas` (um aberto por aparelho), `movimentos_do_caixa`, `pagamentos` (dinheiro, cartão e `pix_chave` com confirmação) e `conferencias_do_caixa`; regras em `src/caixa.rs` e `src/pagamentos.rs`; eventos `movimento_caixa`, `pagamento_registrado` e `pix_confirmado` pela fila do aparelho.
- Pix pela chave: `chaves_pix` (uma por loja), BR Code em `src/pix.rs` e `resources/js/pix.ts` com os vetores de `tests/fixtures/pix.json`; QR Code na tela com `uqr` e lido nos testes com `jsqr` (D-38). Pacotes só com a verificação TLS ligada.
- Catálogo: tabelas de loja `categorias`, `produtos`, `grupos_de_opcoes`, `opcoes` e `itens_do_combo`; regras de venda em `src/catalogo.rs`; a versão sobe por gatilho no banco (`versoes_do_catalogo`) e o PDV lê `GET /sync/catalogo?versao=N`.
- Permissões: matriz em `src/permissoes.rs`; toda rota de loja confere com `acesso::exigir` (ou `acesso::autorizar` no `authorize` do formulário).
- Interface: toda tela nova nasce em `layouts/Retaguarda.tsx` ou `layouts/Operacao.tsx` (D-19), entra no menu em `components/navegacao.tsx` só quando existe, com os perfis que podem abrir, e passa por `e2e/telas.spec.ts` nos dois temas.
- Impressão: `impressoras`, `pontos_de_impressao`, `documentos_ativos` (o documento só vai para a fila ligado, por `impressao::gerar_se_ativo`), `estacoes` (comanda por estação), `codigos_de_pareamento` e `documentos_impressao` (estados pendente, impresso, falha e descartado; reimpressão aponta o original). Regras em `src/impressao/mod.rs`.
- Agente de impressão: `cargo run --release --example agente_impressao` com as variáveis descritas em `examples/agente_impressao.rs` (na primeira vez, `LANCHEIRO_CODIGO` gerado na tela Impressoras); impressora simulada grava ESC/POS no arquivo de `LANCHEIRO_SAIDA`.
- E-mail: só no log por padrão; envio real com `LANCHEIRO_EMAIL_REAL=sim` no `.env` (Resend em modo de teste), nunca para domínio de exemplo (`.test`) e nunca nos testes (`src/email.rs`, `tests/integracao/servicos_externos.rs`). Testes Rust exigem `.env.testing`. Produção: PU-015.
- Testes de navegador novos rodam em loja própria (`lojaPropria` em `e2e/ajuda.ts`, C-011).
- Clientes: `clientes` e `enderecos_de_cliente` (chave composta), venda com `cliente_id` opcional (evento `venda_criada`); página `/clientes/{cliente}` com endereços e compras (vendedor vê só as próprias vendas). Fiado fora do MVP (RN-10). Exportação e exclusão (anonimização) só pelo Proprietário (D-44).
- Estoque: `insumos` (saldo e custo médio só por movimento) e `itens_da_ficha` (do produto ou da opção); quantidades em milésimos (`estoque::milesimos`); tela `/insumos` e ficha na edição do produto (D-46). Fornecedores em `/fornecedores`, só Proprietário e Gerente (D-47). Compras em `/compras`: a entrada soma ao saldo e recalcula o custo médio ponderado (`estoque::custo_medio`, D-48). A venda baixa os insumos pela ficha e a correção reverte (`movimentos_de_estoque`, D-49); saldo negativo aparece como aviso na tela Insumos. Perdas e ajustes com motivo na página do insumo (D-50). Inventário em `/inventarios`: contagem, diferença contra o saldo da conclusão e ajuste (D-51). Mínimo avisa na tela Insumos e no Painel; a loja escolhe avisar ou bloquear a venda com internet sem estoque, conferida pelo PDV antes de receber; com bloquear, erro do servidor na conferência não deixa vender (D-52).
- Operação sem internet: trilho com conexão e vendas a sincronizar; limites por aparelho em `resources/js/fila.ts` (500 eventos ou 12 h, aviso em 80%, D-54); testes em `e2e/operacao-sem-internet.spec.ts`. Venda com catálogo antigo marcada para revisão (`vendas.revisao`) e recusa por permissão em `conflito`, os dois na tela Vendas (D-55). Sem servidor, a comanda sai pelo agente local (`resources/js/impressao-local.ts`, segredo por loja na tela Impressoras) com o UUID que o servidor reaproveita (D-56). Versão nova espera venda aberta no PDV e vendas a sincronizar (`pwa.ts`, D-57).
- Financeiro: contas a pagar e a receber em `/contas` (`contas`, parcelas mensais ligadas por `grupo`, divisão em `src/financeiro.rs`); Contador só lê (D-90). Baixa parcial com saldo e cancelamento com motivo, sem apagar as baixas (`baixas_de_conta`, `financeiro::baixar`, D-91).
- Correções de venda: `/vendas` e `src/correcoes.rs`; saída no caixa por pagamento (`saidas_de_correcao`), descontada do registrado; caixa fechado não muda (D-45).
- Documentação do framework instalado: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/laravel-rust-0.2.0/docs`.

Requisito novo (2026-12-07): RF-17 com conexão de WhatsApp por QR Code (D-17), histórias H95 a H98 na Fase 11. A mensagem do usuário chegou cortada em "Testes automáticos do"; ver diário.
Requisito novo (2026-12-07): Pix em dois modos por loja (RN-15, RN-16, D-23). Modo 1 (Pix pela chave) entra no RF-10 e na Fase 5 como H100 a H102; modo 2 é o RF-11 da Fase 12. PRD 1.3, arquitetura 0.4. E-mail real dos avisos: PU-015.

Próximos passos:
  1. Fechamento da Fase 9, com C-005, C-006 e C-012; depois a Fase 10.
  2. Pendências replanejadas: C-005 na F9, C-010 nas F10, F11 e F13, PU-016 (desconto sem história) com o usuário.
Versões: PRD 1.3 · arquitetura 0.4 · Laravel for Rust 0.2.0
