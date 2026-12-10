use laravel::console::{Console, command};
use laravel::model::{create, update};

use crate::models::User;
use crate::tenant::na_plataforma;

/// Torna a pessoa do e-mail administradora da plataforma. Sem conta, cria a conta com a senha dada.
#[command("admin:criar")]
async fn admin_criar(
    /// E-mail da pessoa.
    email: String,
    /// Senha. Obrigatória quando a conta ainda não existe; numa conta existente, troca a senha.
    #[arg(long)]
    senha: Option<String>,
    /// Nome, usado só ao criar a conta.
    #[arg(long, default_value = "Administrador")]
    nome: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let email = email.trim().to_lowercase();
    let usuario =
        na_plataforma(
            async |_| match (User::query().filter(User::email.eq(&email)).first().await?, &senha) {
                (Some(mut usuario), Some(senha)) => {
                    update!(usuario {
                        password: senha.as_str()
                    })
                    .await?;
                    Ok(usuario)
                }
                (Some(usuario), None) => Ok(usuario),
                (None, Some(senha)) => {
                    create!(User {
                        name: &nome,
                        email: &email,
                        email_verified_at: laravel::now(),
                        password: senha.as_str(),
                    })
                    .await
                }
                (None, None) => Err(laravel::Error::msg(format!(
                    "{email} não tem conta; informe --senha para criar"
                ))),
            },
        )
        .await?;
    crate::plataforma::promover(usuario.id).await?;
    console.line(format!(
        "{email} é administrador da plataforma. Entre e abra /plataforma."
    ));
    Ok(())
}
