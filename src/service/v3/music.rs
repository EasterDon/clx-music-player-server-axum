use super::DbService;
use crate::service::PgQuery;
use actix_web::error::{ErrorBadRequest, ErrorInternalServerError, ErrorNotFound};
use serde::{Deserialize, Serialize};
use std::io::Read;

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
    pub async fn get_music_list(pg_query: &PgQuery) -> Result<Vec<Music>, sqlx::Error> {
        sqlx::query_as!(Music, "SELECT * FROM music")
            .fetch_all(&pg_query.pool)
            .await
    }

    /// 通过 id 获取字母谱
    pub async fn get_notes(pg_query: &PgQuery, song_id: i32) -> actix_web::Result<Vec<Note>> {
        let result = sqlx::query_as!(SqlNotes, "SELECT notes FROM notation WHERE id=$1", song_id)
            .fetch_one(&pg_query.pool)
            .await
            .map_err(|e| match e {
                sqlx::Error::RowNotFound => ErrorNotFound("未找到该歌曲字母谱"),
                _ => ErrorInternalServerError("数据库出错"),
            })?;
        let notes: Vec<Note> = serde_json::from_value(result.notes).map_err(ErrorBadRequest)?;
        Ok(notes)
    }

    /// 通过 id 获取歌词
    pub async fn get_lyrics(song_id: u32) -> Result<String, std::io::Error> {
        let path = format!("public/songs/{}/music.lrc", song_id);
        let path = std::path::Path::new(&path);
        let mut lyrics_file = std::fs::File::open(&path)?;
        let mut content = String::new();
        lyrics_file.read_to_string(&mut content)?;

        Ok(content)
    }
}
