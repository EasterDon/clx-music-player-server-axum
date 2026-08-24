use crate::service::{PgQuery, v3::DbService};
use actix_web::{HttpResponse, Responder, get, web};
use serde::Serialize;

#[derive(Serialize)]
struct ApiResponse<T> {
    data: T,
    message: String,
}

#[get("")]
async fn get_music_list(pg_query: web::Data<PgQuery>) -> impl Responder {
    match DbService::get_music_list(pg_query.get_ref()).await {
        Ok(songs) => HttpResponse::Ok().json(ApiResponse {
            data: songs,
            message: "歌曲列表获取成功".to_string(),
        }),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

#[get("/{music_id}/notation")]
async fn get_notes(music_id: web::Path<i32>, pg_query: web::Data<PgQuery>) -> impl Responder {
    let music_id = music_id.into_inner();
    match DbService::get_notes(pg_query.get_ref(), music_id).await {
        Ok(notes) => HttpResponse::Ok().json(ApiResponse {
            data: notes,
            message: "字母谱获取成功".to_string(),
        }),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

#[get("/{music_id}/lyrics")]
async fn get_lyrics(music_id: web::Path<u32>) -> impl Responder {
    let music_id = music_id.into_inner();
    match DbService::get_lyrics(music_id).await {
        Ok(lyrics) => HttpResponse::Ok().json(ApiResponse {
            data: lyrics,
            message: "歌词获取成功".to_string(),
        }),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

pub fn config(conf: &mut web::ServiceConfig) {
    let music_scope = web::scope("/v3/music")
        .service(get_music_list)
        .service(get_notes)
        .service(get_lyrics);
    conf.service(music_scope);

    let app_scope = web::scope("/v3/app").configure(super::app::config);
    conf.service(app_scope);
}
