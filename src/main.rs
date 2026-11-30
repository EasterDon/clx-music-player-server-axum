use clx_music_player_server::{connect_db, create_app};
use dotenvy::dotenv;
use std::path::PathBuf;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    dotenv().ok();

    let port = std::env::var("PORT")
        .expect("请在.env文件中设置端口号")
        .parse::<u16>()
        .expect("请确保.env文件中的PORT为合法端口号");
    let database_url = std::env::var("DATABASE_URL").expect("请在.env文件中设置数据库地址");
    let public_base_url =
        std::env::var("PUBLIC_BASE_URL").expect("请在.env文件中设置 PUBLIC_BASE_URL");
    let assets_path = PathBuf::from(
        std::env::var("ASSETS_PATH").expect("请在.env文件中设置 ASSETS_PATH"),
    );

    let state = connect_db(&database_url, public_base_url, assets_path)
        .await
        .expect("数据库连接池创建失败");

    let app = create_app(state);

    let listener = TcpListener::bind(("127.0.0.1", port))
        .await
        .unwrap_or_else(|e| panic!("绑定 127.0.0.1:{port} 失败: {e}"));

    println!("listening on http://127.0.0.1:{port}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("服务运行失败");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
