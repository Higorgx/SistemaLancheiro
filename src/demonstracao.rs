//! Vendas de demonstração para testar relatórios sem dado real: um ano de vendas com pico no fim
//! de semana e no jantar, crescimento ao longo do ano, cardápio e Pix ganhando espaço, um produto em
//! alta, outro em queda e clientes frequentes que pararam de comprar. Tudo fica marcado com o
//! aparelho `demonstracao` (e telefones `51900…` nos clientes), e `--apagar` tira só isso.

use laravel::db::{self, AnyTransaction};

pub const APARELHO: &str = "demonstracao";

pub async fn apagar(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "DELETE FROM pagamentos WHERE venda_id IN (SELECT id FROM vendas WHERE aparelho = {APARELHO})"
    )
    .statement()
    .await?;
    db::query!(tx, "DELETE FROM vendas WHERE aparelho = {APARELHO}")
        .statement()
        .await?;
    db::query!(tx, "DELETE FROM caixas WHERE aparelho = {APARELHO}")
        .statement()
        .await?;
    db::query!(
        tx,
        "DELETE FROM clientes c WHERE c.telefone LIKE '51900%'
           AND NOT EXISTS (SELECT 1 FROM vendas v WHERE v.cliente_id = c.id)
           AND NOT EXISTS (SELECT 1 FROM mensagens_whatsapp m WHERE m.cliente_id = c.id)"
    )
    .statement()
    .await?;
    Ok(())
}

