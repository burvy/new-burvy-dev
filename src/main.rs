use axum::Router;
use tower_http::services::ServeDir;

const LOCAL_IP: &str = "127.0.0.1:3000";

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new().fallback_service(ServeDir::new("site"));

    let listener = tokio::net::TcpListener::bind(LOCAL_IP).await?;
    println!("listening on {}", LOCAL_IP);

    axum::serve(listener, app).await
}
