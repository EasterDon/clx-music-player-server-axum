mod routes;
mod service;

use actix_web::{App, HttpServer, web};
use dotenv::dotenv;
use service::DbService;
use sqlx::mysql::MySqlPoolOptions;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    let port = std::env::var("port")
        .expect("请在.env文件中设置端口号")
        .parse::<u16>()
        .expect("请取保.env文件中的port为合法端口号");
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
            // 软件数据接口
            .configure(routes::app::config)
            // 初版 api 兼容留存
            .configure(routes::v1_songs::config)
            // v2 api
            .configure(routes::v2_songs::config)
            // 静态资源文件
            .service(
                actix_files::Files::new("/", "./public")
                    .index_file("index.html")
                    .prefer_utf8(true),
            )
    })
    .bind(("127.0.0.1", port))?
    .run()
    .await
}
