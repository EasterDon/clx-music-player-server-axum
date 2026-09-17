pub mod app;
pub mod v1;
pub mod v2;
pub mod v3;

use crate::service::AppState;
use axum::Router;

/// 组装全部 API 路由（静态文件由上层 fallback 挂载）。
pub fn api_router() -> Router<AppState> {
    Router::new()
        .merge(app::router())
        .merge(v1::router::router())
        .merge(v2::router::router())
        .merge(v3::router::router())
}