pub async fn popular(tx: &mut AnyTransaction<'_>, loja: i64, usuario: i64, dias: i32) -> laravel::Result<()> {
    // Um caixa por dia, aberto das 10h30 às 23h50.
    db::query!(
        tx,
        "INSERT INTO caixas (tenant_id, usuario_id, aparelho, valor_inicial_centavos, aberto_em, fechado_em,
                             fechado_por, created_at, updated_at)
         SELECT {loja}, {usuario}, {APARELHO}, 10000,
                (d::date + time '10:30') AT TIME ZONE 'America/Sao_Paulo',
                (d::date + time '23:50') AT TIME ZONE 'America/Sao_Paulo', {usuario}, now(), now()
         FROM generate_series((now() AT TIME ZONE 'America/Sao_Paulo')::date - {dias},
                              (now() AT TIME ZONE 'America/Sao_Paulo')::date - 1, interval '1 day') d"
    )
    .statement()
    .await?;

    // Nome único dentro da loja: o 7 percorre os 30 nomes, e cada volta completa troca o sobrenome
    // (30 × 20 combinações para 400 clientes). Antes, a combinação se repetia a cada 60 clientes.
    db::query!(
        tx,
        "INSERT INTO clientes (tenant_id, nome, telefone, created_at, updated_at)
         SELECT {loja},
                (ARRAY['Ana','Bruno','Carla','Diego','Eduarda','Felipe','Gabriela','Henrique','Isabela','João',
                       'Larissa','Marcos','Natália','Otávio','Paula','Rafael','Sabrina','Tiago','Vanessa','William',
                       'Aline','Caio','Débora','Fábio','Helena','Igor','Juliana','Lucas','Mariana','Pedro'])[1 + ((i - 1) * 7) % 30]
                || ' ' ||
                (ARRAY['Silva','Souza','Oliveira','Santos','Lima','Pereira','Costa','Rodrigues','Almeida','Nunes',
                       'Carvalho','Gomes','Martins','Rocha','Ribeiro','Barbosa','Moraes','Teixeira','Freitas','Dias'])[1 + ((i - 1) / 30 * 13) % 20],
                '51900' || lpad(i::text, 6, '0'), now(), now()
         FROM generate_series(1, 400) i"
    )
    .statement()
    .await?;

    // Quantas vendas por dia: base que cresce 70% no ano, fim de semana forte, verão um pouco acima.
    // Cada venda ganha hora (almoço ou jantar com pico às 20h30), canal e cliente.
    db::query!(
        tx,
        "WITH hoje AS (SELECT (now() AT TIME ZONE 'America/Sao_Paulo')::date AS dia),
         dias AS (
             SELECT d::date AS dia, ((d::date - (hoje.dia - {dias}))::float / {dias}) AS t
             FROM hoje, generate_series(hoje.dia - {dias}, hoje.dia - 1, interval '1 day') d),
         quantas AS (
             SELECT dia, t, greatest(4, round(
                 38 * (0.8 + 0.6 * t)
                 * (CASE extract(isodow FROM dia) WHEN 1 THEN 0.55 WHEN 2 THEN 0.7 WHEN 3 THEN 0.8
                                                  WHEN 4 THEN 0.95 WHEN 5 THEN 1.45 WHEN 6 THEN 1.6 ELSE 1.25 END)
                 * (1 + 0.15 * cos(2 * pi() * (extract(doy FROM dia) - 15) / 365))
                 * (0.85 + random() * 0.3)))::int AS vendas
             FROM dias),
         sorteio AS (
             SELECT q.dia, q.t, s.i, random() AS r_hora, random() AS r1, random() AS r2, random() AS r3,
                    random() AS r_canal, random() AS r_entrega, random() AS r_cliente, random() AS r_situacao,
                    random() AS r_preparo
             FROM quantas q, generate_series(1, q.vendas) s(i)),
         com_canal AS (
             SELECT s.*,
                    (s.dia + CASE WHEN s.r_hora < 0.28 THEN time '11:15' + s.r1 * interval '170 minutes'
                                  ELSE time '18:00' + (s.r1 + s.r2 + s.r3) / 3 * interval '300 minutes' END)
                        AT TIME ZONE 'America/Sao_Paulo' AS quando,
                    CASE WHEN s.r_canal < 0.08 + 0.22 * s.t THEN 'cardapio'
                         WHEN s.r_canal < 0.22 + 0.22 * s.t THEN 'whatsapp'
                         WHEN s.r_canal < 0.34 + 0.22 * s.t THEN 'delivery'
                         WHEN s.r_canal < 0.49 + 0.22 * s.t THEN 'mesa'
                         ELSE 'balcao' END AS canal
             FROM sorteio s),
         com_cliente AS (
             SELECT c.*,
                    CASE WHEN c.canal IN ('cardapio', 'whatsapp', 'delivery') AND c.r_entrega < 0.65 THEN 'entrega'
                         WHEN c.canal IN ('cardapio', 'whatsapp', 'delivery') THEN 'retirada' END AS tipo,
                    CASE WHEN c.canal = 'balcao' AND c.r_cliente > 0.3 THEN NULL
                         WHEN c.canal = 'mesa' THEN NULL
                         ELSE (SELECT CASE WHEN indice <= 30 AND indice % 3 = 0 AND c.t > 0.8 THEN indice + 100
                                           ELSE indice END
                               FROM (SELECT 1 + floor(400 * power(c.r_cliente, 2.2))::int AS indice) x) END AS indice
             FROM com_canal c)
         INSERT INTO vendas (tenant_id, uuid, numero, aparelho, usuario_id, catalogo_versao, total_centavos,
                             criada_no_aparelho_em, created_at, updated_at, pronta_em, situacao, cliente_id, canal,
                             tipo_de_entrega, entrega, taxa_entrega_centavos, status_entrega)
         SELECT {loja}, gen_random_uuid(), 'D' || to_char(v.dia, 'YYMMDD') || '-' || v.i, {APARELHO}, {usuario}, 1, 0,
                v.quando, v.quando, v.quando,
                v.quando + (5 + v.r_preparo * 12
                            + CASE WHEN extract(hour FROM v.quando AT TIME ZONE 'America/Sao_Paulo') BETWEEN 19 AND 21
                                   THEN 9 ELSE 0 END) * interval '1 minute',
                CASE WHEN v.r_situacao < 0.03 THEN 'cancelada' ELSE 'paga' END,
                cl.id, v.canal, v.tipo,
                CASE WHEN v.tipo = 'entrega' THEN jsonb_build_object(
                    'nome', cl.nome, 'telefone', cl.telefone, 'logradouro', 'Rua das Flores',
                    'numero', (10 + v.i * 7 % 900)::text,
                    'bairro', (ARRAY['Centro','Cidade Baixa','Menino Deus','Partenon','Santana','Bom Fim',
                                     'Azenha','Petrópolis'])[1 + floor(power(v.r_entrega / 0.65, 1.5) * 8)::int % 8],
                    'cidade', 'Porto Alegre', 'referencia', '') END,
                CASE WHEN v.tipo = 'entrega' THEN 600 ELSE 0 END,
                CASE v.tipo WHEN 'entrega' THEN 'entregue' WHEN 'retirada' THEN 'retirado' END
         FROM com_cliente v
         LEFT JOIN clientes cl ON cl.telefone = '51900' || lpad(v.indice::text, 6, '0')"
    )
    .statement()
    .await?;

    // Itens por sorteio com peso (chave exponencial): o 3º produto mais pedido cresce no ano, o 2º cai.
    db::query!(
        tx,
        "WITH pesos AS (
             SELECT id, nome, preco_centavos, row_number() OVER (ORDER BY md5(nome)) AS posicao
             FROM produtos),
         inicio AS (SELECT min(created_at) AS em, max(created_at) - min(created_at) AS duracao
                    FROM vendas WHERE aparelho = {APARELHO})
         INSERT INTO itens_da_venda (tenant_id, venda_id, produto_id, nome, quantidade, preco_centavos, ordem,
                                     created_at, updated_at)
         SELECT {loja}, v.id, p.id, p.nome,
                CASE WHEN random() < 0.85 THEN 1 WHEN random() < 0.8 THEN 2 ELSE 3 END,
                p.preco_centavos, k, v.created_at, v.created_at
         FROM vendas v
         CROSS JOIN inicio
         CROSS JOIN LATERAL generate_series(1, 1 + floor(random() * random() * 4)::int) k
         CROSS JOIN LATERAL (
             SELECT pesos.* FROM pesos
             ORDER BY -ln(random() + k * 0 + 1e-9)
                      / ((1.0 / power(pesos.posicao, 0.8))
                         * CASE pesos.posicao
                               WHEN 3 THEN 0.3 + 1.8 * extract(epoch FROM v.created_at - inicio.em)
                                                     / greatest(extract(epoch FROM inicio.duracao), 1)
                               WHEN 2 THEN 1.6 - 1.2 * extract(epoch FROM v.created_at - inicio.em)
                                                     / greatest(extract(epoch FROM inicio.duracao), 1)
                               ELSE 1 END)
             LIMIT 1) p
         WHERE v.aparelho = {APARELHO}"
    )
    .statement()
    .await?;

    db::query!(
        tx,
        "UPDATE vendas v SET total_centavos = v.taxa_entrega_centavos
                + (SELECT coalesce(sum(i.quantidade * i.preco_centavos), 0) FROM itens_da_venda i WHERE i.venda_id = v.id)
         WHERE v.aparelho = {APARELHO}"
    )
    .statement()
    .await?;

    // Pix sobe de 30% para 55% no ano, o dinheiro cai.
    db::query!(
        tx,
        "WITH inicio AS (SELECT min(created_at) AS em, max(created_at) - min(created_at) AS duracao
                         FROM vendas WHERE aparelho = {APARELHO}),
         sorteio AS (
             SELECT v.*, random() AS r, random() AS r2,
                    extract(epoch FROM v.created_at - inicio.em) / greatest(extract(epoch FROM inicio.duracao), 1) AS t
             FROM vendas v, inicio
             WHERE v.aparelho = {APARELHO} AND v.situacao = 'paga' AND v.total_centavos > 0),
         com_forma AS (
             SELECT s.*, CASE WHEN s.r < 0.30 + 0.25 * s.t THEN 'pix_chave'
                              WHEN s.r < 0.72 + 0.08 * s.t THEN 'cartao'
                              ELSE 'dinheiro' END AS forma
             FROM sorteio s)
         INSERT INTO pagamentos (tenant_id, venda_id, caixa_id, evento_id, parte, forma, valor_centavos,
                                 recebido_centavos, troco_centavos, cartao_tipo, bandeira, usuario_id,
                                 feito_no_aparelho_em, created_at, updated_at, pix_confirmado_em, pix_confirmado_por)
         SELECT {loja}, f.id, c.id, gen_random_uuid(), 1, f.forma, f.total_centavos,
                CASE WHEN f.forma = 'dinheiro' THEN ceil(f.total_centavos / 1000.0)::bigint * 1000 END,
                CASE WHEN f.forma = 'dinheiro' THEN ceil(f.total_centavos / 1000.0)::bigint * 1000 - f.total_centavos
                     ELSE 0 END,
                CASE WHEN f.forma = 'cartao' THEN CASE WHEN f.r2 < 0.55 THEN 'debito' ELSE 'credito' END END,
                CASE WHEN f.forma = 'cartao' THEN (ARRAY['Visa','Mastercard','Elo','Hipercard'])[1 + floor(f.r2 * 4)::int % 4] END,
                {usuario}, f.created_at, f.created_at, f.created_at,
                CASE WHEN f.forma = 'pix_chave' THEN f.created_at END,
                CASE WHEN f.forma = 'pix_chave' THEN {usuario} END
         FROM com_forma f
         JOIN caixas c ON c.aparelho = {APARELHO}
          AND (c.aberto_em AT TIME ZONE 'America/Sao_Paulo')::date = (f.created_at AT TIME ZONE 'America/Sao_Paulo')::date"
    )
    .statement()
    .await?;
    Ok(())
}
