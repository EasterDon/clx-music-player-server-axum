mod app;
mod music;

pub use app::AppInfo;
pub use music::{Music, MusicListPage, MusicListQuery, Note};

use sqlx::postgres::PgPool;
use std::path::PathBuf;

/// 应用共享状态。`PgPool` 内部基于 `Arc`，`Clone` 成本很低。
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub public_base_url: String,
    pub assets_path: PathBuf,
}

impl AppState {
    pub fn new(pool: PgPool, public_base_url: String, assets_path: PathBuf) -> Self {
        Self {
            pool,
            public_base_url: public_base_url.trim_end_matches('/').to_string(),
            assets_path,
        }
    }
}

pub type PgQuery = AppState;

pub struct DbService;
