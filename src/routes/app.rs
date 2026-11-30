use crate::error::AppError;
use crate::service::AppState;
use axum::{Json, Router, extract::State, routing::get};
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
    pub async fn get_app_information(state: &AppState) -> Result<AppInfo, AppError> {
        Ok(
            sqlx::query_as!(AppInfo, "SELECT * FROM app ORDER BY id DESC LIMIT 1")
                .fetch_one(&state.pool)
                .await?,
        )
    }
}

async fn get_app_info(State(state): State<AppState>) -> Result<Json<AppInfo>, AppError> {
    Ok(Json(AppInfo::get_app_information(&state).await?))
}

pub fn router() -> Router<AppState> {
    Router::new().route("/app", get(get_app_info))
}
