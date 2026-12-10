use laravel::db::{self, AnyTransaction};

// Até 3 telefones por cliente (H170): `telefone` continua o principal, e os outros dois ficam aqui, na
// ordem em que foram cadastrados. Mesmo formato do principal (só dígitos, DDD e número) e sem repetir o
// principal; repetição entre os extras a tela já barra.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE clientes
             ADD COLUMN telefones_extras varchar(11)[] NOT NULL DEFAULT '{{}}'
                 CHECK (cardinality(telefones_extras) <= 2
                        AND array_to_string(telefones_extras, ' ') ~ '^([1-9][1-9][0-9]{{8,9}}( |$))*$'
                        AND NOT telefone = ANY (telefones_extras))"
    )
    .unprepared()
    .await?;

    Ok(())
}
