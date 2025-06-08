use serde::{Deserialize, Serialize};
use serde_json::from_str;
use sqlx::mysql::MySqlPool;

// 用户模型（也可以放在 models.rs）
#[derive(Debug, Serialize)]
pub struct Song {
    pub id: u32,
    pub name: String,
    pub author: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum NotationElement {
    Number(u32),
    Text(String),
}
#[derive(Debug, Serialize)]
pub struct NotationFromSql {
    notation: Vec<u8>,
    // notation: Vec<NotationElement>,
}

// 数据库服务
pub struct DbService {
    pool: MySqlPool, // 私有字段，外部不能直接访问
}

impl DbService {
    // 初始化方法
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    // 查询歌曲
    pub async fn get_songs(&self) -> Result<Vec<Song>, sqlx::Error> {
        sqlx::query_as!(Song, "SELECT id,name,author FROM songs")
            .fetch_all(&self.pool) // 使用服务内部的 pool
            .await
    }

    pub async fn get_song_notation(
        &self,
        song_id: u32,
    ) -> Result<Vec<NotationElement>, sqlx::Error> {
        // pub async fn get_song_notation(&self, song_id: u32) {
        let result = sqlx::query_as!(
            NotationFromSql,
            "SELECT notation FROM songs WHERE id=?",
            song_id
        )
        .fetch_one(&self.pool)
        .await?;
        let json_string = String::from_utf8(result.notation).expect("解析 Vec<u8> 出错");
        let notation: Vec<NotationElement> = from_str(&json_string).expect("解析出错");
        println!("{:?}", notation);
        Ok(notation)
    }
}
