use crate::service::DbService;
use actix_web::{HttpResponse, Responder, get, web};

#[get("")]
async fn get_songs(query: web::Data<DbService>) -> impl Responder {
    match query.v2_get_songs().await {
        Ok(songs) => HttpResponse::Ok().json(songs),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

#[get("/{song_id}/notation")]
async fn get_song_notation(song_id: web::Path<u32>, query: web::Data<DbService>) -> impl Responder {
    let song_id = song_id.into_inner();
    match query.v2_get_song_notation(song_id).await {
        Ok(notation) => HttpResponse::Ok().json(notation),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

pub fn config(conf: &mut web::ServiceConfig) {
    let scope = web::scope("/v2/songs")
        .service(get_songs)
        .service(get_song_notation);

    conf.service(scope);
}
