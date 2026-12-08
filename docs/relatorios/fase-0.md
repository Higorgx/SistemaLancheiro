# Relatório da Fase 0 — Fundação e prova técnica

Data: 2026-12-08. Histórias: H06 a H15 e H99. Tag: `fase-0`.

## O que ficou pronto

- Projeto real com Laravel for Rust 0.2.0 fixado e uma suíte única (`scripts/suite.sh`) que para no primeiro erro (H06).
- Base visual do `docs/design.md` no sistema real (H07). Depois, a H99 trouxe:
  - estrutura com menu lateral na retaguarda e trilho em tela cheia no PDV;
  - tema claro e escuro guardado por pessoa;
  - movimento por tokens, com a opção de menos movimento.
- Isolamento entre lojas no banco (H08): papéis separados, RLS forçada em toda tabela com `tenant_id` e teste de cruzamento entre duas lojas.
- Login (H09):
  - bloqueio depois de 5 senhas erradas por minuto;
  - sessão que expira por inatividade e logout que encerra a sessão no servidor;
  - troca de loja ativa e 404 para loja sem vínculo.
- PDV instalável que abre sem servidor depois do primeiro acesso. A versão nova espera enquanto houver venda a sincronizar (H10).
- Canal da cozinha por loja, autorizado só para quem tem vínculo (H11).
- Fila de impressão no servidor e agente local com impressora simulada (H12):
  - dois caminhos: pelo servidor e direto do PDV na mesma máquina;
  - cada documento sai no papel uma vez só, pelo UUID.
- Adaptadores fiscal e de pagamento com provedor falso, sem rede nem credencial (H13).
- Sincronização idempotente da fila do aparelho (H14). A fila é separada por loja e por pessoa (D-24).
- Dados de demonstração: duas lojas e uma pessoa por perfil (H15). O seeder recusa rodar em produção.

## Como testar

Pré-requisitos nesta máquina: o container `lancheiro-pg` ligado (`docker start lancheiro-pg`) e o `.env` já preparado. As senhas do banco ficam só no `.env` e não são repetidas aqui.

1. Na pasta `SistemaLancheiro/`, carregue as ferramentas:

   ```bash
   . "$HOME/.cargo/env"
   ```

2. Prepare o banco (uma vez):

   ```bash
   scripts/preparar-banco.sh
   cargo run -- migrate
   cargo run -- db:seed
   ```

3. Gere os assets e suba o servidor:

   ```bash
   npm run build
   cargo run
   ```

4. Abra http://localhost:8000.

Usuários de demonstração. A senha de todos é `lancheiro123`.

| E-mail | Pessoa | Perfil |
|---|---|---|
| `proprietario@lancheriadoze.test` | José Almeida | Proprietário da Lancheria do Zé |
| `gerente@lancheriadoze.test` | Ana Souza | Gerente da Lancheria do Zé |
| `vendedor@lancheriadoze.test` | Bruno Lima | Vendedor da Lancheria do Zé |
| `contador@lancheiro.test` | Carla Mendes | Contadora das duas lojas |
| `proprietario@hamburgueriacentro.test` | Marina Costa | Proprietária da Hamburgueria Centro |

Passos sugeridos:

1. Entre como José Almeida. Confira:
   - o Painel, com indicadores do dia, primeiros passos e avisos;
   - o menu lateral, que recolhe e é lembrado na próxima visita;
   - a troca de tema no menu da pessoa.
2. Clique em "Abrir o PDV". O PDV abre em tela cheia com o trilho; o botão "Menu" abre a gaveta.
3. Desligue o servidor (Ctrl+C) e recarregue o PDV: ele abre sem servidor. O Painel não abre.
4. Ligue o servidor de novo. Entre como Carla Mendes:
   - ela escolhe a loja e depois troca pelo menu "Loja";
   - aparece o aviso "Loja trocada para …";
   - o PDV não aparece no menu, e `/pdv` responde "Sem permissão".
5. Erre a senha 5 vezes seguidas: a sexta tentativa é bloqueada por um minuto.
6. No celular, ou numa janela estreita, o menu vira gaveta, que fecha com Esc ou com o botão "Fechar".

Agente de impressão (opcional): `cargo run --release --example agente_impressao`, com as variáveis descritas em `examples/agente_impressao.rs`. A impressora simulada grava o ESC/POS no arquivo de `LANCHEIRO_SAIDA`.

