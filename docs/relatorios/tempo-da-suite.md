# Tempo da suíte

Medição e otimização da suíte, pedidas pelo usuário em 08/12/2026, antes da H48. Nenhum teste foi removido, pulado ou enfraquecido: eram 204 testes Rust e 57 de navegador antes; agora são 204 e 65. Os 8 de navegador a mais vêm da divisão dos 4 testes longos de aparência em 12 partes, com as mesmas verificações e capturas.

Máquina: 12 núcleos, 31 GB de memória. Tempos de `scripts/suite.sh`, que agora mostra o tempo de cada etapa no fim; o tempo de cada teste de navegador fica em `test-results/tempos.json`. As duas medições partem de uma mudança no código do aplicativo (`touch src/lib.rs`), como numa história.

## Resultado

| Etapa | Antes | Depois |
|---|---:|---:|
| `cargo fmt --check` | 1 s | 1 s |
| Compilação dos testes Rust | 33 s | 13 s |
| Testes Rust | 42 s | 8 s |
| Verificação de tipos do frontend | 14 s | 5 s |
| Lint e formatação do frontend | 4 s | 4 s |
| Build do Vite | 8 s | 6 s |
| Testes de navegador | 421 s | 115 s |
| **Suíte completa** | **523 s** | **152 s** |

Conjunto rápido (`scripts/rapido.sh`): 27 s depois de mudar o aplicativo, 19 s depois de mudar só um teste, 14 s sem mudança.

Metas: suíte completa abaixo de 5 minutos (152 s) e conjunto rápido abaixo de 1 minuto (27 s), cumpridas. Testes de navegador abaixo de 2 minutos: cumprida por pouco, com 115, 117 e 118 s nas três rodadas finais seguidas, todas passando.

## Dois conjuntos

- **Rápido, por história:** `scripts/rapido.sh`. Formatação, testes Rust de unidade e de integração (que compilam tudo, como o `cargo check`) e verificação de tipos do frontend. Aceita um filtro dos testes Rust (`scripts/rapido.sh clientes`). A história roda também o próprio teste de navegador (`npx playwright test e2e/x.spec.ts`).
- **Completo, no fim da fase:** `scripts/suite.sh`. O conjunto rápido mais lint, build do Vite e todos os testes de navegador, com as capturas de tela.

## Os 15 testes mais lentos

Antes, todos de navegador, um processo só (os Rust mais lentos levavam menos de 3 s):

| Tempo | Arquivo | Teste |
|---:|---|---|
| 32,9 s | telas.spec.ts | login, Painel e PDV no tema claro, no celular |
| 26,5 s | telas.spec.ts | login, Painel e PDV no tema escuro, no computador |
| 24,9 s | telas.spec.ts | login, Painel e PDV no tema escuro, no celular |
| 21,6 s | telas.spec.ts | login, Painel e PDV no tema claro, no computador |
| 16,1 s | falha-impressao.spec.ts | a falha de impressão avisa no PDV e volta para a fila com "Tentar de novo" |
| 13,4 s | sincronizacao.spec.ts | o PDV envia a fila local e guarda o estado que o servidor devolve, mesmo no reenvio |
| 12,8 s | telas.spec.ts | o tema escolhido fica guardado por pessoa e vale antes de o JavaScript carregar |
| 12,0 s | pix.spec.ts | H101: Pix sem chave fica desativado; com chave, o QR Code aparece sem internet e lê o código do Rust |
| 10,0 s | pdv.spec.ts | H35 CA1: produto que fica indisponível depois de carregado não entra, e o pedido aberto continua |
| 9,9 s | pix.spec.ts | o proprietário cadastra a chave Pix com a senha de novo |
| 9,7 s | caixa.spec.ts | H38: recebe pelo teclado em cartão e dinheiro, mostra o troco; sem caixa aberto não recebe |
| 9,6 s | impressoras.spec.ts | documentos ainda não gerados aparecem desativados com a etapa em que chegam |
| 9,2 s | clientes.spec.ts | H47: cadastra cliente com máscara e mostra o erro no campo inválido |
| 9,1 s | pdv.spec.ts | H34: a cozinha, no tema escuro, mostra os pedidos do mais antigo para o mais novo e "Pronto" tira da fila |
| 9,0 s | telas.spec.ts | sair com venda a sincronizar pede confirmação, com o foco no botão seguro |

Depois, navegador com 6 processos ao mesmo tempo. Cada teste demora mais que sozinho, porque a máquina está ocupada, mas os 6 processos terminam juntos, com 96 a 101 s de testes cada:

