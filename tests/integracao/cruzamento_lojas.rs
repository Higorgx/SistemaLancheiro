//! Cruzamento entre duas lojas (RN-01, RNF-02). Toda tabela de loja nova entra em `TABELAS`;
//! o último teste falha se o banco tiver tabela com `tenant_id` fora desta lista.

use crate::comum;

use app::models::Perfil;
use app::tenant::em_loja;
use comum::*;
use laravel::db::sqlx::AssertSqlSafe;
use laravel::db::{self, col, values};
use laravel::model::create;
use laravel::testing::prelude::*;

struct TabelaDeLoja {
    nome: &'static str,
    /// Insere uma linha da loja `$1`. Pode depender das linhas das tabelas anteriores da lista.
    inserir: &'static str,
}

const TABELAS: &[TabelaDeLoja] = &[
    TabelaDeLoja {
        nome: "perfis",
        inserir: "INSERT INTO perfis (tenant_id, nome, created_at, updated_at)
                  VALUES ($1, 'Perfil de cruzamento', now(), now())",
    },
    TabelaDeLoja {
        nome: "vinculos_loja_usuario",
        inserir: "INSERT INTO vinculos_loja_usuario (tenant_id, usuario_id, perfil_id, created_at, updated_at)
                  VALUES ($1, $2, (SELECT max(id) FROM perfis), now(), now())",
    },
    TabelaDeLoja {
        nome: "configuracoes_loja",
        inserir: "INSERT INTO configuracoes_loja (tenant_id, modelo, modulos, created_at, updated_at)
                  VALUES ($1, 'so_delivery', '{}', now(), now())",
    },
    TabelaDeLoja {
        nome: "convites",
        inserir: "INSERT INTO convites (tenant_id, email, perfil_id, token_hash, expira_em, convidado_por, created_at, updated_at)
                  VALUES ($1, 'cruzamento@loja.test', (SELECT max(id) FROM perfis), md5(random()::text) || md5(random()::text),
                          now() + interval '1 day', $2, now(), now())",
    },
    TabelaDeLoja {
        nome: "auditorias",
        inserir: "INSERT INTO auditorias (tenant_id, acao, usuario_id, autorizador_id, motivo, created_at, updated_at)
                  VALUES ($1, 'cancelamento', $2, $2,
                          'Auditoria de cruzamento', now(), now())",
    },
    TabelaDeLoja {
        nome: "categorias",
        inserir: "INSERT INTO categorias (tenant_id, nome, created_at, updated_at)
                  VALUES ($1, 'Categoria de cruzamento', now(), now())",
    },
    TabelaDeLoja {
        nome: "produtos",
        inserir: "INSERT INTO produtos (tenant_id, categoria_id, nome, preco_centavos, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM categorias), 'Produto de cruzamento', 1000, now(), now())",
    },
    TabelaDeLoja {
        nome: "grupos_de_opcoes",
        inserir: "INSERT INTO grupos_de_opcoes (tenant_id, produto_id, nome, minimo, maximo, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM produtos), 'Grupo de cruzamento', 1, 1, now(), now())",
    },
    TabelaDeLoja {
        nome: "opcoes",
        inserir: "INSERT INTO opcoes (tenant_id, grupo_id, nome, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM grupos_de_opcoes), 'Opção de cruzamento', now(), now())",
    },
    TabelaDeLoja {
        nome: "itens_do_combo",
        inserir: "INSERT INTO itens_do_combo (tenant_id, combo_id, produto_id, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM produtos), (SELECT max(id) FROM produtos), now(), now())",
    },
    TabelaDeLoja {
        nome: "versoes_do_catalogo",
        inserir: "INSERT INTO versoes_do_catalogo (tenant_id, versao, updated_at) VALUES ($1, 1, now())
                  ON CONFLICT (tenant_id) DO UPDATE SET versao = versoes_do_catalogo.versao + 1",
    },
    TabelaDeLoja {
        nome: "agentes_impressao",
        inserir: "INSERT INTO agentes_impressao (tenant_id, nome, segredo_hash, created_at, updated_at)
                  VALUES ($1, 'Agente de cruzamento', repeat('0', 64), now(), now())",
    },
    TabelaDeLoja {
        nome: "documentos_impressao",
        inserir: "INSERT INTO documentos_impressao (tenant_id, tipo, conteudo, created_at, updated_at)
                  VALUES ($1, 'teste', 'Documento de cruzamento', now(), now())",
    },
    TabelaDeLoja {
        nome: "eventos_sincronizacao",
        inserir: "INSERT INTO eventos_sincronizacao (id, tenant_id, usuario_id, aparelho, sequencia, tipo, dados,
                      criado_no_aparelho_em, estado, created_at, updated_at)
                  VALUES (gen_random_uuid(), $1, $2, 'caixa-1', 1, 'teste', '{}',
                      now(), 'rejeitado', now(), now())",
    },
    TabelaDeLoja {
        nome: "catalogos_servidos",
        inserir: "INSERT INTO catalogos_servidos (tenant_id, versao, dados, created_at, updated_at)
                  VALUES ($1, 1, '{}', now(), now())",
    },
    TabelaDeLoja {
        nome: "vendas",
        inserir: "INSERT INTO vendas (tenant_id, uuid, numero, aparelho, usuario_id, catalogo_versao, total_centavos,
                      criada_no_aparelho_em, created_at, updated_at)
                  VALUES ($1, gen_random_uuid(), 'A-0001', 'caixa-1', $2, 1, 0,
                      now(), now(), now())",
    },
    TabelaDeLoja {
        nome: "itens_da_venda",
        inserir: "INSERT INTO itens_da_venda (tenant_id, venda_id, produto_id, nome, quantidade, preco_centavos,
                      created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM vendas), 1, 'Item de cruzamento', 1, 0, now(), now())",
    },
    TabelaDeLoja {
        nome: "caixas",
        inserir: "INSERT INTO caixas (tenant_id, usuario_id, aparelho, valor_inicial_centavos, aberto_em,
                      created_at, updated_at)
                  VALUES ($1, $2, 'caixa-1', 0, now(), now(), now())",
    },
    TabelaDeLoja {
        nome: "movimentos_do_caixa",
        inserir: "INSERT INTO movimentos_do_caixa (tenant_id, caixa_id, evento_id, tipo, valor_centavos, motivo,
                      usuario_id, feito_no_aparelho_em, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM caixas), gen_random_uuid(), 'sangria', 100, 'Cruzamento',
                      $2, now(), now(), now())",
    },
    TabelaDeLoja {
        nome: "pagamentos",
        inserir: "INSERT INTO pagamentos (tenant_id, venda_id, caixa_id, evento_id, parte, forma, valor_centavos,
                      recebido_centavos, usuario_id, feito_no_aparelho_em, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM vendas), (SELECT max(id) FROM caixas), gen_random_uuid(), 1,
                      'dinheiro', 100, 100, $2, now(), now(), now())",
    },
    TabelaDeLoja {
        nome: "conferencias_do_caixa",
        inserir: "INSERT INTO conferencias_do_caixa (tenant_id, caixa_id, forma, registrado_centavos,
                      conferido_centavos, diferenca_centavos, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM caixas), 'dinheiro', 100, 90, -10, now(), now())",
    },
    TabelaDeLoja {
        nome: "chaves_pix",
        inserir: "INSERT INTO chaves_pix (tenant_id, modo, tipo, chave, recebedor, cidade, created_at, updated_at)
                  VALUES ($1, 'chave', 'email', 'loja@ze.com.br', 'Lancheria do Ze', 'Porto Alegre', now(), now())",
    },
    TabelaDeLoja {
        nome: "impressoras",
        inserir: "INSERT INTO impressoras (tenant_id, nome, conexao, endereco, largura_mm, created_at, updated_at)
                  VALUES ($1, 'Térmica ' || gen_random_uuid(), 'rede', '192.168.0.50', 80, now(), now())",
    },
    TabelaDeLoja {
        nome: "pontos_de_impressao",
        inserir: "INSERT INTO pontos_de_impressao (tenant_id, ponto, impressora_id, created_at, updated_at)
                  VALUES ($1, 'cozinha', (SELECT max(id) FROM impressoras), now(), now())",
    },
    TabelaDeLoja {
        nome: "documentos_ativos",
        inserir: "INSERT INTO documentos_ativos (tenant_id, documento, created_at, updated_at)
                  VALUES ($1, 'sangria', now(), now())",
    },
    TabelaDeLoja {
        nome: "estacoes",
        inserir: "INSERT INTO estacoes (tenant_id, nome, impressora_id, created_at, updated_at)
                  VALUES ($1, 'Chapa ' || left(gen_random_uuid()::text, 8), (SELECT max(id) FROM impressoras), now(), now())",
    },
    TabelaDeLoja {
        nome: "clientes",
        inserir: "INSERT INTO clientes (tenant_id, nome, telefone, documento, created_at, updated_at)
                  VALUES ($1, 'Maria Cliente', '11987654321', '52998224725', now(), now())",
    },
    TabelaDeLoja {
        nome: "enderecos_de_cliente",
        inserir: "INSERT INTO enderecos_de_cliente (tenant_id, cliente_id, logradouro, numero, bairro, cidade, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM clientes), 'Rua do Cruzamento', '10', 'Centro', 'Porto Alegre', now(), now())",
    },
    TabelaDeLoja {
        nome: "acessos_do_cardapio",
        inserir: "INSERT INTO acessos_do_cardapio (tenant_id, telefone, codigo, cliente_id, pelo, valido_ate)
                  VALUES ($1, '11987654321', '123456', (SELECT max(id) FROM clientes), 'whatsapp',
                          now() + interval '10 minutes')",
    },
    TabelaDeLoja {
        nome: "codigos_de_pareamento",
        inserir: "INSERT INTO codigos_de_pareamento (tenant_id, nome, codigo_hash, criado_por, expira_em, created_at, updated_at)
                  VALUES ($1, 'Caixa 1', md5(random()::text) || md5(random()::text), $2,
                          now() + interval '15 minutes', now(), now())",
    },
    TabelaDeLoja {
        nome: "saidas_de_correcao",
        inserir: "INSERT INTO saidas_de_correcao (tenant_id, auditoria_id, venda_id, pagamento_id, caixa_id, acao, forma,
                                                  valor_centavos, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM auditorias), (SELECT max(id) FROM vendas),
                          (SELECT max(id) FROM pagamentos), (SELECT max(id) FROM caixas), 'estorno', 'dinheiro', 100,
                          now(), now())",
    },
    TabelaDeLoja {
        nome: "insumos",
        inserir: "INSERT INTO insumos (tenant_id, nome, unidade, created_at, updated_at)
                  VALUES ($1, 'Insumo de cruzamento', 'kg', now(), now())",
    },
    TabelaDeLoja {
        nome: "itens_da_ficha",
        inserir: "INSERT INTO itens_da_ficha (tenant_id, produto_id, insumo_id, quantidade, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM produtos), (SELECT max(id) FROM insumos), 0.150, now(), now())",
    },
    TabelaDeLoja {
        nome: "fornecedores",
        inserir: "INSERT INTO fornecedores (tenant_id, nome, contato, created_at, updated_at)
                  VALUES ($1, 'Fornecedor de cruzamento', '(11) 3333-4444', now(), now())",
    },
    TabelaDeLoja {
        nome: "compras",
        inserir: "INSERT INTO compras (tenant_id, fornecedor_id, usuario_id, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM fornecedores), $2, now(), now())",
    },
    TabelaDeLoja {
        nome: "itens_da_compra",
        inserir: "INSERT INTO itens_da_compra (tenant_id, compra_id, insumo_id, quantidade, custo_unitario_centavos,
                                               saldo_anterior, custo_medio_anterior_centavos, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM compras), (SELECT max(id) FROM insumos), 2, 1500, 0, 0, now(), now())",
    },
    TabelaDeLoja {
        nome: "movimentos_de_estoque",
        inserir: "INSERT INTO movimentos_de_estoque (tenant_id, insumo_id, tipo, quantidade, saldo_anterior, venda_id,
                                                     item_da_venda_id, usuario_id, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM insumos), 'venda', -1, 0, (SELECT max(id) FROM vendas),
                          (SELECT max(id) FROM itens_da_venda), $2, now(), now())",
    },
    TabelaDeLoja {
        nome: "inventarios",
        inserir: "INSERT INTO inventarios (tenant_id, usuario_id, created_at, updated_at)
                  VALUES ($1, $2, now(), now())",
    },
    TabelaDeLoja {
        nome: "itens_do_inventario",
        inserir: "INSERT INTO itens_do_inventario (tenant_id, inventario_id, insumo_id, contado, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM inventarios), (SELECT max(id) FROM insumos), 3, now(), now())",
    },
    TabelaDeLoja {
        nome: "contas",
        inserir: "INSERT INTO contas (tenant_id, tipo, origem, valor_centavos, vencimento, grupo, parcela, parcelas,
                                      usuario_id, created_at, updated_at)
                  VALUES ($1, 'pagar', 'Conta de cruzamento', 5000, current_date, gen_random_uuid(), 1, 1,
                          $2, now(), now())",
    },
    TabelaDeLoja {
        nome: "baixas_de_conta",
        inserir: "INSERT INTO baixas_de_conta (tenant_id, conta_id, valor_centavos, saldo_restante_centavos, pago_em,
                                               usuario_id, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM contas), 1000, 4000, current_date, $2,
                          now(), now())",
    },
    TabelaDeLoja {
        nome: "taxas_por_bairro",
        inserir: "INSERT INTO taxas_por_bairro (tenant_id, bairro, valor_centavos, created_at, updated_at)
                  VALUES ($1, 'Centro', 500, now(), now())",
    },
    TabelaDeLoja {
        nome: "faixas_de_distancia",
        inserir: "INSERT INTO faixas_de_distancia (tenant_id, ate_metros, valor_centavos, created_at, updated_at)
                  VALUES ($1, 3000, 500, now(), now())",
    },
    TabelaDeLoja {
        nome: "entregadores",
        inserir: "INSERT INTO entregadores (tenant_id, nome, created_at, updated_at)
                  VALUES ($1, 'Entregador de cruzamento', now(), now())",
    },
    TabelaDeLoja {
        nome: "mesas",
        inserir: "INSERT INTO mesas (tenant_id, nome, created_at, updated_at) VALUES ($1, 'Mesa 1', now(), now())",
    },
    TabelaDeLoja {
        nome: "comandas",
        inserir: "INSERT INTO comandas (tenant_id, mesa_id, aberta_por, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM mesas), $2, now(), now())",
    },
    TabelaDeLoja {
        nome: "chamados_da_mesa",
        inserir: "INSERT INTO chamados_da_mesa (tenant_id, mesa_id, tipo, created_at, updated_at)
                  VALUES ($1, (SELECT max(id) FROM mesas), 'garcom', now(), now())",
    },
    TabelaDeLoja {
        nome: "pedidos_whatsapp",
        inserir: "INSERT INTO pedidos_whatsapp (tenant_id, mensagem_id, telefone, itens, estado, created_at, updated_at)
                  VALUES ($1, 'msg-cruzamento', '5511999990000', '[]', 'pendente', now(), now())",
    },
    TabelaDeLoja {
        nome: "mensagens_whatsapp",
        inserir: "INSERT INTO mensagens_whatsapp (tenant_id, mensagem_id, telefone, texto, recebida_em)
                  VALUES ($1, 'msg-cruzamento', '5511999990000', 'Oi', now())",
    },
    TabelaDeLoja {
        nome: "fila_whatsapp",
        inserir: "INSERT INTO fila_whatsapp (tenant_id, telefone, texto, motivo, valida_ate)
                  VALUES ($1, '5511999990000', 'Oi', 'resposta', now() + interval '1 hour')",
    },
    TabelaDeLoja {
        nome: "despesas",
        inserir: "INSERT INTO despesas (tenant_id, categoria, valor_centavos, data, usuario_id, created_at, updated_at)
                  VALUES ($1, 'Aluguel', 150000, current_date, $2, now(), now())",
    },
];