Serviço de WhatsApp: ainda não existe. Ele entra na Fase 11 (H95 a H98), e só se conecta a um número real fornecido pelo usuário (PU-014).

## Revisão independente

Uma revisão separada conferiu, por história, os testes de cada critério de aceite e a proteção das tabelas de loja. Ela confirmou:
- as cinco tabelas com `tenant_id` estão protegidas e entram no teste de cruzamento;
- nenhum acesso a tabela de loja passa fora de `em_loja` ou `na_plataforma`;
- não há teste pulado nem `#[ignore]`.

| Achado | Gravidade | O que foi feito |
|---|---|---|
| F1 Teste do H10 CA3 não falhava se o cache crescesse | média | Corrigido. O teste abre o Painel por navegação com o worker no controle e exige que ele não abra sem servidor. Com a regra de cache trocada para "toda navegação", o teste falhou, como devia. |
| F2 Arquivo corrompido travava a fila local do agente | média | Corrigido. A gravação usa arquivo temporário e renomeia. Arquivo ilegível vai para `fila/invalidos/` e não para os outros. Teste novo. |
| F3 Papel de loja lê `users` e `lojas` e grava `sessions` e `cache` sem RLS | média | Risco aceito na Fase 0 e registrado em D-25 [A], com reavaliação antes da primeira loja real. |
| F4 Seeder de demonstração rodaria em produção | média | Corrigido. O seeder recusa `APP_ENV=production`. Teste novo. |
| F5 Pendentes de outra loja nunca zeravam e prendiam a versão nova | média | Corrigido (D-24). A fila conta e envia só os eventos da pessoa na loja ativa; os demais ficam guardados no aparelho. Teste novo. |
| F6 Testes de RLS não pegavam política extra nem acesso da plataforma | média | Corrigido. O teste exige exatamente as políticas esperadas, com papéis. A plataforma é testada em todas as tabelas de loja. |
| F7 Logout não era provado no servidor | baixa | Corrigido. O cookie da sessão antiga é reenviado e vai para `/login`. |
| F8 Teste de expiração não condizia com "inatividade" | baixa | Corrigido. Um teste prova a sessão parada que expira e a sessão em uso que se renova. |
| F9 Selo e aviso sem teste | baixa | Corrigido. O selo passou a marcar os primeiros passos do Painel. Teste do selo e do aviso por estado, papel e cor. |
| F10 Atualização adiada coberta só pela metade | baixa | Espera fixa trocada por uma segunda visita que recebe outro 409. O caminho do `sw.js` novo ficou como C-004. |
| F11 Inserção na outra loja em `vinculos_loja_usuario` era vazia | baixa | Corrigido. Todo INSERT do cruzamento chega à política, e o teste exige o erro da RLS. |
| F12 Falha ao registrar o impresso fazia imprimir duas vezes | baixa | Corrigido. Depois de impresso, o documento é marcado em memória mesmo se o disco falhar. Teste novo. |
| F13 Validação antes da autenticação no resultado do agente | baixa | Corrigido. Sem token a resposta é 401 antes de validar o corpo. Teste novo. |
| F14 Chave global em `documentos_impressao` | baixa | Corrigido. Migration nova com `PRIMARY KEY (tenant_id, id)`. Teste com o mesmo UUID em duas lojas. |
| F15 Bloqueio de login pelo IP do balanceador | baixa | Corrigido. `PROXIES_CONFIAVEIS` no `.env`. Teste atrás de um balanceador. |
| F16 Pontos menores | baixa | Ver o detalhamento abaixo. |

Detalhamento do F16:
- O detector de cor passou a pegar mais funções de cor. Cor por nome ficou de fora: a lista de nomes colide com texto comum.
- O agente não sobe com origem inválida. Teste novo.
- A assinatura do provedor falso cobre os bytes do corpo, com comparação em tempo constante. Teste novo.
- A cópia do PDV com o nome do operador anterior ficou como C-005.

## Checklist de interface

- [x] Toda tela nova usa a estrutura do aplicativo: retaguarda (`layouts/Retaguarda.tsx`) ou operação (`layouts/Operacao.tsx`), D-19.
- [x] Funciona nos dois temas, com capturas em computador e celular em `docs/relatorios/telas/` (login, Painel, PDV e gaveta).
- [x] Segue a seção 15 de movimento do `docs/design.md`:
  - durações e curvas são tokens;
  - o teste "com menos movimento, nada se desloca" confere que só sobra opacidade e cor.
