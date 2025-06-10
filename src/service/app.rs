use super::DbService;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct AppInfo {
    id: u32,
    announcement: String,
    app_version: String,
    app_download_link: String,
    app_version_description: String,
}

impl DbService {
    pub async fn get_app_information(&self) -> Result<AppInfo, sqlx::Error> {
        let app_info = sqlx::query_as!(AppInfo, "SELECT * FROM app ORDER BY id DESC LIMIT 1")
            .fetch_one(&self.pool)
            .await?;
        Ok(app_info)
    }
}
