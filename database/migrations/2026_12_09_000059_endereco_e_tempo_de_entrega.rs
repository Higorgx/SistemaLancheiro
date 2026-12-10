use laravel::db::{self, AnyTransaction};

// Endereço da loja (obrigatório no cadastro a partir daqui) e o tempo de entrega calculado:
// preparo médio das vendas mais o deslocamento (ida) da faixa de distância. As faixas guardam só o
// deslocamento, mínimo e máximo; o padrão é o perfil "cidade média". Além da última faixa, a loja
// bloqueia o pedido ou soma minutos por km extra. `tempo_estimado_minutos` vira o preparo usado
// enquanto ainda não há pedidos prontos para medir.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE configuracoes_loja
             ADD COLUMN endereco jsonb,
             ADD COLUMN tempos_de_deslocamento jsonb NOT NULL DEFAULT jsonb_build_array(
                 jsonb_build_object('de_km', 0, 'ate_km', 2, 'minimo', 6, 'maximo', 10),
                 jsonb_build_object('de_km', 2, 'ate_km', 4, 'minimo', 10, 'maximo', 15),
                 jsonb_build_object('de_km', 4, 'ate_km', 6, 'minimo', 15, 'maximo', 20),
                 jsonb_build_object('de_km', 6, 'ate_km', 8, 'minimo', 20, 'maximo', 25),
                 jsonb_build_object('de_km', 8, 'ate_km', 10, 'minimo', 25, 'maximo', 35)),
             ADD COLUMN alem_do_raio varchar(12) NOT NULL DEFAULT 'acrescentar'
                 CHECK (alem_do_raio IN ('bloquear', 'acrescentar')),
             ADD COLUMN minutos_por_km_extra integer NOT NULL DEFAULT 3
                 CHECK (minutos_por_km_extra BETWEEN 1 AND 30),
             ALTER COLUMN tempo_estimado_minutos SET DEFAULT 18;
           UPDATE configuracoes_loja SET tempo_estimado_minutos = 18 WHERE tempo_estimado_minutos = 40;"
    )
    .unprepared()
    .await?;
    Ok(())
}
