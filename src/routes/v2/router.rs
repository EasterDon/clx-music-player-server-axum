use crate::service::{AppState, v2::DbService};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};

async fn get_songs(State(state): State<AppState>) -> Result<Json<Vec<crate::service::v2::Music>>, StatusCode> {
    DbService::get_music_list(&state)
        .await
        .map(Json)
        .map_err(|_| StatusCode::NOT_FOUND)
}

async fn get_song_notation(
    Path(song_id): Path<i32>,
    State(state): State<AppState>,
) -> Result<Json<Vec<crate::service::v2::Note>>, StatusCode> {
    DbService::get_notes(&state, song_id)
        .await
        .map(Json)
        .map_err(|_| StatusCode::NOT_FOUND)
}

async fn get_song_lyrics(Path(song_id): Path<u32>) -> Result<String, StatusCode> {
    DbService::get_lyrics(song_id)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v2/songs", get(get_songs))
        .route("/v2/songs/{song_id}/notation", get(get_song_notation))
        .route("/v2/songs/{song_id}/lyrics", get(get_song_lyrics))
}
