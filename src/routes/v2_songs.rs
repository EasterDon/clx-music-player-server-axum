use crate::service::songs::DbService;
use actix_web::{HttpResponse, Responder, get, web};

#[get("")]
async fn get_songs(query: web::Data<DbService>) -> impl Responder {
    match query.get_songs().await {
        Ok(songs) => {
            println!("{:#?}", songs);
            HttpResponse::Ok().json(songs)
        }
        Err(err) => {
            println!("{:#?}", err);
            HttpResponse::NotFound().finish()
        }
    }
}

#[get("/notation/{song_id}")]
async fn get_song_notation(song_id: web::Path<u32>, query: web::Data<DbService>) -> impl Responder {
    let song_id = song_id.into_inner();
    match query.get_song_notation(song_id).await {
        Ok(notation) => {
            println!("{:#?}", notation);
            HttpResponse::Ok().json(notation)
        }
        Err(err) => {
            println!("{:#?}", err);
            HttpResponse::NotFound().finish()
        }
    }
}

pub fn config(conf: &mut web::ServiceConfig) {
    let scope = web::scope("/songs")
        .service(get_songs)
        .service(get_song_notation);

    conf.service(scope);
}
