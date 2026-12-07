# Rotas e páginas — <nome do projeto>

O que liga o backend ao frontend: para cada rota, qual handler responde, qual página React é exibida e que dados ela recebe. Atualize na mesma história em que a rota ou as props mudam.

Tipos TypeScript das props: escritos à mão em `resources/js/types/`, espelhando as structs Rust; protegidos pelo teste:

Para fases 0 e 1, o mapa deve conter nome e tipo de cada prop. Para qualquer entidade de loja, documente como a rota identifica a loja e quais perfis podem acessar; negar acesso a outra loja retorna 404 por padrão.

## Convenções
| Assunto | Decisão |
|---|---|
| Formato de datas e fuso horário | |
| Valores monetários | |
| Paginação (formato nas props) | |
| Erros de validação (como chegam à página) | |
| Mensagens de retorno após uma ação | |
| Dados compartilhados com todas as páginas | usuário logado, permissões, ... |
| Nomes de páginas e de props (estilo) | |
| Resposta quando não autenticado / sem permissão / não encontrado | |

## Rotas que exibem páginas
| Método e caminho | Handler | Página (`resources/js/pages/...`) | Props (nome: tipo) | Perfis | Requisitos |
|---|---|---|---|---|---|

## Rotas de ação (formulários e comandos)
| Método e caminho | Handler | Entrada validada (campos) | Em caso de sucesso | Em caso de erro | Perfis | Requisitos |
|---|---|---|---|---|---|---|

## API JSON para consumidores externos
Existe? não / sim (quem consome: )
Se sim: documentada em `docs/api/openapi.yaml`, versão: , autenticação:

## Histórico
| Data | Rota ou página | Mudança | História |
