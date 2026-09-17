use crate::service::AppState;
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct AppInfo {
    id: i32,
    announcement: String,
    app_version: String,
    app_download_link: String,
    app_version_description: String,
    android_version: String,
}

impl AppInfo {
    pub async fn get_app_information(state: &AppState) -> Result<AppInfo, sqlx::Error> {
        sqlx::query_as!(AppInfo, "SELECT * FROM app ORDER BY id DESC LIMIT 1")
            .fetch_one(&state.pool)
            .await
    }
}

async fn get_app_info(State(state): State<AppState>) -> Result<Json<AppInfo>, StatusCode> {
    AppInfo::get_app_information(&state)
        .await
        .map(Json)
        .map_err(|_| StatusCode::NOT_FOUND)
}

pub fn router() -> Router<AppState> {
    Router::new().route("/app", get(get_app_info))
}
