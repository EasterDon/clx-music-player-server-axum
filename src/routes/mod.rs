mod clx;

use crate::service::AppState;
use axum::Router;

/// 组装全部 API 路由（静态文件由上层挂载）。
pub fn api_router() -> Router<AppState> {
    Router::new().nest("/clx", clx::router())
}
