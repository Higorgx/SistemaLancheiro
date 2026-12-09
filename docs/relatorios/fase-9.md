# Relatório da Fase 9 — Operação com internet instável

Data: 2026-12-08. Histórias: H59 a H63. Tag: `fase-9`.

## O que ficou pronto

- Trilho e operações que exigem servidor (H59, parcial):
  - o trilho mostra "Sem internet" e quantas vendas faltam sincronizar;
  - todo toque no PDV responde na tela em menos de 200 ms com a rede lenta. Ao abrir o pagamento, o PDV mostra "Conferindo o estoque…" em vez de esperar a rede;
  - abrir e fechar caixa, cancelar, estornar e reabrir ficam desativados sem internet, com o motivo;
  - desconto acima do limite, link, Pix automático e NFC-e ganham o mesmo bloqueio nas próprias histórias (F12, F13, PU-016; C-013, D-53).
- Limites sem internet (H60):
  - por aparelho, até 500 eventos ou 12 horas sem sincronizar;
  - o aviso aparece em 80% do limite. No limite, novas vendas ficam bloqueadas até sincronizar (D-54).
- Conflitos visíveis (H61):
  - venda feita com o catálogo antigo é aceita pelo preço que o aparelho usou;
  - ela fica "Para revisar" em Vendas, com o que mudou (preço, produto desativado ou opção removida);
  - evento recusado por permissão fica em conflito, listado para Gerente e Proprietário (D-55).
- Venda sem rede de ponta a ponta (H62):
  - com o servidor fora do ar, o PDV lança a venda, recebe em dinheiro e manda a comanda direto ao programa de impressão do computador do caixa;
  - o segredo de cada loja aparece na tela Impressoras;
  - na volta, venda, pagamento e movimento entram uma vez só, e a comanda não sai de novo (D-56).
- Atualização com o PDV real (H63):
  - venda aberta (itens lançados) ou venda a sincronizar seguram a versão nova;
  - "Atualizar agora" diz o motivo de não atualizar e, com a fila vazia, troca a versão sem perder a venda (D-57).
- Pendências levadas das fases anteriores:
  - **C-012.** Venda cancelada ou estornada continua na fila da cozinha como "não preparar", riscada, até sair por "Tirar da fila" (D-58).
  - **C-005.** O login apaga a cópia do PDV de quem saiu. Sem rede desde o vencimento da sessão, o PDV guardado segue com a última pessoa; está aceito como regra (D-59).
  - **C-006.** Investigada. Só acontece com `APP_DEBUG` ligado, ver diário.
  - **C-004.** Fechada com o teste do service worker novo em espera.

## Como testar

Pré-requisitos: os mesmos das fases anteriores (container `lancheiro-pg` ligado e `.env` preparado).

1. Na pasta `SistemaLancheiro/`:

   ```bash
   . "$HOME/.cargo/env"
   set -a && . ./.env && set +a
   DATABASE_URL="$MIGRATION_DATABASE_URL" cargo run -- migrate --force
   npm run build
   cargo run
   ```

   Em outros dois terminais: `cargo run -- queue:work` e `cargo run -- reverb:start`.

2. Abra http://localhost:8000.

Passos sugeridos:

1. Entre como `vendedor@lancheriadoze.test` (senha `lancheiro123`), abra o caixa e vá ao PDV. No navegador (DevTools, Network), escolha "Offline":
   - o trilho mostra "Sem internet";
   - venda e receba em dinheiro: o contador de vendas a sincronizar sobe;
   - no Caixa, abrir e fechar aparecem desativados com o motivo.
2. Volte a rede: a fila sobe sozinha, e a venda aparece em Vendas.
3. Como Proprietário, em Vendas, cancele uma venda recém-feita. Na tela Cozinha, ela aparece "Cancelada: não preparar" até "Tirar da fila".
4. Impressão sem servidor (precisa do agente, `docs/relatorios/fase-6.md`):
   - pareie o agente em Impressoras e copie o "Segredo da impressão sem internet" para `LANCHEIRO_SEGREDO_LOCAL`;
   - com o PDV aberto, pare o `cargo run` e faça uma venda: a comanda sai pelo agente;
   - suba o servidor de novo: a venda entra uma vez, e a comanda não sai duas vezes.