async fn inserir(
    tx: &mut laravel::db::AnyTransaction<'_>,
    tabela: &TabelaDeLoja,
    loja: i64,
    usuario: i64,
) -> laravel::Result<()> {
    let consulta = tx.query(tabela.inserir).bind(loja);
    if tabela.inserir.contains("$2") {
        consulta.bind(usuario).insert().await?;
    } else {
        consulta.insert().await?;
    }
    Ok(())
}

async fn preparar_duas_lojas() -> laravel::Result<(i64, i64)> {
    // Com loja ativa, o papel de loja só vê quem tem vínculo nela (H145): o id vai por parâmetro.
    let usuario = criar_usuario().await?.id as i64;
    let a = criar_loja("Lancheria do Zé").await?.id;
    let b = criar_loja("Hamburgueria Centro").await?.id;

    for loja in [a, b] {
        em_loja(loja, async |tx| {
            for tabela in TABELAS {
                inserir(tx, tabela, loja, usuario).await?;
            }
            Ok(())
        })
        .await?;
    }

    Ok((a, b))
}

async fn contar(loja_ativa: i64, tabela: &str, tenant: i64) -> laravel::Result<i64> {
    let sql = format!("SELECT count(*) FROM {tabela} WHERE tenant_id = $1");
    em_loja(loja_ativa, async |tx| {
        Ok(tx
            .query(AssertSqlSafe(sql))
            .bind(tenant)
            .scalar::<i64>()
            .await?
            .unwrap_or(0))
    })
    .await
}