- [x] Revisada com `web-design-guidelines` (achados e correções no diário da H99):
  - aplicados: `theme-color`, foco automático só no computador, foco visível nos avisos, área segura do celular, `scroll-padding-bottom` e foco devolvido ao fechar a gaveta;
  - não aplicado: Title Case, porque o design pede frase normal em português.

Capturas:

| Tela | Claro, computador | Escuro, celular |
|---|---|---|
| Login | ![](telas/login-claro-computador.png) | ![](telas/login-escuro-celular.png) |
| Painel | ![](telas/painel-claro-computador.png) | ![](telas/painel-escuro-celular.png) |
| PDV | ![](telas/pdv-claro-computador.png) | ![](telas/pdv-escuro-celular.png) |
| Gaveta | ![](telas/gaveta-claro-celular.png) | ![](telas/gaveta-escuro-celular.png) |

## Problemas conhecidos

Os quatro itens abaixo estão em "Histórias de correção e pendências aceitas" do `docs/plano.md`, com a fase em que serão feitos:
- C-003: Safari e Firefox, service worker em espera e PDV real com IndexedDB, validados por pessoa (F9).
- C-004: teste automático do `sw.js` novo em espera com venda pendente (F9).
- C-005: a cópia do PDV sem internet mostra o último operador quando a sessão expira sem sair (F4).
- C-006: uma visita parcial em voo durante o reinício do servidor deixou o cliente com a versão nova sem recarregar. Foi visto no teste de atualização, e o teste agora espera os avisos carregarem antes do deploy simulado. Investigar num deploy real (F9).

Outros pontos:
- D-25: as permissões do papel de loja fora da RLS ficam aceitas até a Fase 15.
- O Painel mostra zeros: venda, caixa e produto chegam nas Fases 3 a 5.
- A primeira vez que a suíte rodou com a H99, o teste de atualização de versão falhou por tempo esgotado. A causa era a corrida descrita em C-006, e a correção foi feita no teste.

## Saída da suíte completa

Comando: `scripts/suite.sh`.

Linhas da saída, sem o registro de requisições do servidor de teste (`[WebServer]`):

