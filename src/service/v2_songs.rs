use std::io::Read;

use super::DbService;
use serde::{Deserialize, Serialize};
use serde_json::from_str;

// 歌曲模型
#[derive(Serialize)]
pub struct V2Song {
    pub id: u32,
    pub name: String,
    pub author: String,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum V2NotationElement {
    Number(u32),
    Text(String),
}
#[derive(Debug, Serialize)]
pub struct V2NotationFromSql {
    notation: Vec<u8>,
    // notation: Vec<NotationElement>,
}

impl DbService {
    // 查询歌曲
    pub async fn v2_get_songs(&self) -> Result<Vec<V2Song>, sqlx::Error> {
        sqlx::query_as!(V2Song, "SELECT id,name,author FROM songs")
            .fetch_all(&self.pool)
            .await
    }

    pub async fn v2_get_song_notation(
        &self,
        song_id: u32,
    ) -> Result<Vec<V2NotationElement>, sqlx::Error> {
        let result = sqlx::query_as!(
            V2NotationFromSql,
            "SELECT notation FROM songs WHERE id=?",
            song_id
        )
        .fetch_one(&self.pool)
        .await?;
        let json_string = match String::from_utf8(result.notation) {
            Ok(string) => string,
            Err(_) => "".to_owned(),
        };
        let notation: Vec<V2NotationElement> = match from_str(&json_string) {
            Ok(notation) => notation,
            Err(_) => vec![],
        };
        Ok(notation)
    }

    pub async fn v2_get_song_lyrics(&self, song_id: u32) -> Result<String, std::io::Error> {
        let path = format!("public/songs/{}/music.lrc", song_id);
        let path = std::path::Path::new(&path);
        let mut lyrics_file = std::fs::File::open(&path)?;
        let mut content = String::new();
        lyrics_file.read_to_string(&mut content)?;

        Ok(content)
    }
}
