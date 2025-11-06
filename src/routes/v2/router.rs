use crate::service::{PgQuery, v2::DbService};
use actix_web::{HttpResponse, Responder, get, web};

#[get("")]
async fn get_songs(pg_query: web::Data<PgQuery>) -> impl Responder {
    match DbService::get_music_list(pg_query.get_ref()).await {
        Ok(songs) => HttpResponse::Ok().json(songs),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

#[get("/{song_id}/notation")]
async fn get_song_notation(song_id: web::Path<i32>, pg_query: web::Data<PgQuery>) -> impl Responder {
    let song_id = song_id.into_inner();
    match DbService::get_notes(pg_query.get_ref(), song_id).await {
        Ok(notation) => HttpResponse::Ok().json(notation),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

#[get("/{song_id}/lyrics")]
async fn get_song_lyrics(song_id: web::Path<u32>) -> impl Responder {
    let song_id = song_id.into_inner();
    match DbService::get_lyrics(song_id).await {
        Ok(lyrics) => HttpResponse::Ok()
            .content_type("text/plain; charset=utf-8")
            .body(lyrics),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

pub fn config(conf: &mut web::ServiceConfig) {
    let scope = web::scope("/v2/songs")
        .service(get_songs)
        .service(get_song_notation)
        .service(get_song_lyrics);

    conf.service(scope);
}
