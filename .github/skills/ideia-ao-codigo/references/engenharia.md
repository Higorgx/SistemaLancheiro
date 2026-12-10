# Princípios de engenharia

Valem para o projeto inteiro, Rust e React. O objetivo é código que a próxima pessoa (ou o próximo agente) entende e altera sem medo. Quando um princípio, aplicado ao pé da letra, deixar o código mais difícil de entender, o objetivo vence.

## Princípios

| Princípio | Na prática |
|---|---|
| Responsabilidade única | Cada módulo, tipo ou função tem um motivo para mudar. Se a descrição precisa de "e", provavelmente são dois |
| Aberto/fechado | Comportamento novo entra por extensão quando já existe variação real. Não crie pontos de extensão para variações imaginadas |
| Substituição | Implementações de uma interface cumprem o que ela promete, sem surpresas |
| Segregação de interfaces | Interfaces pequenas, voltadas a quem as usa |
| Inversão de dependência | Regras de negócio não dependem de detalhes (banco, HTTP, serviços externos); dependem de interfaces |
| Separação de responsabilidades | Entrada/saída, regra de negócio e persistência em lugares distintos |
| Baixo acoplamento, alta coesão | O que muda junto fica junto; o que muda separado se conhece pouco |

## Clean Architecture, quando aplicável

Aplique a separação em camadas onde há regra de negócio que merece ser testada sem banco e sem HTTP. Em um cadastro simples, um controlador que valida e persiste é o desenho certo; envolver isso em caso de uso, repositório e entidade de domínio só acrescenta arquivos. Parta da estrutura que o framework propõe e extraia camadas quando a regra crescer.

## Código

- Nomes que dizem o que a coisa é ou faz, no vocabulário do domínio usado no PRD.
- Funções curtas, com um nível de abstração.
- Duplicação: tolere a segunda ocorrência, extraia na terceira, e só se as três mudarem pelo mesmo motivo. Abstração errada custa mais que duplicação.
- Sem código morto, sem comentário que repete o código. Comentário explica o porquê quando ele não é óbvio.
- Sem abstração prematura: nada de interface com uma única implementação "para o futuro", salvo na fronteira com serviço externo (onde ajuda a testar).

## Erros

- Todo erro é tratado ou propagado de propósito. Em Rust, use o sistema de tipos para isso; nada de encerrar o processo em caminho de produção.
- Erros de domínio (regra violada) são distintos de erros de infraestrutura (banco fora do ar) e chegam ao usuário de formas diferentes, conforme as convenções de `docs/rotas-e-paginas.md`.
- O usuário recebe mensagem útil e sem detalhe interno; o log recebe o detalhe.

## Validação e segurança

- Toda entrada externa é validada no backend, mesmo que a página já valide.
- Autorização verificada no backend em toda operação, com base na matriz de permissões.
- Segredos fora do repositório; arquivo de exemplo de variáveis versionado sem valores reais.
- Consultas parametrizadas; nenhuma montagem de SQL por concatenação.
- Dados pessoais: colete o mínimo, registre a base legal exigida pelo PRD, não escreva dado sensível em log.
- Dependências com versões fixadas e verificação de vulnerabilidades no pipeline.
- Limite de tentativas em login e em endpoints caros.

## Várias empresas no mesmo banco

Quando o sistema atende várias empresas (multi-tenant), o vazamento entre elas é o defeito mais grave possível. Duas barreiras: um ponto único no código que define a empresa de cada operação, e RLS no PostgreSQL. Armadilhas vistas no piloto:

- O dono da tabela ignora a RLS. A aplicação usa um papel que não é dono, sem `BYPASSRLS`, e toda tabela de empresa tem `FORCE ROW LEVEL SECURITY`.
- A empresa da sessão vai por `set_config('app.empresa', $1, true)`, que vale só dentro da transação: toda consulta de empresa roda em transação.
- A política lê `current_setting('app.empresa')` sem o parâmetro de tolerância. Sem empresa definida, a consulta dá erro em vez de devolver linhas.
- Fila, agendador e webhook definem a empresa a partir de dado gravado pelo servidor (o payload do job, a credencial do webhook), nunca do que o cliente mandou.
- Telas que precisam ver todas as empresas (login, troca de empresa, administração da plataforma) usam outro papel, que não lê dados de negócio.
- Um teste tenta ler, alterar, apagar e mover registros da empresa B estando na A, em toda tabela. Outro teste falha se existir tabela com a coluna de empresa fora dessa lista.

