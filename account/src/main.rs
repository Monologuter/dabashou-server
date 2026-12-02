mod config;
mod db;
mod routes;

use anyhow::Context;
use sqlx::SqlitePool;
use tokio::net::TcpListener;

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let config = config::Config::from_env();
    let db = db::connect(&config.database_url).await?;
    let app = routes::router(AppState { db });

    let listener = TcpListener::bind(&config.bind)
        .await
        .with_context(|| format!("无法监听 {}", config.bind))?;
    tracing::info!("账号服务已启动：http://{}", listener.local_addr()?);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    if let Err(err) = tokio::signal::ctrl_c().await {
        tracing::error!("无法监听退出信号：{err}");
    }
}
