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

/// 分页曲库页
#[derive(Serialize)]
pub struct MusicListPage {
    pub items: Vec<Music>,
    pub page: u32,
    pub page_size: u32,
    pub total: u64,
}

/// 查询参数先收成字符串，再在服务层校验，避免 serde 反序列化失败落到非 `{ error }` 体。
#[derive(Deserialize)]
pub struct MusicListQuery {
    pub page: Option<String>,
    pub page_size: Option<String>,
    pub q: Option<String>,
}

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 40;
const MAX_PAGE_SIZE: u32 = 100;

fn parse_u32_param(
    raw: Option<&str>,
    invalid_msg: &str,
) -> Result<Option<u32>, AppError> {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let n: i64 = s
        .parse()
        .map_err(|_| AppError::BadRequest(invalid_msg.into()))?;
    if n < 1 {
        return Err(AppError::BadRequest(invalid_msg.into()));
    }
    u32::try_from(n)
        .map(Some)
        .map_err(|_| AppError::BadRequest(invalid_msg.into()))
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

#[derive(Debug, FromRow)]
struct CountRow {
    total: i64,
}

impl DbService {
    /// 分页查询歌曲列表；`q` 匹配曲名或作者（不区分大小写）
    pub async fn get_music_list(
        pg_query: &PgQuery,
        query: MusicListQuery,
    ) -> Result<MusicListPage, AppError> {
        let page = parse_u32_param(query.page.as_deref(), "page 必须为正整数")?
            .unwrap_or(DEFAULT_PAGE);
        let page_size_msg = format!("page_size 须为 1–{MAX_PAGE_SIZE}");
        let page_size = match parse_u32_param(query.page_size.as_deref(), &page_size_msg)? {
            None => DEFAULT_PAGE_SIZE,
            Some(n) if n <= MAX_PAGE_SIZE => n,
            Some(_) => return Err(AppError::BadRequest(page_size_msg)),
        };
        let q = query.q.unwrap_or_default().trim().to_string();
        let offset = i64::from(page.saturating_sub(1)) * i64::from(page_size);

        let count = sqlx::query_as::<_, CountRow>(
            r#"SELECT COUNT(*)::bigint AS total FROM music
               WHERE ($1 = '' OR name ILIKE '%' || $1 || '%' OR author ILIKE '%' || $1 || '%')"#,
        )
        .bind(&q)
        .fetch_one(&pg_query.pool)
        .await?;

        let rows = sqlx::query_as::<_, MusicRow>(
            r#"SELECT id, name, author FROM music
               WHERE ($1 = '' OR name ILIKE '%' || $1 || '%' OR author ILIKE '%' || $1 || '%')
               ORDER BY id
               LIMIT $2 OFFSET $3"#,
        )
        .bind(&q)
        .bind(i64::from(page_size))
        .bind(offset)
        .fetch_all(&pg_query.pool)
        .await?;

        let base = &pg_query.public_base_url;
        let items = rows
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
            .collect();

        Ok(MusicListPage {
            items,
            page,
            page_size,
            total: u64::try_from(count.total.max(0)).unwrap_or(0),
        })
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