| Tempo | Arquivo | Teste |
|---:|---|---|
| 23,1 s | pdv.spec.ts | H35 CA1: produto que fica indisponível depois de carregado não entra, e o pedido aberto continua |
| 22,9 s | telas.spec.ts | login, Painel e retaguarda no tema claro, no computador |
| 21,9 s | telas.spec.ts | login, Painel e retaguarda no tema claro, no celular |
| 20,0 s | telas.spec.ts | login, Painel e retaguarda no tema escuro, no computador |
| 19,5 s | falha-impressao.spec.ts | a falha de impressão avisa no PDV e volta para a fila com "Tentar de novo" |
| 19,1 s | atualizacao-versao.spec.ts | com venda pendente a versão nova espera; com a fila vazia ela entra |
| 16,5 s | telas.spec.ts | login, Painel e retaguarda no tema escuro, no celular |
| 15,8 s | telas.spec.ts | PDV recebendo em Pix no tema claro, no computador |
| 15,1 s | telas.spec.ts | PDV recebendo em Pix no tema claro, no celular |
| 14,9 s | pix.spec.ts | H101: Pix sem chave fica desativado; com chave, o QR Code aparece sem internet e lê o código do Rust |
| 14,2 s | sincronizacao.spec.ts | o PDV envia a fila local e guarda o estado que o servidor devolve, mesmo no reenvio |
| 13,6 s | telas.spec.ts | PDV recebendo em Pix no tema escuro, no computador |
| 12,8 s | impressoras.spec.ts | documentos ainda não gerados aparecem desativados com a etapa em que chegam |
| 12,5 s | caixa.spec.ts | H38: recebe pelo teclado em cartão e dinheiro, mostra o troco; sem caixa aberto não recebe |
| 12,4 s | telas.spec.ts | o tema escolhido fica guardado por pessoa e vale antes de o JavaScript carregar |

Testes Rust mais lentos, depois (167 de integração no mesmo processo, em paralelo):

| Tempo | Teste |
|---:|---|
| 1,58 s | permissoes::cada_rota_de_loja_responde_403_a_quem_nao_tem_permissao |
| 1,05 s | caixa_atribuido::vendedor_so_opera_o_caixa_que_abriu |
| 1,04 s | cruzamento_lojas::sql_direto_da_loja_a_nao_le_nem_altera_nem_apaga_a_loja_b |
| 0,85 s | pix_pela_chave::pix_nao_confirmado_fica_pendente_e_confirma_pela_fila_sem_duplicar |
| 0,73 s | grupos_de_opcoes::grupo_invalido_impede_publicar |
| 0,72 s | combos::combo_so_aceita_produtos_comuns_da_loja |
| 0,69 s | estacoes::cada_estacao_recebe_so_os_seus_itens |
| 0,66 s | categorias::proprietario_e_gerente_criam_editam_e_ordenam |
| 0,66 s | documentos_por_ponto::so_o_documento_ativo_vai_para_a_fila |
| 0,65 s | impressoras::so_proprietario_e_gerente_editam_impressoras |
| 0,65 s | estacoes::estacao_sem_impressora_segura_a_comanda |
| 0,64 s | grupos_de_opcoes::grupo_obrigatorio_e_opcional_com_opcoes_pagas_e_gratis |
| 0,64 s | sync_catalogo::toda_alteracao_de_catalogo_aumenta_a_versao |
| 0,64 s | grupos_de_opcoes::so_quem_edita_produtos_e_so_na_propria_loja |
| 0,62 s | documentos_por_ponto::cada_documento_liga_e_desliga_sozinho |

## Espera de tempo fixo

Antes: 1 teste de navegador. "O Painel mostra esqueleto enquanto carrega os avisos" atrasava a resposta dos avisos em 800 ms para dar tempo de ver o esqueleto. Nenhum usava `waitForTimeout`.

Depois: nenhum. A resposta dos avisos fica retida até o esqueleto aparecer e só então segue. As únicas pausas que sobraram são intervalos de consulta enquanto se espera uma condição: o servidor próprio responder ou parar (`e2e/servidor.ts`, a cada 100 ms) e os servidores da suíte subirem (`scripts/servidor-e2e.sh`, a cada 100 ms).

## O que mudou

Testes de navegador:

