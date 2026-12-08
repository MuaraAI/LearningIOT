// Rust — src/lib.rs — Laravel application bootstrap for local HTTP and Vercel.
mod community;
mod controllers;
#[path = "../routes/api.rs"]
mod routes;
pub mod simulator;

pub fn application() -> laravel::Application {
    let hosts = trusted_hosts();
    laravel::Application::configure()
        .with_middleware(move |middleware, _| {
            middleware.trust_hosts(hosts);
        })
        .with_routing(|routing, _| {
            routing.api(routes::register);
        })
        .create()
}

// Vercel preview URLs change on every deployment, so the default list covers them.
fn trusted_hosts() -> Vec<String> {
    let listed: Vec<String> = std::env::var("TRUSTED_HOSTS")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|host| !host.is_empty())
        .map(str::to_owned)
        .collect();
    if !listed.is_empty() {
        return listed;
    }
    let mut hosts = vec![
        "localhost".to_owned(),
        "127.0.0.1".to_owned(),
        "*.vercel.app".to_owned(),
        "*.muaraai.com".to_owned(),
        "muaraai.com".to_owned(),
    ];
    if let Some(host) = std::env::var("APP_URL")
        .ok()
        .and_then(|url| url.split("://").nth(1).map(str::to_owned))
    {
        hosts.push(host.split('/').next().unwrap_or_default().to_owned());
    }
    hosts
}

pub async fn router() -> laravel::Result<axum::Router> {
    let app = application();
    app.boot().await?;
    Ok(app
        .into_router()
        .layer(tower_http::trace::TraceLayer::new_for_http()))
}
