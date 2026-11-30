use super::DbService;
use crate::error::AppError;
use crate::service::PgQuery;
use serde::{Deserialize, Serialize};

/// 歌曲模型
#[derive(Serialize)]
pub struct Music {
    pub id: i32,
    pub name: String,
    pub author: String,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum Note {
    Number(i32),
    Text(String),
}

#[derive(Debug, Serialize)]
pub struct SqlNotes {
    notes: serde_json::Value,
}

impl DbService {
    /// 查询歌曲
    pub async fn get_music_list(pg_query: &PgQuery) -> Result<Vec<Music>, AppError> {
        Ok(sqlx::query_as!(Music, "SELECT * FROM music")
            .fetch_all(&pg_query.pool)
            .await?)
    }

    /// 通过 id 获取字母谱
    pub async fn get_notes(pg_query: &PgQuery, song_id: i32) -> Result<Vec<Note>, AppError> {
        let result = sqlx::query_as!(SqlNotes, "SELECT notes FROM notation WHERE id=$1", song_id)
            .fetch_one(&pg_query.pool)
            .await?;
        // Stored JSON that fails to parse is a server-side data issue, not a client bad request.
        let notes: Vec<Note> =
            serde_json::from_value(result.notes).map_err(|_| AppError::Internal)?;
        Ok(notes)
    }

    /// 通过 id 获取歌词
    pub async fn get_lyrics(song_id: u32) -> Result<String, AppError> {
        let path = format!("public/songs/{song_id}/music.lrc");
        Ok(tokio::fs::read_to_string(path).await?)
    }
}
