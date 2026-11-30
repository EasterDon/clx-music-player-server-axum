use crate::error::AppError;
use crate::service::{AppState, v1::DbService};
use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};

async fn get_songs(
    State(state): State<AppState>,
) -> Result<Json<Vec<crate::service::v1::Music>>, AppError> {
    Ok(Json(DbService::get_music_list(&state).await?))
}

async fn get_song_notation(
    Path(music_id): Path<i32>,
    State(state): State<AppState>,
) -> Result<String, AppError> {
    DbService::get_notes(&state, music_id).await
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/musics", get(get_songs))
        .route("/musics/{music_id}", get(get_song_notation))
}
