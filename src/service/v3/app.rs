use serde::{Deserialize, Serialize};

use super::DbService;
use crate::error::AppError;
use crate::service::PgQuery;

#[derive(Serialize, Deserialize)]
pub struct AppInfo {
    id: i32,
    announcement: String,
    app_version: String,
    app_download_link: String,
    app_version_description: String,
    android_version: String,
}

impl DbService {
    pub async fn get_app_information(pg_query: &PgQuery) -> Result<AppInfo, AppError> {
        Ok(
            sqlx::query_as!(AppInfo, "SELECT * FROM app ORDER BY id DESC LIMIT 1")
                .fetch_one(&pg_query.pool)
                .await?,
        )
    }
}
