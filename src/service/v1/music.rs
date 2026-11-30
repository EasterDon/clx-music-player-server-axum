use super::DbService;
use crate::error::AppError;
use crate::service::PgQuery;
use serde::Serialize;

// 歌曲模型
#[derive(Serialize)]
pub struct Music {
    id: i32,
    name: String,
    author: String,
    mp3_url: Option<String>,
    cover_url: Option<String>,
}

impl DbService {
    pub async fn get_music_list(pg_query: &PgQuery) -> Result<Vec<Music>, AppError> {
        Ok(sqlx::query_as!(
            Music,
            "SELECT id,name,author,'' as mp3_url,'' as cover_url FROM music"
        )
        .fetch_all(&pg_query.pool)
        .await?)
    }

    pub async fn get_notes(pg_query: &PgQuery, music_id: i32) -> Result<String, AppError> {
        let (notes_json_string,): (String,) = sqlx::query_as(
            "SELECT notes::text FROM notation WHERE id = $1", // ::text 转换
        )
        .bind(music_id)
        .fetch_one(&pg_query.pool)
        .await?;
        Ok(notes_json_string)
    }
}
