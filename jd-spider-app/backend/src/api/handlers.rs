use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

use super::cookie_store::CookieStorage;
use crate::spider::JdSpider;
use crate::types::{ApiResponse, CookieSaveRequest, HealthResponse, Product, SearchRequest};

#[derive(Clone)]
pub struct AppState {
    pub spider: Arc<RwLock<JdSpider>>,
    pub cookie_storage: Arc<CookieStorage>,
}

impl AppState {
    pub async fn new() -> Self {
        let storage_path = std::env::var("COOKIE_STORAGE_PATH")
            .unwrap_or_else(|_| "data/cookies.json".to_string());
        
        let cookie_storage = CookieStorage::new(&storage_path);
        let mut spider = JdSpider::new();
        
        let cookies = cookie_storage.get_all_cookies();
        if !cookies.is_empty() {
            for cookie in &cookies {
                spider.set_cookies(&cookie.domain, cookies.clone());
            }
            log::info!("Loaded {} cookies from storage", cookies.len());
        }
        
        Self {
            spider: Arc::new(RwLock::new(spider)),
            cookie_storage: Arc::new(cookie_storage),
        }
    }
}

pub async fn health_check() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(HealthResponse {
            status: "healthy".to_string(),
            timestamp: chrono::Local::now().to_rfc3339(),
            version: "1.0.0".to_string(),
        }),
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResponseData {
    pub keyword: String,
    pub page: usize,
    pub total_pages: usize,
    pub products: Vec<Product>,
    pub total_count: usize,
}

pub async fn search_products(
    State(state): State<AppState>,
    Json(req): Json<SearchRequest>,
) -> impl IntoResponse {
    log::info!("Search request: keyword={}, pages={}", req.keyword, req.pages);

    if req.keyword.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<SearchResponseData>::error("Keyword cannot be empty")),
        );
    }

    let pages = if req.pages == 0 { 1 } else { req.pages.min(10) };
    let start_page = req.start_page.unwrap_or(1);

    let spider = state.spider.read().await;
    
    match spider.search(&req.keyword, pages, Some(start_page)).await {
        Ok(products) => {
            let response = SearchResponseData {
                keyword: req.keyword.clone(),
                page: start_page,
                total_pages: start_page + pages - 1,
                total_count: products.len(),
                products,
            };

            (
                StatusCode::OK,
                Json(ApiResponse::success(response)),
            )
        }
        Err(e) => {
            log::error!("Search failed: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error(&format!("Search failed: {}", e))),
            )
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CookieStatus {
    pub has_cookies: bool,
    pub cookie_count: usize,
    pub domains: Vec<String>,
}

pub async fn get_cookies(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let cookies = state.cookie_storage.get_all_cookies();
    let mut domains = std::collections::HashSet::new();
    
    for cookie in &cookies {
        domains.insert(cookie.domain.clone());
    }

    let status = CookieStatus {
        has_cookies: !cookies.is_empty(),
        cookie_count: cookies.len(),
        domains: domains.into_iter().collect(),
    };

    (
        StatusCode::OK,
        Json(ApiResponse::success(status)),
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CookieSaveResult {
    pub success: bool,
    pub count: usize,
    pub message: String,
}

pub async fn save_cookies(
    State(state): State<AppState>,
    Json(req): Json<CookieSaveRequest>,
) -> impl IntoResponse {
    log::info!("Save cookies request received");

    if req.cookies_json.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<CookieSaveResult>::error("Cookie JSON cannot be empty")),
        );
    }

    let cookies = match state.cookie_storage.parse_cookie_json(&req.cookies_json) {
        Ok(c) => c,
        Err(e) => {
            log::error!("Failed to parse cookies: {}", e);
            return (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse::<CookieSaveResult>::error(&format!("Invalid cookie JSON: {}", e))),
            );
        }
    };

    if let Err(e) = state.cookie_storage.save(cookies.clone()) {
        log::error!("Failed to save cookies: {}", e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<CookieSaveResult>::error(&format!("Failed to save cookies: {}", e))),
        );
    }

    {
        let mut spider = state.spider.write().await;
        *spider = JdSpider::new();
        for cookie in &cookies {
            spider.set_cookies(&cookie.domain, cookies.clone());
        }
    }

    let result = CookieSaveResult {
        success: true,
        count: cookies.len(),
        message: format!("Successfully saved {} cookies", cookies.len()),
    };

    log::info!("Saved {} cookies", cookies.len());

    (
        StatusCode::OK,
        Json(ApiResponse::success(result)),
    )
}

pub async fn clear_cookies(
    State(state): State<AppState>,
) -> impl IntoResponse {
    if let Err(e) = state.cookie_storage.clear() {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error(&format!("Failed to clear cookies: {}", e))),
        );
    }

    {
        let mut spider = state.spider.write().await;
        *spider = JdSpider::new();
    }

    log::info!("Cookies cleared");

    (
        StatusCode::OK,
        Json(ApiResponse::success(())),
    )
}