- **Paralelo com estado próprio:** 6 processos do Playwright (`E2E_PROCESSOS` muda a quantidade). Cada processo tem o próprio servidor, na porta 8100 + índice, e o próprio banco, `lancheiro_e2e_<índice>` (`e2e/base.ts`). O servidor próprio dos testes que desligam o servidor fica na porta 8200 + índice, com o mesmo banco. Com 8 processos o tempo foi o mesmo (108 s contra 107 s), então ficaram 6.
- **Servidor uma vez por suíte:** `scripts/servidor-e2e.sh` sobe os 6 servidores uma vez para a suíte toda. Só os dois testes que precisam desligar o servidor (`pdv-offline` e `atualizacao-versao`) sobem um servidor deles.
- **Login uma vez por perfil:** `entrar` (`e2e/ajuda.ts`) entra pela tela na primeira vez em cada processo e depois reaproveita os cookies da sessão. Volta à tela se a sessão tiver sido encerrada. Quem tem mais de uma loja (o contador) sempre passa pela tela, porque a loja escolhida fica na sessão. Os testes de login usam `entrarPelaTela` ou preenchem a tela eles mesmos. Envios do formulário de login: de 47 para 20 por rodada.
- **Senhas com custo baixo:** o servidor dos testes de navegador usa `BCRYPT_ROUNDS=4`, como os testes Rust. Com o custo 12 do `.env`, cada login levava 1,2 s no build de depuração.
- **Animações desligadas:** `e2e/base.ts` zera a duração de animações e transições e emula menos movimento. Os dois testes que conferem movimento ligam as animações com `test.use({ animacoes: true })`.
- **Capturas só nos testes de aparência:** só `telas.spec.ts` grava capturas, nos dois temas e nos dois tamanhos. A captura avulsa de `impressoras.spec.ts` saiu; a tela Impressoras já é capturada em `telas.spec.ts`. A imagem que o `pix.spec.ts` tira do QR Code serve para ler o código, não para o relatório.
- **Testes de aparência divididos:** cada combinação de tema e tamanho tinha um teste de 21 a 33 s, todos no mesmo processo. Com 4 processos, um deles somava 209 s, enquanto os outros ficavam entre 65 e 83 s. Agora cada combinação tem três partes independentes (retaguarda; produto, PDV, cozinha e caixa; PDV recebendo em Pix), que se dividem entre os processos.

Banco de dados:

- **Banco modelo:** os testes de navegador migram e semeiam `lancheiro_e2e_modelo` uma vez. O banco de cada processo é uma cópia dele (`CREATE DATABASE ... TEMPLATE`).
- **Testes Rust em transação:** o framework já fazia o que foi pedido (`refresh_database` em `src/testing.rs`). Cada teste roda numa transação desfeita no fim, sobre cópias do banco migradas uma vez por compilação.

Compilação e execução:

- **Um binário para os testes de integração Rust:** eram 45 binários de cerca de 165 MB, cada um ligado separadamente. Agora é um só, em `tests/integracao/` (`main.rs` declara os módulos). Para filtrar: `cargo test clientes::`.
- **Dependências com otimização leve:** `opt-level = 1` só para as dependências no build de depuração (`Cargo.toml`). O código do aplicativo continua sem otimização e compila tão rápido quanto antes. A recompilação das dependências levou 6,3 minutos uma vez; depois, elas só recompilam quando mudam. Ganhos: compilação dos testes de 21 para 12 s, testes Rust de 12 para 8 s e testes de navegador de cerca de 133 para 107 s. Não é build de release.
- **Compilação uma vez por rodada:** a suíte compila os testes antes de rodá-los (`cargo test --no-run`). O `cargo build` do servidor dos testes de navegador encontra o binário pronto.
- **Testes Rust em paralelo:** o executor padrão do Rust usa uma linha por núcleo (12) no binário único. Cada linha pega uma cópia própria do banco.
- **Verificação de tipos incremental:** `tsc --noEmit --incremental`, com o cache em `node_modules/.cache`. De 14 para 4 a 5 s; 8,5 s com o cache vazio.

## Estado compartilhado que o paralelo revelou

Corrigido no teste, sem tirar nenhum do paralelo:

1. **Chave Pix:** a captura do PDV recebendo em Pix usava a chave que `pix.spec.ts` cadastra na Lancheria do Zé. Agora ela cria uma loja própria e cadastra a própria chave.
2. **Manifesto do Vite:** `atualizacao-versao.spec.ts` alterava `public/build/manifest.json`, lido por todos os servidores. Os outros processos recebiam 409 (versão nova) e recarregavam a página no meio do teste, o que derrubou `clientes.spec.ts`. Agora o servidor próprio desse teste usa uma raiz só dele (`APP_BASE_PATH`), com links para o projeto e uma cópia do manifesto, e o teste muda só a cópia.
3. **Esqueleto do Painel com o service worker:** quando o service worker já controlava a página, a carga dos avisos passava por ele e escapava da rota que a segura. O teste não é sobre o service worker e agora roda com ele bloqueado (`serviceWorkers: 'block'`).
4. **Teste de aparência estourando o tempo:** "tema escuro, no celular" passava do limite de 30 s com a máquina ocupada. Foi resolvido pela divisão em três partes.

