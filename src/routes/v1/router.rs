use crate::service::{AppState, v1::DbService};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};

async fn get_songs(State(state): State<AppState>) -> Result<Json<Vec<crate::service::v1::Music>>, StatusCode> {
    DbService::get_music_list(&state)
        .await
        .map(Json)
        .map_err(|_| StatusCode::NOT_FOUND)
}

async fn get_song_notation(
    Path(music_id): Path<i32>,
    State(state): State<AppState>,
) -> Result<String, StatusCode> {
    DbService::get_notes(&state, music_id)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/musics", get(get_songs))
        .route("/musics/{music_id}", get(get_song_notation))
}