5. Versão nova: com um item lançado no PDV, rode `npm run build` noutro terminal e toque num item do menu.
   - aparece "Nova versão disponível.", e o pedido continua;
   - "Atualizar agora" explica que há uma venda aberta;
   - receba a venda e toque de novo: a página recarrega.

## Revisão independente

Subagente com as três perguntas da cadência, sobre os commits da fase (H59 a H63 e as pendências), só leitura.

| Pergunta | Resposta | O que foi feito |
|---|---|---|
| Há critério de aceite sem teste real? | Não. Cada CA tem teste. Os CAs novos falhariam sem o código da história. Os CAs que a base já atendia (trilho, idempotência da H33, service worker da H18) foram exercitados com o PDV real. Lacuna menor: nenhum teste juntava a comanda local da H62 com a separação por estação. | Novo teste `venda_sem_rede::comanda_local_sai_inteira_mesmo_com_separacao_por_estacao`: uma comanda só, com o UUID e sem estação; a venda com servidor sai separada. |
| Há teste enfraquecido, pulado ou que não verifica nada? | Não. Nada de `skip`, `only`, `fixme` ou `ignore`. A única asserção trocada, `rejeitado` para `conflito`, é regra da D-55. Dois pontos de rigor: (1) `toContainText('0 vendas a sincronizar')` em `e2e/operacao-sem-internet.spec.ts` casaria com "10 vendas"; (2) no C-005, a navegação sem rede que falha também passava na última asserção. | (1) Os quatro pontos passaram a usar o texto exato. (2) O teste explica por que a falha é o resultado esperado (sem cópia, o worker não tem o que servir) e confere a ausência do trilho. Ele já tinha sido conferido falhando sem a limpeza do login. |
| Há tabela de loja sem `tenant_id`, sem RLS forçada ou fora do teste de cruzamento? | Não. A fase não criou tabela. As migrations 000040 e 000041 só acrescentam colunas a `vendas` e `configuracoes_loja`, que já são protegidas. | — |

Fora das três perguntas:
- A revisão apontou o `ON CONFLICT DO NOTHING` sem alvo na comanda local: ele engoliria qualquer violação de unicidade. Passou a `ON CONFLICT (tenant_id, id)`, a chave da tabela.
- Também apontou que a C-005 estava marcada como resolvida, embora a D-59 aceite o caso sem rede desde o início. No plano, passou a "aceita como regra".

A suíte completa falhou na 1ª rodada: 16 testes de navegador no começo, por "pool timed out" ao abrir conexão com o banco. A carga média da máquina estava em 60, com processos de outros projetos rodando (ng test, nest, antivírus). Na 2ª rodada passou tudo sem mudança em teste: 256 Rust na árvore (um deles é trabalho ainda não commitado de outra sessão) e 90 de navegador, em 258 s.

## Critério de aceite × teste