Os arquivos que caem no mesmo processo ainda dividem a Lancheria do Zé daquele banco (C-011). Teste novo continua em loja própria.

## Decisões

- **[A] `cargo-nextest`:** não foi instalado. Pela instalação de usuário (`cargo install`), ele compilaria do crates.io em alguns minutos. Com o binário único, o executor padrão roda os 167 testes de integração em cerca de 6 s, num processo só. O nextest abre um processo por teste, e cada processo subiria o aplicativo e pegaria uma cópia do banco, o que somaria tempo em vez de tirar. Alternativa: adotar se o número de testes crescer a ponto de a execução passar de 30 s.
- **[A] 6 processos de navegador:** 4 ficaram desequilibrados e 8 não ganharam tempo. A quantidade muda com `E2E_PROCESSOS`.
- **[A] Otimização leve nas dependências:** custa uma recompilação longa quando uma dependência muda (6,3 minutos na primeira). Alternativa: voltar a `opt-level = 0` e aceitar testes de navegador perto de 133 s.

## O que impede ir além

- Os testes de navegador ficaram em 115 s, perto do limite de 2 minutos. A máquina satura com 6 Chromes e 6 servidores: a soma do tempo dos testes subiu de cerca de 400 s para 590 s.
- O teste mais longo, "H35 CA1" (23 s com a máquina ocupada), e as três partes de retaguarda nos testes de aparência (16 a 23 s) seguram o fim da rodada.
- O próximo ganho viria de encurtar esses testes, sem tirar verificação, ou de usar o build de release do servidor nos testes de navegador. O release só é feito no fim da fase, pela regra de compilação.

## Rodada de 2026-12-09: de volta a perto de 3 minutos, sem tirar teste

Pedido do usuário: a suíte voltou a 258 s; trazer a etapa do navegador para cerca de 2 minutos sem tirar teste.

Medido (etapa do navegador, 6 processos):

| Rodada | Testes | Etapa | Soma do tempo dos testes |
|---|---|---|---|
| Fechamento da F10 (19:03) | 106 | 260 s | — |
| Arquivos em loja própria em paralelo (19:31) | 107 | 256 s | 1.360 s |
| `lojaPropria` por formulário (19:37) | 107 | 224 s | 1.223 s |
| Mesma, com 8 processos (19:41) | 107 | 217 s | 1.580 s |
| Suíte completa com as três mudanças (19:46) | 107 | 205 s | 1.076 s |

O que mudou:
- **Arquivos em loja própria rodam em paralelo** (`test.describe.configure({ mode: 'parallel' })`): `estoque`, `operacao-sem-internet`, `financeiro`, `clientes`, `atualizacao-versao` e `mesas`. Antes, `estoque.spec.ts` somava 173 s num processo só, mais que a média dos processos. Os servidores próprios usam uma porta por processo (`e2e/servidor.ts`), então não se cruzam. Depois disso, os 6 processos terminaram entre 222 e 243 s: sem gargalo, o limite passou a ser a soma.
- **`lojaPropria` por formulário:** cadastro, categoria e produto vão pelos mesmos formulários das telas, com a sessão e o token anti-CSRF do navegador, sem desenhar as telas (de 2,3 a 3,7 s para 0,8 a 1,2 s; 39 chamadas). As telas de cadastro, categoria e produto seguem com os próprios testes.
- **Servidor próprio sem `cargo build`:** os testes que desligam o servidor sobem outro com `E2E_SEM_MIGRAR`; o script rodava o `cargo build` a cada subida (1,6 s com a máquina parada), embora o binário já estivesse pronto.

O que impede os 2 minutos:
- A máquina divide os 12 núcleos com o antivírus (Bitdefender, cerca de 180% de CPU durante a suíte) e com 7 servidores NestJS de outro projeto em modo `--watch` (cerca de 150%). A carga média ficou entre 33 e 46 durante as rodadas.
- Cada teste custa cerca de 1,7 vez o que custava na otimização da Fase 6 (soma de 590 s para 90 testes; agora 1.076 s para 107). O servidor responde em 3 ms; o tempo está no Chrome.
- Mais processos não ajudam: com 8, a soma subiu para 1.580 s e a etapa ficou igual.
- O que resta sem tirar teste: excluir do antivírus as pastas do projeto (`target/`, `node_modules/`, o perfil temporário do Chrome) e parar os servidores de outro projeto durante a suíte. As duas coisas dependem do usuário. Com a máquina como estava na Fase 6, a soma de 1.076 s em 6 processos daria perto de 2 minutos.
