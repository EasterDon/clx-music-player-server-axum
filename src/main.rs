mod routes;
mod service;

use actix_web::{App, HttpResponse, HttpServer, Responder, get, web};
use dotenv::dotenv;
use service::DbService;
use sqlx::mysql::MySqlPoolOptions;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    let mysql_options = std::env::var("db_path").expect("请在.env文件中设置数据库地址");
    let pool = MySqlPoolOptions::new()
        .max_connections(10)
        .connect(&mysql_options)
        .await
        .expect("数据库线程池创建出错");

    let db_service = DbService::new(pool);
    let db_service = web::Data::new(db_service);

    HttpServer::new(move || {
        App::new()
            .app_data(db_service.clone())
            .service(hello)
            // 软件数据接口
            .configure(routes::app::config)
            // 初版 api 兼容留存
            .configure(routes::v1_songs::config)
            // v2 api
            .configure(routes::v2_songs::config)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello world!")
}
