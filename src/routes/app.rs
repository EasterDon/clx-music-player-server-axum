use crate::service::PgQuery;
use actix_web::{HttpResponse, Responder, get, web};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct AppInfo {
    id: i32,
    announcement: String,
    app_version: String,
    app_download_link: String,
    app_version_description: String,
    android_version: String,
}

impl AppInfo {
    pub async fn get_app_information(pg_query: &PgQuery) -> Result<AppInfo, sqlx::Error> {
        let app_info = sqlx::query_as!(AppInfo, "SELECT * FROM app ORDER BY id DESC LIMIT 1")
            .fetch_one(&pg_query.pool)
            .await?;
        Ok(app_info)
    }
}

#[get("")]
async fn get_app_info(pg_query: web::Data<PgQuery>) -> impl Responder {
    match AppInfo::get_app_information(pg_query.get_ref()).await {
        Ok(songs) => HttpResponse::Ok().json(songs),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

pub fn config(conf: &mut web::ServiceConfig) {
    let scope = web::scope("/app").service(get_app_info);
    conf.service(scope);
}
