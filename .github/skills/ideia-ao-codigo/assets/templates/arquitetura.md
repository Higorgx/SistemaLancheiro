# Arquitetura — <nome do projeto>

Referente ao PRD v<x.y> · Data: AAAA-MM-DD

## 1. Visão geral
<diagrama simples: navegador → aplicação Laravel Rust (páginas React via Inertia) → banco; serviços externos>

## 2. Decisões
### D-01 [D] <título>
Decisão: · Motivo: · Alternativas descartadas e por quê: · Requisitos atendidos: · Data e quem aprovou:

### Integrações
| Integração | Provedor | Teste sem custo | Quem abre a conta | Provedor falso |
|---|---|---|---|---|

## 3. Laravel Rust
- Versão do framework: · Versão do Rust: · Documentação consultada em:
- Risco de beta aceito por: · em:
- Convenções confirmadas na documentação (com link): criação do projeto, estrutura, rotas, handlers, validação, models, migrations, Inertia, testes, comandos
- Divergências encontradas em relação a `references/laravel-rust.md`, seção 3:

## 4. Frontend (Inertia + React + TypeScript + Vite + Tailwind)
- Versões: · O que veio configurado e o que foi acrescentado:
- Tipos das props: gerados / escritos e testados
- Bibliotecas adicionais e justificativa: · Estratégia de testes:
- Sistema de design: `docs/design.md` (direção visual, tokens, temas, molduras, telas principais)

## 5. Modelo de domínio
| Entidade | Atributos principais | Relacionamentos | Regras que guarda |
|---|---|---|---|

## 6. Banco de dados
Escolha: · Compatibilidade confirmada em: · Consistência: · Integridade: · Desempenho: · Operação: · Custo:

## 7. Autenticação e autorização
Mecanismo: · Login, encerramento e expiração: · CSRF: · Como usuário e permissões chegam às páginas: · Aplicação da matriz de permissões:

## 8. Rotas e páginas
Convenções e mapa: `docs/rotas-e-paginas.md`
API JSON para consumidores externos: não / sim (quem consome, motivo)

## 9. Estrutura do projeto
<árvore de diretórios confirmada, com a responsabilidade de cada camada>

## 10. Ambientes, variáveis, pipeline e deploy
| Ambiente | Endereço | Banco | Finalidade |
|---|---|---|---|

Variáveis de ambiente (arquivo de exemplo versionado, sem segredos):
Pipeline (formatação, lint, testes Rust, verificação e compilação do frontend):
Deploy:

## 11. Observabilidade
Logs: · Erros: · Métricas mínimas:

## 12. Custos estimados
| Item | Lançamento | Em um ano |
|---|---|---|

## 13. Riscos técnicos
| Id | Risco | Como será reduzido | Fase |
|---|---|---|---|

## 14. Pendências
