mod auth;
mod config;
mod db;
mod errors;
mod routes;

use auth::{JwtSecret, SupabaseIssuer};
use rocket::fairing::AdHoc;
use rocket::fs::FileServer;
use rocket::http::Header;
use rocket::{Build, Rocket};

pub fn build_rocket() -> Rocket<Build> {
    dotenvy::dotenv().ok();

    let cfg = config::Config::from_env().expect("missing required environment variables");

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");

    let pool = rt
        .block_on(db::create_pool(&cfg.database_url))
        .expect("database connection failed");

    let mut rocket = rocket::build()
        .manage(pool)
        .manage(JwtSecret(cfg.supabase_jwt_secret));

    if let Some(url) = cfg.supabase_url {
        rocket = rocket.manage(SupabaseIssuer(url));
    }

    rocket
        .attach(AdHoc::on_response("Security Headers", |_req, resp| {
            Box::pin(async move {
                resp.set_header(Header::new("X-Content-Type-Options", "nosniff"));
                resp.set_header(Header::new("X-Frame-Options", "DENY"));
                resp.set_header(Header::new(
                    "Referrer-Policy",
                    "strict-origin-when-cross-origin",
                ));
            })
        }))
        .mount(
            "/api",
            rocket::routes![
                routes::health::health,
                routes::notes::list_notes,
                routes::notes::create_note,
                routes::notes::get_note,
                routes::notes::update_note,
                routes::notes::delete_note,
            ],
        )
        .mount("/", rocket::routes![routes::health::health_root])
        .mount("/", FileServer::from("/app/dist").rank(20))
}

#[rocket::main]
#[allow(clippy::result_large_err)]
async fn main() -> Result<(), rocket::Error> {
    tracing_subscriber::fmt::init();
    build_rocket().launch().await?;
    Ok(())
}
