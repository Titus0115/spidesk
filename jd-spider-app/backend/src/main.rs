mod api;
mod spider;
mod types;

use api::handlers::AppState;
use api::router::create_router;
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));
    
    let state = AppState::new().await;
    let app = create_router(state);
    
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("========================================");
    println!("  JD Spider Backend Server");
    println!("========================================");
    println!("  Listening on http://{}", addr);
    println!("========================================");
    
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
