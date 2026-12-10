use laravel::db::{self, AnyTransaction};

// Isolamento também no login (H145, D-25). Com uma loja ativa, o papel de loja só enxerga as pessoas
// com vínculo nela; sem loja ativa (o guard de sessão do framework, antes de existir loja) enxerga
// todas, porque o login procura a pessoa pelo e-mail. A política dos vínculos falha sem loja ativa
// e o planejador a avalia mesmo dentro de um CASE; a função em plpgsql só consulta os vínculos com
// loja ativa. Roda com o papel de quem chama, então a RLS dos vínculos vale. Sessão e cache saem do papel de loja: em produção
// ficam na conexão de plataforma (SESSION_CONNECTION, DB_CACHE_CONNECTION e DB_CACHE_LOCK_CONNECTION).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE FUNCTION lancheiro_pessoa_visivel(usuario bigint) RETURNS boolean
             LANGUAGE plpgsql STABLE AS $$
             BEGIN
                 IF coalesce(current_setting('app.current_tenant_id', true), '') = '' THEN
                     RETURN true;
                 END IF;
                 RETURN EXISTS (SELECT 1 FROM vinculos_loja_usuario v WHERE v.usuario_id = usuario);
             END
             $$;
         ALTER TABLE users ENABLE ROW LEVEL SECURITY;
         CREATE POLICY pessoas_da_loja ON users TO lancheiro_app_loja USING (lancheiro_pessoa_visivel(id));
         CREATE POLICY plataforma ON users TO lancheiro_app_plataforma USING (true) WITH CHECK (true);
         REVOKE ALL ON sessions, cache, cache_locks FROM lancheiro_app_loja;"
    )
    .unprepared()
    .await?;
    Ok(())
}
