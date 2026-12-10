use laravel::db::{self, AnyTransaction};

// Regras da plataforma para uma loja (H152, D-107; acerto da D-115): interruptor geral, exceções
// vigentes, plano e estado da assinatura num JSON só, que `funcionalidades::Regras` lê. Fica no
// banco para valer também dentro da transação da loja (o WhatsApp decide o modo ali): a loja só
// chama a versão da loja atual, nunca a de outra.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE FUNCTION regras_da_loja(loja bigint) RETURNS jsonb
             LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp
             AS $$
             SELECT jsonb_build_object(
                 'desligadas', (SELECT coalesce(jsonb_object_agg(chave, motivo), jsonb_build_object())
                                FROM funcionalidades_desligadas),
                 'excecoes', (SELECT coalesce(jsonb_agg(jsonb_build_object(
                                  'chave', chave, 'liga', liga, 'limite', limite,
                                  'ate', to_char(valida_ate AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY HH24:MI'))
                                  ORDER BY created_at DESC, id DESC), jsonb_build_array())
                              FROM excecoes_da_loja WHERE loja_id = loja AND valida_ate > now()),
                 'plano', (SELECT jsonb_build_object('nome', p.nome, 'funcionalidades', p.funcionalidades,
                                                     'limites', p.limites)
                           FROM assinaturas a JOIN planos p ON p.id = a.plano_id WHERE a.loja_id = loja),
                 'estado', (SELECT estado FROM assinaturas WHERE loja_id = loja)
             )
             $$;
         REVOKE EXECUTE ON FUNCTION regras_da_loja(bigint) FROM PUBLIC;
         GRANT EXECUTE ON FUNCTION regras_da_loja(bigint) TO lancheiro_app_plataforma;

         CREATE FUNCTION regras_da_loja_atual() RETURNS jsonb
             LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp
             AS $$ SELECT regras_da_loja(loja_atual()) $$;
         REVOKE EXECUTE ON FUNCTION regras_da_loja_atual() FROM PUBLIC;
         GRANT EXECUTE ON FUNCTION regras_da_loja_atual() TO lancheiro_app_loja;"
    )
    .unprepared()
    .await?;
    Ok(())
}