| CA | Teste |
|---|---|
| H59 CA1 | `e2e/operacao-sem-internet.spec.ts` H59 CA1 (rede lenta por CDP, do `pointerdown` à primeira mudança na tela) |
| H59 CA2 | `e2e/operacao-sem-internet.spec.ts` H59 CA2 |
| H59 CA3 (parte entregue) | `e2e/operacao-sem-internet.spec.ts` H59 CA3; o resto fica com C-013 |
| H60 CA1 | `e2e/operacao-sem-internet.spec.ts` H60 CA1 (399 e 400 eventos; 9 e 10 horas) |
| H60 CA2 | `e2e/operacao-sem-internet.spec.ts` H60 CA2 (500 eventos e 12 horas bloqueiam; ao sincronizar, a venda volta) |
| H61 CA1, CA2 | `tests/integracao/conflitos_de_sincronizacao.rs` `venda_com_catalogo_antigo_e_aceita_e_marcada_para_revisao`; unidade `catalogo_mudado_marca_a_venda_para_revisao` em `src/vendas.rs` |
| H61 CA3 | `tests/integracao/conflitos_de_sincronizacao.rs` `evento_recusado_por_permissao_fica_em_conflito_visivel` |
| H62 CA1 | `e2e/operacao-sem-internet.spec.ts` H62 (servidor próprio desligado de verdade) |
| H62 CA2 | `e2e/operacao-sem-internet.spec.ts` H62; `tests/integracao/venda_sem_rede.rs` (lote reenviado, segredo por loja, comanda local com estações) |
| H63 CA1, CA2 | `e2e/atualizacao-versao.spec.ts` H63 com venda aberta (deploy simulado) e com venda pendente (service worker novo em espera) |
| C-012 | `tests/integracao/cozinha.rs` `venda_cancelada_fica_na_fila_marcada_ate_a_cozinha_tirar`; `e2e/cozinha.spec.ts` |
| C-005 | `e2e/sessao-sem-rede.spec.ts` |

## Tempo por história

Medido pelos horários dos commits.

| História | Minutos |
|---|---|
| H59 | 6 |
| H60 | 5 |
| H61 | 6 |
| H62 | 22 |
| H63 | 16 |

São 5 histórias em 55 minutos, cerca de 11 minutos por história. Na Fase 8 foram 9,7. A H62 pesou mais. Os testes de integração caíam na subida depois de cada recompilação: as reconstruções simultâneas dos bancos de teste esgotavam a tabela de locks do PostgreSQL. A correção foi o preparo do banco em fila, em `src/testing.rs`. A H63 teve dois testes de navegador com servidor próprio. As pendências C-004, C-005, C-006 e C-012 levaram mais 10 minutos.

## Checklist de interface

- [x] Trilho com conexão, vendas a sincronizar e aviso de limite no modo de operação.
- [x] Botões que exigem servidor desativados com o motivo escrito, não só cinza.
- [x] "Para revisar" e conflitos na tela Vendas, para quem pode resolver.
- [x] Segredo da impressão sem internet em Impressoras, selecionável e com rótulo para leitor de tela.
- [x] Aviso de versão nova com o motivo da espera.
- [x] Cozinha com o pedido desfeito em destaque ("não preparar"), no tema escuro.

Capturas:

| Tela | Claro, computador | Escuro, celular |
|---|---|---|
| PDV | ![](telas/pdv-claro-computador.png) | ![](telas/pdv-escuro-celular.png) |
| Cozinha | ![](telas/cozinha-claro-computador.png) | ![](telas/cozinha-escuro-celular.png) |
| Impressoras | ![](telas/impressoras-claro-computador.png) | ![](telas/impressoras-escuro-celular.png) |

## Problemas conhecidos e replanejamento

- **H59 parcial (C-013).** Desconto acima do limite, link, Pix automático e NFC-e ficam desativados sem internet nas próprias histórias: F12, F13 e PU-016.
- **Sessão sem rede (D-59).** Se a sessão vence com o aparelho já sem rede, o PDV guardado continua com a última pessoa até a rede voltar.
- **Comanda local.** Se o servidor cai entre a pergunta e o envio da venda, a comanda só sai na reconexão (D-56).
- **C-011.** Os testes de navegador antigos ainda dividem a Lancheria do Zé do processo. Cada um passa para loja própria quando o arquivo dele mudar. Os de `caixa`, `clientes`, `estoque`, `sincronizacao` e `vendas` ainda usam `toContainText('0 vendas a sincronizar')`, que hoje não dá falso positivo (fila de 1 ou 2); vão para o texto exato junto com essa troca.
- **Outra sessão no mesmo diretório.** A F14 (H84 em diante) está sendo feita por outra sessão, com migrations `9000NN` e decisões a partir de D-90 (diário). O reenvio de convite e o QR Code do segundo fator continuam fora dos commits.
