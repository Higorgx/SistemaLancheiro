use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::services::Rede;
use crate::email::{self, ChaveResend, ResendTransport, Smtp, SmtpTransport};
use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_config(|config, env| {
            let real = email::envio_real(
                env.get::<String>(email::LIGA_ENVIO_REAL).as_deref(),
                env.get::<String>("APP_ENV").as_deref(),
            );
            email::configurar(&mut config.mail, real);
        })
        .with_services(|app| {
            app.mail()
                .extend("smtp_real", async |app, _mailer| {
                    SmtpTransport::new(&app.config().section::<Smtp>())
                })
                .extend("resend_real", async |app, _mailer| {
                    Ok(ResendTransport::new(&app.config().section::<ChaveResend>()))
                });
        })
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .routes(routes::agente::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            let proxies = &config.section::<Rede>().proxies_confiaveis;
            if !proxies.is_empty() {
                middleware.trust_proxies(proxies);
            }
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
