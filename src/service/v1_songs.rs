use super::DbService;
use serde::{Deserialize, Serialize};

// 歌曲模型
#[derive(Serialize)]
pub struct V1Song {
    id: u32,
    name: String,
    author: String,
    cover_url: String,
    mp3_url: String,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum V1NotationElement {
    Number(u32),
    Text(String),
}
#[derive(Serialize)]
pub struct V1NotationFromSql {
    notation: Vec<u8>,
    // notation: Vec<NotationElement>,
}

#[derive(Serialize)]
pub struct V1NotationResult {
    music_array: String,
}

impl DbService {
    // 查询歌曲
    pub async fn v1_get_songs(&self) -> Result<Vec<V1Song>, sqlx::Error> {
        sqlx::query_as!(
            V1Song,
            // cover_url 和 mp3_url 实际上没用处
            // 但因为客户端代码丢失了一次，忘了客户端有没有用到它
            // 就留着罢 _(:3」∠)_
            "SELECT id,name,author,'' as cover_url,'' as mp3_url FROM songs"
        )
        .fetch_all(&self.pool)
        .await
    }
    pub async fn v1_get_song_notation(
        &self,
        song_id: u32,
    ) -> Result<V1NotationResult, sqlx::Error> {
        let result = sqlx::query_as!(
            V1NotationFromSql,
            "SELECT notation FROM songs WHERE id=?",
            song_id
        )
        .fetch_one(&self.pool)
        .await?;
        let json_string = match String::from_utf8(result.notation) {
            Ok(string) => string,
            Err(_) => "".to_owned(),
        };
        Ok(V1NotationResult {
            music_array: json_string,
        })
    }
}
