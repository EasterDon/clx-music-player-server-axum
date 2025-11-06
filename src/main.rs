mod routes;
mod service;

use actix_web::{App, HttpServer, web::Data};
use dotenv::dotenv;
use service::PgQuery;
use sqlx::postgres::PgPoolOptions;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    dotenv().ok();

    let port = std::env::var("port")
        .expect("请在.env文件中设置端口号")
        .parse::<u16>()
        .expect("请取保.env文件中的port为合法端口号");
    let psql_options = std::env::var("DATABASE_URL").expect("请在.env文件中设置数据库地址");
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&psql_options)
        .await
        .expect("数据库线程池创建出错");

    let pool = PgQuery::new(pool);
    HttpServer::new(move || {
        App::new()
            .app_data(Data::new(pool.clone()))
            // 初版软件数据接口
            .configure(routes::app::config)
            // 初版 api 兼容留存
            .configure(routes::v1::router::config)
            // v2 api
            .configure(routes::v2::router::config)
            // v3 api
            .configure(routes::v3::router::config)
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
