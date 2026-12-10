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
    // Retrato de uso das lojas (H151): de hora em hora o dia corrente; 07:00 UTC = 04:00 em São Paulo fecha o dia anterior.
    schedule.call(retratar_o_dia).hourly();
    schedule.call(fechar_o_dia_anterior).daily_at("07:00");
    // Régua da inadimplência (H154): suspensão só na troca do dia, às 4 h de São Paulo.
    schedule.call(aplicar_regua_da_inadimplencia).daily_at("07:00");
}

async fn enviar_filas_do_whatsapp() -> laravel::Result<()> {
    crate::whatsapp::enviar_filas().await
}

async fn apagar_mensagens_vencidas() -> laravel::Result<()> {
    crate::whatsapp::apagar_mensagens_vencidas().await.map(|_| ())
}

async fn retratar_o_dia() -> laravel::Result<()> {
    crate::plataforma::uso::retratar(0).await.map(|_| ())
}

async fn fechar_o_dia_anterior() -> laravel::Result<()> {
    crate::plataforma::uso::retratar(1).await.map(|_| ())
}

async fn aplicar_regua_da_inadimplencia() -> laravel::Result<()> {
    crate::plataforma::assinaturas::aplicar_regua().await.map(|_| ())
}
