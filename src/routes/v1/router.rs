use crate::service::{PgQuery, v1::DbService};
use actix_web::{HttpResponse, Responder, get, web};

#[get("")]
async fn get_songs(pg_query: web::Data<PgQuery>) -> impl Responder {
    match DbService::get_music_list(pg_query.get_ref()).await {
        Ok(songs) => HttpResponse::Ok().json(songs),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

#[get("/{music_id}")]
async fn get_song_notation(
    music_id: web::Path<i32>,
    pg_query: web::Data<PgQuery>,
) -> impl Responder {
    let music_id = music_id.into_inner();
    match DbService::get_notes(pg_query.get_ref(), music_id).await {
        Ok(notation) => HttpResponse::Ok()
            .content_type("text/plain; charset=utf-8")
            .body(notation),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

pub fn config(conf: &mut web::ServiceConfig) {
    let scope = web::scope("/musics")
        .service(get_songs)
        .service(get_song_notation);

    conf.service(scope);
}
