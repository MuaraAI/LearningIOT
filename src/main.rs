// Rust — src/main.rs — local HTTP server and explicit database migration.
use std::{env, net::SocketAddr};
use tower_http::services::{ServeDir, ServeFile};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    dotenvy::from_filename(".env.local").ok();
    // Laravel checks the Host header in every environment except `local` and `testing`.
    if env::var_os("APP_ENV").is_none() {
        unsafe { env::set_var("APP_ENV", "local") };
    }
    tokio::runtime::Runtime::new()?.block_on(serve())
}

async fn serve() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if env::args().nth(1).as_deref() == Some("migrate-community") {
        let url = env::var("DATABASE_URL_UNPOOLED").or_else(|_| env::var("DATABASE_URL"))?;
        let pool = sqlx::PgPool::connect(&url).await?;
        sqlx::raw_sql(include_str!("../database/migrations/0001_community.sql"))
            .execute(&pool)
            .await?;
        println!("Community schema ready.");
        return Ok(());
    }
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
    let addr: SocketAddr = env::var("BELAJARIOT_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:8080".into())
        .parse()?;
    // Laravel's router is a single fallback handler, so static files are mounted as routes.
    let files = axum::Router::new()
        .route_service("/", ServeFile::new("public/index.html"))
        .nest_service("/assets", ServeDir::new("public/assets"))
        .nest_service("/css", ServeDir::new("public/css"))
        .nest_service("/js", ServeDir::new("public/js"));
    let router = files.merge(learningiot::router().await?);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("LearningIOT: http://{}", listener.local_addr()?);
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}
