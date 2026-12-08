use crate::error::AppError;
use crate::service::{AppState, DbService, MusicListQuery};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Serialize)]
struct ApiResponse<T> {
    data: T,
    message: String,
}

async fn get_music_list(
    State(state): State<AppState>,
    Query(query): Query<MusicListQuery>,
) -> Result<Json<ApiResponse<crate::service::MusicListPage>>, AppError> {
    let page = DbService::get_music_list(&state, query).await?;
    Ok(Json(ApiResponse {
        data: page,
        message: "获取音乐列表成功".to_string(),
    }))
}

async fn get_notes(
    Path(music_id): Path<u64>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<crate::service::Note>>>, AppError> {
    let notes = DbService::get_notes(&state, music_id).await?;
    Ok(Json(ApiResponse {
        data: notes,
        message: "获取字母谱成功".to_string(),
    }))
}

async fn get_lyrics(
    Path(music_id): Path<u64>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<String>>, AppError> {
    let lyrics = DbService::get_lyrics(&state, music_id).await?;
    Ok(Json(ApiResponse {
        data: lyrics,
        message: "获取歌词成功".to_string(),
    }))
}

async fn get_app_information(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<crate::service::AppInfo>>, AppError> {
    let app_info = DbService::get_app_information(&state).await?;
    Ok(Json(ApiResponse {
        data: app_info,
        message: "获取软件信息成功".to_string(),
    }))
}

async fn health(State(state): State<AppState>) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => Ok(Json(json!({ "status": "ok" }))),
        Err(_) => Err((
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({
                "status": "unhealthy",
                "error": "database unavailable"
            })),
        )),
    }
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/music", get(get_music_list))
        .route("/music/{music_id}/notation", get(get_notes))
        .route("/music/{music_id}/lyrics", get(get_lyrics))
        .route("/app", get(get_app_information))
        .route("/health", get(health))
}
