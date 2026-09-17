use crate::service::{AppState, v3::DbService};
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::get,
};
use serde::Serialize;

#[derive(Serialize)]
struct ApiResponse<T> {
    data: T,
    message: String,
}

async fn get_app_information(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<crate::service::v3::AppInfo>>, StatusCode> {
    let app_info = DbService::get_app_information(&state)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(Json(ApiResponse {
        data: app_info,
        message: "获取软件信息成功".to_string(),
    }))
}

pub fn router() -> Router<AppState> {
    Router::new().route("/v3/app", get(get_app_information))
}
