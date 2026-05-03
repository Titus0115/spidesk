use axum::{
    extract::DefaultBodyLimit,
    routing::{get, post, delete},
    Router,
};
use tower_http::cors::{Any, CorsLayer};

use super::handlers::{self, AppState};

pub fn create_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/health", get(handlers::health_check))
        .route("/api/v1/health", get(handlers::health_check))
        .route("/api/v1/search", post(handlers::search_products))
        .route("/api/v1/cookies", get(handlers::get_cookies))
        .route("/api/v1/cookies", post(handlers::save_cookies))
        .route("/api/v1/cookies", delete(handlers::clear_cookies))
        .layer(cors)
        .layer(DefaultBodyLimit::max(10 * 1024 * 1024))
        .with_state(state)
}
