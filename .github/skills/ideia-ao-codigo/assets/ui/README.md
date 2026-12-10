# Componentes de partida

Peças de tela que todo sistema de negócio repete, tiradas do piloto e limpas da identidade dele. Elas trazem comportamento e acessibilidade prontos (rótulo ligado ao campo, foco no primeiro erro, selo com palavra, confirmação com foco no botão seguro, lista com busca e paginação). A identidade visual não vem daqui: vem dos tokens, escritos a partir de `docs/design.md` (`references/design-de-interface.md`).

Use na fase 0, depois que `docs/design.md` estiver aprovado.

## Arquivos

| Arquivo | Vai para | O que traz |
|---|---|---|
| `tokens.css` | `resources/css/`, importado logo depois de `@import "tailwindcss"` | Tokens por papel, dois temas, movimento reduzido, foco visível. Escalas padrão do Tailwind desligadas. **Os valores são neutros: troque todos pelos de `docs/design.md`** |
| `ui.tsx` | `resources/js/components/` | `Botao` (com atalho escrito), `Campo`, `FocoNoPrimeiroErro`, `Selo`, `Aviso`, `Carregando`, `Esqueleto`, `CabecalhoPagina`, `PularParaConteudo`, `Vazio` |
| `lista.tsx` | `resources/js/components/` | Lista da retaguarda: busca, ordenação com `aria-sort`, "1–20 de 134", vazio com próximo passo e busca sem resultado com "Limpar busca" |
| `retorno.tsx` | `resources/js/components/` | `avisar()` e `AvisosRapidos` (sucesso some, erro fica) e `Confirmacao` de ação destrutiva |
| `filtro-de-periodo.tsx` | `resources/js/components/` | Datas "de" e "até" na query da rota |
| `tema.ts` | `resources/js/` | Claro, escuro ou sistema por pessoa neste aparelho, cor da barra do navegador, menu recolhido lembrado |
| `formatos.ts` | `resources/js/` | Moeda em centavos, data, hora, telefone, CPF e CNPJ em pt-BR; texto de preço para centavos |
| `imagem.ts` | `resources/js/` | Reduz a foto no aparelho antes de enviar |

Dependências: `@radix-ui/react-dialog`, `@radix-ui/react-toast` e `lucide-react` (só `retorno.tsx`). Os caminhos `@/` seguem o alias do projeto criado pelo framework.

Molduras (barra superior, menu lateral, tela cheia da operação) e navegação ficam de fora: dependem dos perfis e dos grupos do menu de cada produto. Siga `design-de-interface.md`.

## Tema sem piscar

O tema precisa estar no `<html>` antes da primeira pintura. Ponha no `<head>` do documento principal (`resources/views/`), antes do Vite:

```html
<script>
    try {
        var pessoa = localStorage.getItem('app.usuario');
        var tema = (pessoa && localStorage.getItem('app.tema.' + pessoa)) || 'sistema';
        if (tema === 'sistema') tema = matchMedia('(prefers-color-scheme: dark)').matches ? 'escuro' : 'claro';
        document.documentElement.dataset.tema = tema;
    } catch (erro) {}
</script>
<meta name="theme-color" content="#f6f5f2" />
```

Troque o prefixo `app.` pelo nome do produto, aqui e em `tema.ts`.

## Lista: o lado do servidor

`lista.tsx` espera duas props da página: `pagina`, o Paginator do Laravel Rust serializado, e `filtro`, com `busca`, `ordem` e `direcao`. No handler `index` do recurso:

1. Leia o filtro da query com uma struct de query do framework, de forma que um parâmetro inválido seja ignorado em vez de quebrar a página (`requests.md`, "query string input").
2. Aceite em `ordem` só nomes de uma lista fechada (um `enum`), traduzidos para a coluna. Nunca monte `ORDER BY` com o texto que veio da query.
3. Aplique a busca nos campos que o rótulo da busca promete, ordene sempre com um desempate estável (por exemplo, o `id`) e pagine com `paginate(20)` seguido de `with_query_string()`, para a página 2 manter a busca e a ordem (`pagination.md`).
4. Devolva `pagina` e `filtro` como props e acrescente os dois em `docs/rotas-e-paginas.md`.

Confirme cada nome na documentação da versão instalada (`laravel-rust.md`, regra de validação documental). No piloto, as listas foram feitas com `LIMIT` à mão, sem total nem página, e a busca existia em 3 de 45 telas.

Teste de integração mínimo por lista: a busca acha o registro certo e esconde o outro; a ordem pedida vem na ordem; a página 2 mantém a busca; `ordem` desconhecida não dá erro.
