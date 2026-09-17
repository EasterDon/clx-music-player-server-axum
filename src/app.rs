use axum::Router;
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;
use tower_http::services::ServeDir;

use crate::{routes, service::AppState};

/// 构建完整应用路由：API + 静态资源 fallback。
pub fn create_app(state: AppState) -> Router {
    let static_files = ServeDir::new("public").append_index_html_on_directories(true);

    routes::api_router()
        .fallback_service(static_files)
        .with_state(state)
}

pub async fn connect_db(database_url: &str) -> Result<AppState, sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        // 预热少量连接，降低首批请求延迟；不改变查询语义
        .min_connections(1)
        .acquire_timeout(Duration::from_secs(30))
        .idle_timeout(Duration::from_secs(600))
        .connect(database_url)
        .await?;
    Ok(AppState::new(pool))
}
