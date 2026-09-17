use crate::service::{AppState, v3::DbService};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use serde::Serialize;

#[derive(Serialize)]
struct ApiResponse<T> {
    data: T,
    message: String,
}

async fn get_music_list(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<crate::service::v3::Music>>>, StatusCode> {
    let songs = DbService::get_music_list(&state)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(Json(ApiResponse {
        data: songs,
        message: "获取音乐列表成功".to_string(),
    }))
}

async fn get_notes(
    Path(music_id): Path<i32>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<crate::service::v3::Note>>>, StatusCode> {
    let notes = DbService::get_notes(&state, music_id)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(Json(ApiResponse {
        data: notes,
        message: "获取字母谱成功".to_string(),
    }))
}

async fn get_lyrics(
    Path(music_id): Path<u32>,
) -> Result<Json<ApiResponse<String>>, StatusCode> {
    let lyrics = DbService::get_lyrics(music_id)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(Json(ApiResponse {
        data: lyrics,
        message: "获取歌词成功".to_string(),
    }))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v3/music", get(get_music_list))
        .route("/v3/music/{music_id}/notation", get(get_notes))
        .route("/v3/music/{music_id}/lyrics", get(get_lyrics))
        .merge(super::app::router())
}
