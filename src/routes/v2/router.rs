use crate::error::AppError;
use crate::service::{AppState, v2::DbService};
use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};

async fn get_songs(
    State(state): State<AppState>,
) -> Result<Json<Vec<crate::service::v2::Music>>, AppError> {
    Ok(Json(DbService::get_music_list(&state).await?))
}

async fn get_song_notation(
    Path(song_id): Path<i32>,
    State(state): State<AppState>,
) -> Result<Json<Vec<crate::service::v2::Note>>, AppError> {
    Ok(Json(DbService::get_notes(&state, song_id).await?))
}

async fn get_song_lyrics(Path(song_id): Path<u32>) -> Result<String, AppError> {
    DbService::get_lyrics(song_id).await
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v2/songs", get(get_songs))
        .route("/v2/songs/{song_id}/notation", get(get_song_notation))
        .route("/v2/songs/{song_id}/lyrics", get(get_song_lyrics))
}
