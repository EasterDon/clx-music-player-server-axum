use super::DbService;
use crate::error::AppError;
use crate::service::PgQuery;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, FromRow)]
struct MusicRow {
    id: i32,
    name: String,
    author: String,
}

/// 歌曲模型（含后端拼好的绝对媒体 URL）
#[derive(Serialize)]
pub struct Music {
    pub id: u64,
    pub name: String,
    pub author: String,
    pub mp3_url: String,
    pub cover_url: String,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum Note {
    Number(i32),
    Text(String),
}

#[derive(Debug, FromRow)]
struct SqlNotes {
    notes: serde_json::Value,
}

impl DbService {
    /// 查询歌曲列表
    pub async fn get_music_list(pg_query: &PgQuery) -> Result<Vec<Music>, AppError> {
        let rows = sqlx::query_as::<_, MusicRow>("SELECT id, name, author FROM music ORDER BY id")
            .fetch_all(&pg_query.pool)
            .await?;
        let base = &pg_query.public_base_url;
        Ok(rows
            .into_iter()
            .map(|row| {
                let id = u64::try_from(row.id).unwrap_or(0);
                Music {
                    id,
                    name: row.name,
                    author: row.author,
                    mp3_url: format!("{base}/clx/media/{id}/music.mp3"),
                    cover_url: format!("{base}/clx/media/{id}/music.jpg"),
                }
            })
            .collect())
    }

    /// 通过 id 获取字母谱
    pub async fn get_notes(pg_query: &PgQuery, song_id: u64) -> Result<Vec<Note>, AppError> {
        let result = sqlx::query_as::<_, SqlNotes>("SELECT notes FROM notation WHERE id = $1")
            .bind(song_id as i64)
            .fetch_one(&pg_query.pool)
            .await?;
        let notes: Vec<Note> =
            serde_json::from_value(result.notes).map_err(|_| AppError::Internal)?;
        Ok(notes)
    }

    /// 通过 id 获取歌词
    pub async fn get_lyrics(pg_query: &PgQuery, song_id: u64) -> Result<String, AppError> {
        let path = pg_query.assets_path.join(format!("{song_id}/music.lrc"));
        Ok(tokio::fs::read_to_string(path).await?)
    }
}
