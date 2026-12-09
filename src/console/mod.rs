mod email;
mod inspire;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(apagar_mensagens_vencidas).daily();
}

async fn apagar_mensagens_vencidas() -> laravel::Result<()> {
    crate::whatsapp::apagar_mensagens_vencidas().await.map(|_| ())
}
