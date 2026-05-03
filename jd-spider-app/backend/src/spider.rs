use super::types::{CookieItem, Product};
use regex::Regex;
use reqwest::header;
use scraper::{Html, Selector};
use std::collections::{HashMap, HashSet};
use std::time::Duration;

pub struct JdSpider {
    client: reqwest::Client,
    cookies: HashMap<String, Vec<CookieItem>>,
    delay_secs: u64,
}

impl JdSpider {
    pub fn new() -> Self {
        let mut default_headers = header::HeaderMap::new();
        default_headers.insert(
            header::USER_AGENT,
            header::HeaderValue::from_static(
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
            ),
        );
        default_headers.insert(
            header::ACCEPT,
            header::HeaderValue::from_static("text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8"),
        );
        default_headers.insert(
            header::ACCEPT_LANGUAGE,
            header::HeaderValue::from_static("zh-CN,zh;q=0.9,en;q=0.8"),
        );

        let client_builder = reqwest::Client::builder()
            .timeout(Duration::from_secs(60))
            .default_headers(default_headers)
            .cookie_store(true);

        Self {
            client: client_builder.build().unwrap(),
            cookies: HashMap::new(),
            delay_secs: 2,
        }
    }

    pub fn set_cookies(&mut self, domain: &str, cookies: Vec<CookieItem>) {
        self.cookies.insert(domain.to_string(), cookies);
    }

    pub fn get_cookies_for_domain(&self, domain: &str) -> String {
        let mut cookie_parts = Vec::new();
        
        if let Some(cookies) = self.cookies.get(domain) {
            for cookie in cookies {
                if !cookie.is_expired() {
                    cookie_parts.push(format!("{}={}", cookie.name, cookie.value));
                }
            }
        }
        
        cookie_parts.join("; ")
    }

    pub async fn search(
        &self,
        keyword: &str,
        pages: usize,
        start_page: Option<usize>,
    ) -> Result<Vec<Product>, String> {
        let mut all_products = Vec::new();
        let mut seen_ids = HashSet::new();

        let start = start_page.unwrap_or(1);
        let end = start + pages - 1;

        for page in start..=end {
            log::info!("Crawling page {}/{} (keyword: {})", page, end, keyword);
            
            let search_url = self.build_search_url(keyword, page);
            let html = match self.fetch_page(&search_url).await {
                Ok(h) => h,
                Err(e) => {
                    log::error!("Failed to fetch page {}: {}", page, e);
                    continue;
                }
            };

            let products = self.parse_products(&html, &mut seen_ids);
            log::info!("Found {} products on page {}", products.len(), page);

            if !products.is_empty() {
                let sku_ids: Vec<&str> = products.iter().map(|p| p.product_id.as_str()).collect();
                let prices = self.fetch_prices(&sku_ids).await;
                
                for mut product in products {
                    if let Some((price, original_price)) = prices.get(&product.product_id) {
                        product.price = *price;
                        product.original_price = *original_price;
                    }
                    all_products.push(product);
                }
            }

            if page < end {
                tokio::time::sleep(Duration::from_secs(self.delay_secs)).await;
            }
        }

        Ok(all_products)
    }

    fn build_search_url(&self, keyword: &str, page: usize) -> String {
        let skip = (page - 1) * 30;
        let encoded = url::form_urlencoded::byte_serialize(keyword.as_bytes()).collect::<String>();
        format!(
            "https://search.jd.com/Search?keyword={}&enc=utf-8&wq={}&s={}&page={}",
            encoded, encoded, skip, page
        )
    }

    async fn fetch_page(&self, url: &str) -> Result<String, String> {
        let cookie_header = self.get_cookies_for_domain("jd.com");
        
        let mut request = self
            .client
            .get(url)
            .header("Referer", "https://www.jd.com/");

        if !cookie_header.is_empty() {
            request = request.header(header::COOKIE, cookie_header);
        }

        let resp = request
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        resp.text().await.map_err(|e| format!("Failed to read response: {}", e))
    }

    async fn fetch_json(&self, url: &str) -> Result<String, String> {
        let cookie_header = self.get_cookies_for_domain("jd.com");
        
        let mut request = self
            .client
            .get(url)
            .header("Referer", "https://search.jd.com/");

        if !cookie_header.is_empty() {
            request = request.header(header::COOKIE, cookie_header);
        }

        let resp = request
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        resp.text().await.map_err(|e| format!("Failed to read response: {}", e))
    }

