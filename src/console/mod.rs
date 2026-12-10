mod administradores;
mod demonstracao;
mod email;
mod inspire;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(apagar_mensagens_vencidas).daily();
    // O intervalo aleatório entre envios (4 a 9 s) e o limite por minuto ficam em `enviar_da_fila`.
    schedule.call(enviar_filas_do_whatsapp).every_five_seconds();
}

async fn enviar_filas_do_whatsapp() -> laravel::Result<()> {
    crate::whatsapp::enviar_filas().await
}

async fn apagar_mensagens_vencidas() -> laravel::Result<()> {
    crate::whatsapp::apagar_mensagens_vencidas().await.map(|_| ())
}