#[laravel::test]
async fn sql_direto_da_loja_a_nao_le_nem_altera_nem_apaga_a_loja_b(_app: Application) -> laravel::Result<()> {
    let (a, b) = preparar_duas_lojas().await?;

    for tabela in TABELAS {
        let nome = tabela.nome;
        assert_eq!(contar(a, nome, b).await?, 0, "{nome}: loja A leu linhas da B");
        assert_eq!(contar(a, nome, a).await?, 1, "{nome}: loja A não leu a própria linha");

        let (atualizadas, apagadas) = em_loja(a, async |tx| {
            let atualizar = format!("UPDATE {nome} SET updated_at = now() WHERE tenant_id = $1");
            let apagar = format!("DELETE FROM {nome} WHERE tenant_id = $1");
            let atualizadas = tx.query(AssertSqlSafe(atualizar)).bind(b).update().await?;
            let apagadas = tx.query(AssertSqlSafe(apagar)).bind(b).delete().await?;
            Ok((atualizadas, apagadas))
        })
        .await?;
        assert_eq!(
            (atualizadas, apagadas),
            (0, 0),
            "{nome}: loja A alterou ou apagou linhas da B"
        );

        // Todo INSERT é por VALUES: a linha chega à política e é a RLS (WITH CHECK) que recusa.
        let usuario = db::query!("SELECT max(id) FROM users")
            .scalar::<i64>()
            .await?
            .unwrap_or_default();
        let inserir_na_b = em_loja(a, async |tx| {
            inserir(tx, tabela, b, usuario).await?;
            Ok(())
        })
        .await
        .expect_err("inserir linha na outra loja deve falhar");
        assert!(erro_de_rls(&inserir_na_b.to_string()), "{nome}: {inserir_na_b}");

        let mover_para_b = em_loja(a, async |tx| {
            let mover = format!("UPDATE {nome} SET tenant_id = $1 WHERE tenant_id = $2");
            tx.query(AssertSqlSafe(mover)).bind(b).bind(a).update().await?;
            Ok(())
        })
        .await
        .expect_err("mover linha para outra loja deve falhar");
        assert!(erro_de_rls(&mover_para_b.to_string()), "{nome}: {mover_para_b}");

        assert_eq!(contar(b, nome, b).await?, 1, "{nome}: a linha da loja B mudou");
    }

    Ok(())
}

