use axum::Router;
use sqlx::postgres::PgPoolOptions;
use std::path::PathBuf;
use std::time::Duration;
use tower_http::services::ServeDir;

use crate::{routes, service::AppState};

/// 构建完整应用路由：`/clx` API + `/clx/media` 静态资源。
pub fn create_app(state: AppState) -> Router {
    let static_files = ServeDir::new(state.assets_path.clone());

    routes::api_router()
        .nest_service("/clx/media", static_files)
        .with_state(state)
}

pub async fn connect_db(
    database_url: &str,
    public_base_url: String,
    assets_path: PathBuf,
) -> Result<AppState, sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .min_connections(1)
        .acquire_timeout(Duration::from_secs(30))
        .idle_timeout(Duration::from_secs(600))
        .connect(database_url)
        .await?;
    Ok(AppState::new(pool, public_base_url, assets_path))
}