```text
==> cargo fmt --check
==> cargo test
     Running unittests src/lib.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/cc504ae9a4df68d3/out/app-cc504ae9a4df68d3)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src/main.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/33c2f4e3aa4270a5/out/sistema_lancheiro-33c2f4e3aa4270a5)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/acesso.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b0cbd7e94a95bad0/out/acesso-b0cbd7e94a95bad0)
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.18s
     Running tests/adaptadores.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/2bd1ebf6645b1c70/out/adaptadores-2bd1ebf6645b1c70)
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
     Running tests/agente_impressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/c65a5c747c090cd4/out/agente_impressao-c65a5c747c090cd4)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s
     Running tests/cruzamento_lojas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/a81e66ce90b1f37b/out/cruzamento_lojas-a81e66ce90b1f37b)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s
     Running tests/demonstracao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/27c8d189a39e32cb/out/demonstracao-27c8d189a39e32cb)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
     Running tests/impressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/ffe4c17e3d851e21/out/impressao-ffe4c17e3d851e21)
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
     Running tests/interface.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/4f50f5405f5dd87d/out/interface-4f50f5405f5dd87d)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/isolamento.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/f3c39f4b39d6a95a/out/isolamento-f3c39f4b39d6a95a)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
     Running tests/projeto.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/254ba97d9f20ac72/out/projeto-254ba97d9f20ac72)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
     Running tests/sincronizacao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/38d7f2b791aa3ba0/out/sincronizacao-38d7f2b791aa3ba0)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
     Running tests/tempo_real.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/23f1869b66393ea4/out/tempo_real-23f1869b66393ea4)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
==> verificação de tipos do frontend
==> lint e formatação do frontend
pass: All 37 files are correctly formatted (770ms, 12 threads)
pass: Found no warnings, lint errors, or type errors in 31 files (981ms, 12 threads)
==> build do Vite
✓ 3307 modules transformed.
✓ built in 1.14s
==> testes de navegador (Playwright)
Running 29 tests using 1 worker
  ✓   1 e2e/acesso.spec.ts:5:1 › senha errada mostra o erro no campo e não entra (2.2s)
  ✓   2 e2e/acesso.spec.ts:16:1 › o contador entra, escolhe a loja, troca de loja e sai (6.3s)
  ✓   3 e2e/acesso.spec.ts:40:1 › o contador não vê o PDV no menu e o endereço responde sem permissão (2.8s)
  ✓   4 e2e/atualizacao-versao.spec.ts:32:1 › com venda pendente a versão nova espera; com a fila vazia ela entra (10.3s)
  ✓   5 e2e/interface.spec.ts:6:5 › base visual › a fonte Archivo vem do próprio servidor, sem nenhum endereço externo (705ms)
  ✓   6 e2e/interface.spec.ts:26:5 › base visual › o PDV mostra o trilho com o menu, loja, conexão, vendas a sincronizar e operador, nesta ordem (2.7s)
  ✓   7 e2e/interface.spec.ts:49:5 › base visual › a retaguarda tem barra superior, menu lateral com a página atual marcada e cabeçalho (3.2s)
  ✓   8 e2e/interface.spec.ts:70:5 › base visual › o menu lateral recolhe até os ícones e a escolha fica guardada para a pessoa (8.5s)
  ✓   9 e2e/interface.spec.ts:94:5 › base visual › o PDV é modo de operação: sem barra e sem menu lateral; o trilho abre a mesma navegação (4.4s)
  ✓  10 e2e/interface.spec.ts:123:5 › base visual › no celular o menu vira gaveta: abre por cima, fecha com Esc e leva às páginas (7.3s)
  ✓  11 e2e/interface.spec.ts:151:5 › base visual › os componentes base aparecem no PDV com um só botão principal (3.6s)
  ✓  12 e2e/interface.spec.ts:185:5 › base visual › selo e aviso aparecem no Painel com o estado em texto e a cor do tom (3.8s)
  ✓  13 e2e/interface.spec.ts:202:5 › base visual › a página de erro explica em português e oferece o caminho de volta (766ms)
  ✓  14 e2e/interface.spec.ts:213:1 › quem usa teclado pula direto para o conteúdo (2.9s)
  ✓  15 e2e/pdv-offline.spec.ts:8:1 › o build gera manifesto, ícone e /sw.js com escopo / (1.0s)
  ✓  16 e2e/pdv-offline.spec.ts:28:1 › depois do primeiro acesso, o PDV recarrega com o servidor desligado e o resto não (4.0s)
  ✓  17 e2e/projeto.spec.ts:3:1 › a aplicação abre no navegador sem erro de script (448ms)
  ✓  18 e2e/sincronizacao.spec.ts:26:1 › o PDV envia a fila local e guarda o estado que o servidor devolve, mesmo no reenvio (13.2s)
  ✓  19 e2e/sincronizacao.spec.ts:51:1 › evento de outra loja ou de outra pessoa fica guardado no aparelho: não conta nem sobe nesta sessão (7.8s)
  ✓  20 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema claro, no computador (3.8s)
  ✓  21 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema claro, no celular (4.1s)
  ✓  22 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema escuro, no computador (3.6s)
  ✓  23 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema escuro, no celular (3.7s)
  ✓  24 e2e/telas.spec.ts:98:1 › todo par de texto e fundo tem contraste de pelo menos 4,5:1 nos dois temas (1.3s)
  ✓  25 e2e/telas.spec.ts:108:1 › o tema escolhido fica guardado por pessoa e vale antes de o JavaScript carregar (11.5s)
  ✓  26 e2e/telas.spec.ts:179:1 › sem preferência de movimento, menu, gaveta e menus suspensos se deslocam (5.4s)
  ✓  27 e2e/telas.spec.ts:189:1 › com menos movimento, nada se desloca, escala ou muda de largura: só esmaece ou troca de cor (4.6s)
  ✓  28 e2e/telas.spec.ts:202:1 › sair com venda a sincronizar pede confirmação, com o foco no botão seguro (8.3s)
  ✓  29 e2e/telas.spec.ts:225:1 › o Painel mostra esqueleto enquanto carrega os avisos e os primeiros passos com progresso (2.6s)
  29 passed (2.4m)
Suíte completa passou.
saida=0
```

Resultado: 57 testes Rust e 29 de navegador passando, 0 falhas.
