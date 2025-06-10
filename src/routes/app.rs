use crate::service::DbService;
use actix_web::{HttpResponse, Responder, get, web};

#[get("")]
async fn get_app_info(query: web::Data<DbService>) -> impl Responder {
    match query.get_app_information().await {
        Ok(songs) => HttpResponse::Ok().json(songs),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

pub fn config(conf: &mut web::ServiceConfig) {
    let scope = web::scope("/app").service(get_app_info);
    conf.service(scope);
}
