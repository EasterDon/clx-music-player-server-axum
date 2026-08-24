use crate::service::{PgQuery, v3::DbService};
use actix_web::{HttpResponse, Responder, get, web};
use serde::Serialize;

#[derive(Serialize)]
struct ApiResponse<T> {
    data: T,
    message: String,
}

#[get("")]
async fn get_app_information(pg_query: web::Data<PgQuery>) -> impl Responder {
    match DbService::get_app_information(pg_query.get_ref()).await {
        Ok(app_info) => HttpResponse::Ok().json(ApiResponse {
            data: app_info,
            message: "获取软件信息成功".to_string(),
        }),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

pub fn config(conf: &mut web::ServiceConfig) {
    conf.service(get_app_information);
}