    fn parse_products(&self, html: &str, seen_ids: &mut HashSet<String>) -> Vec<Product> {
        let mut products = Vec::new();
        let document = Html::parse_document(html);
        
        let sku_re = Regex::new(r#"data-sku="(\d+)""#).unwrap();
        let now = chrono::Local::now();

        for cap in sku_re.captures_iter(html) {
            let sku_id = cap.get(1).unwrap().as_str().to_string();
            if !seen_ids.insert(sku_id.clone()) {
                continue;
            }

            let name = self.extract_product_name(html, &sku_id);
            let image_url = self.extract_image_url(html, &sku_id);
            let shop_name = self.extract_shop_name(html, &sku_id);

            products.push(Product {
                product_id: sku_id,
                name: if name.is_empty() {
                    format!("京东商品 (SKU: {})", &cap.get(1).unwrap().as_str())
                } else {
                    name
                },
                price: 0.0,
                original_price: 0.0,
                currency: "¥".to_string(),
                url: format!("https://item.jd.com/{}.html", cap.get(1).unwrap().as_str()),
                image_url,
                shop_name,
                shop_type: String::new(),
                comment_count: 0,
                crawl_time: now,
            });
        }

        products
    }

    fn extract_product_name(&self, html: &str, sku_id: &str) -> String {
        let pattern = format!(r#"data-sku="{}"[\s\S]*?<em[^>]*>(.*?)</em>"#, sku_id);
        if let Ok(re) = Regex::new(&pattern) {
            if let Some(cap) = re.captures(html) {
                if let Some(m) = cap.get(1) {
                    let raw = m.as_str();
                    let clean = Regex::new(r"<[^>]+>").unwrap();
                    return clean.replace_all(raw, "").trim().to_string();
                }
            }
        }
        String::new()
    }

    fn extract_image_url(&self, html: &str, sku_id: &str) -> String {
        let pattern = format!(r#"data-sku="{}"[\s\S]*?data-lazy-img="//([^"]+)""#, sku_id);
        if let Ok(re) = Regex::new(&pattern) {
            if let Some(cap) = re.captures(html) {
                if let Some(m) = cap.get(1) {
                    return format!("https://{}", m.as_str());
                }
            }
        }
        
        let pattern2 = format!(r#"data-sku="{}"[\s\S]*?src="//([^"]+)""#, sku_id);
        if let Ok(re) = Regex::new(&pattern2) {
            if let Some(cap) = re.captures(html) {
                if let Some(m) = cap.get(1) {
                    return format!("https://{}", m.as_str());
                }
            }
        }
        
        String::new()
    }

    fn extract_shop_name(&self, html: &str, sku_id: &str) -> String {
        let pattern = format!(r#"data-sku="{}"[\s\S]*?data-d自营="([^"]+)""#, sku_id);
        if let Ok(re) = Regex::new(&pattern) {
            if let Some(cap) = re.captures(html) {
                if let Some(m) = cap.get(1) {
                    return m.as_str().trim().to_string();
                }
            }
        }
        
        let pattern2 = r#"class="p-shop"[^>]*>[\s\S]*?title="([^"]+)""#;
        if let Ok(re) = Regex::new(pattern2) {
            if let Some(cap) = re.captures(html) {
                if let Some(m) = cap.get(1) {
                    return m.as_str().trim().to_string();
                }
            }
        }
        
        String::new()
    }

    async fn fetch_prices(&self, sku_ids: &[&str]) -> HashMap<String, (f64, f64)> {
        let mut result = HashMap::new();
        
        if sku_ids.is_empty() {
            return result;
        }

        let ids_param = sku_ids.iter().map(|id| format!("J_{}", id)).collect::<Vec<_>>().join(",");
        
        let api_url = format!(
            "https://p.3.cn/prices/mgets?skuIds={}&type=1&area=1_72_4137_0",
            ids_param
        );

        if let Ok(json_text) = self.fetch_json(&api_url).await {
            if let Ok(items) = serde_json::from_str::<Vec<serde_json::Value>>(&json_text) {
                for item in &items {
                    if let Some(id) = item.get("id").and_then(|v| v.as_str()) {
                        let sku_id = id.trim_start_matches("J_").to_string();
                        
                        let price = item.get("p")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.parse::<f64>().ok())
                            .unwrap_or(0.0);
                        
                        let original_price = item.get("op")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.parse::<f64>().ok())
                            .unwrap_or(0.0);
                        
                        result.insert(sku_id, (price, original_price));
                    }
                }
            }
        }

        result
    }
}

impl CookieItem {
    pub fn is_expired(&self) -> bool {
        if let Some(expires) = self.expires {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64;
            return now > expires;
        }
        false
    }
}

impl Default for JdSpider {
    fn default() -> Self {
        Self::new()
    }
}