#[laravel::test]
async fn model_e_query_builder_da_loja_a_nao_alcancam_a_loja_b(_app: Application) -> laravel::Result<()> {
    let (a, b) = preparar_duas_lojas().await?;
    let perfil_b = em_loja(b, async |_| Perfil::query().first().await)
        .await?
        .expect("perfil da loja B");

    em_loja(a, async |_| {
        let todos = Perfil::query().get().await?;
        assert!(!todos.is_empty() && todos.iter().all(|perfil| perfil.tenant_id == a));
        assert!(Perfil::find(perfil_b.id).await?.is_none());

        let alterados = Perfil::query()
            .filter(Perfil::id.eq(perfil_b.id))
            .update()
            .nome("Invadido")
            .await?;
        assert_eq!(alterados, 0);
        assert_eq!(Perfil::query().filter(Perfil::id.eq(perfil_b.id)).delete().await?, 0);

        let builder = db::table("perfis");
        assert_eq!(builder.clone().filter(col("tenant_id").eq(b)).count().await?, 0);
        let alterados = builder
            .clone()
            .filter(col("id").eq(perfil_b.id))
            .update(values! { nome: "Invadido" })
            .await?;
        assert_eq!(alterados, 0);
        assert_eq!(builder.filter(col("id").eq(perfil_b.id)).delete().await?, 0);
        Ok(())
    })
    .await?;

    let criar_na_b = em_loja(a, async |_| {
        create!(Perfil {
            tenant_id: b,
            nome: "Invasor",
            chave: None::<String>,
        })
        .await
    })
    .await
    .expect_err("model não cria perfil na outra loja");
    assert!(erro_de_rls(&criar_na_b.to_string()), "{criar_na_b}");

    let inserir_na_b = em_loja(a, async |_| {
        db::table("perfis")
            .insert(values! { tenant_id: b, nome: "Invasor", created_at: laravel::now(), updated_at: laravel::now() })
            .await?;
        Ok(())
    })
    .await
    .expect_err("query builder não insere na outra loja");
    assert!(erro_de_rls(&inserir_na_b.to_string()), "{inserir_na_b}");

    let intacto = em_loja(b, async |_| Perfil::find(perfil_b.id).await)
        .await?
        .expect("perfil da B");
    assert_eq!(intacto.nome, perfil_b.nome);

    Ok(())
}

#[laravel::test]
async fn toda_tabela_com_tenant_esta_no_teste_de_cruzamento(_app: Application) -> laravel::Result<()> {
    let mut no_banco = tabelas_com_tenant().await?;
    let mut na_lista: Vec<String> = TABELAS.iter().map(|tabela| tabela.nome.to_string()).collect();
    no_banco.sort();
    na_lista.sort();

    assert_eq!(
        no_banco, na_lista,
        "acrescente a tabela nova em TABELAS (tests/integracao/cruzamento_lojas.rs)"
    );

    Ok(())
}