## Testes

- Cada critério de aceite tem ao menos um teste automático que falha se o comportamento quebrar.
- Regra de negócio: teste de unidade. Rota: teste de integração que passa por validação, autorização e banco e confere a página e as props. Fluxo de usuário: ponta a ponta.
- Teste de correção de defeito é escrito antes da correção e precisa falhar primeiro.
- Testes independentes entre si e repetíveis.
- **Testes isolados do ambiente de desenvolvimento.** A suíte lê um arquivo de ambiente próprio (por exemplo, `.env.testing`) e para se ele faltar, em vez de cair no `.env`. Credenciais externas são zeradas por cima, e um teste falha se a suíte puder usar e-mail, pagamento, nota fiscal ou mensagem reais. No piloto, testes de navegador herdaram o `.env` e tentaram mandar e-mail de verdade.
- **Teste com o papel de banco real.** Teste que roda como dono das tabelas não pega permissão faltando. No piloto, só o teste de navegador, rodando com o papel da aplicação, achou uma tabela sem permissão de escrita.
- **Sem espera de tempo fixo** em teste de navegador: espere pelo estado da tela. Custo de senha baixo no ambiente de teste, ou cada login vira segundos.

### Teste que passa pelo motivo errado

Foi o defeito mais encontrado nas revisões do piloto (cerca de 21 casos). Um teste assim dá confiança falsa, o que é pior que não ter teste. Padrões a recusar:

| Padrão | Por que engana | Faça assim |
|---|---|---|
| `assert_ne!(status, 429)` ou "não deu erro X" | Passa com 500, 404 ou redirecionamento | Confira o status exato esperado e o efeito no banco |
| Conferir o que o banco já garante (`created_at IS NOT NULL`, chave existe) | Passa mesmo com a regra quebrada | Confira o valor que a regra calcula |
| Texto que casa com outro (`"0 vendas"` dentro de `"10 vendas"`) | Passa com o número errado | Compare o elemento inteiro ou use um identificador |
| Lista vazia como resultado esperado de filtro | Passa se a consulta não retorna nada por erro | Crie um registro que deve aparecer e outro que não deve |
| Testar a função isolada sem o caminho de produção | A função funciona, mas nada a chama | Um teste de integração passa pela rota, pelo job ou pelo agendamento real |

### Código sem chamador

Toda função de regra, job, fila ou tarefa agendada nova precisa de um caminho de produção exercitado por teste: a rota que a chama, o agendamento registrado, o evento que dispara o job. No piloto, o cálculo de preço do combo e a divisão da conta existiam só nos testes de unidade, e a fila de envio de WhatsApp nunca foi agendada; tudo passava.

## Documentação

- `README.md`: o que é, como rodar, como testar, como fazer deploy.
- `docs/decisoes.md`: decisões e motivos, em ordem cronológica.
- `docs/erros.md`: sintoma, causa, correção.
- O PRD não é copiado para dentro do código; é referenciado.

## Revisão antes de fechar uma história

- Faz o que o critério de aceite pede, e só isso?
- Os testes cobrem o critério e os erros previstos? Algum passaria pelo motivo errado?
- O código novo tem chamador real em produção (rota, job disparado, agendamento registrado)?
- Dinheiro: valores em centavos inteiros, arredondamento único e documentado, trava contra operação dupla (estorno, baixa, numeração) com teste de concorrência.
- Alguém que não escreveu entende em uma leitura?
- Entrou alguma dependência? Está justificada em `decisoes.md`?
- Há entrada não validada, operação sem autorização ou segredo no código?
