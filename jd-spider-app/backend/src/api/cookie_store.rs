use crate::types::{CookieItem, CookieStore};
use std::fs;
use std::path::Path;

pub struct CookieStorage {
    storage_path: String,
}

impl CookieStorage {
    pub fn new(storage_path: &str) -> Self {
        if let Some(parent) = Path::new(storage_path).parent() {
            let _ = fs::create_dir_all(parent);
        }
        Self {
            storage_path: storage_path.to_string(),
        }
    }

    pub fn load(&self) -> Option<CookieStore> {
        let path = Path::new(&self.storage_path);
        if !path.exists() {
            return None;
        }

        let content = fs::read_to_string(path).ok()?;
        serde_json::from_str::<CookieStore>(&content).ok()
    }

    pub fn save(&self, cookies: Vec<CookieItem>) -> Result<(), String> {
        let mut cookie_map = std::collections::HashMap::new();
        
        for cookie in cookies {
            let domain = if cookie.domain.is_empty() {
                "jd.com".to_string()
            } else {
                cookie.domain.clone()
            };
            
            cookie_map
                .entry(domain)
                .or_insert_with(Vec::new)
                .push(cookie);
        }

        let store = CookieStore {
            cookies: cookie_map,
            updated_at: chrono::Local::now(),
        };

        let json = serde_json::to_string_pretty(&store)
            .map_err(|e| format!("Failed to serialize cookies: {}", e))?;

        fs::write(&self.storage_path, json)
            .map_err(|e| format!("Failed to write cookies: {}", e))?;

        Ok(())
    }

    pub fn clear(&self) -> Result<(), String> {
        let path = Path::new(&self.storage_path);
        if path.exists() {
            fs::remove_file(path)
                .map_err(|e| format!("Failed to delete cookie file: {}", e))?;
        }
        Ok(())
    }

    pub fn get_all_cookies(&self) -> Vec<CookieItem> {
        let store = match self.load() {
            Some(s) => s,
            None => return Vec::new(),
        };

        let mut all_cookies = Vec::new();
        for cookies in store.cookies.values() {
            all_cookies.extend(cookies.clone());
        }
        all_cookies
    }

    pub fn parse_cookie_json(&self, json_str: &str) -> Result<Vec<CookieItem>, String> {
        let value: serde_json::Value = serde_json::from_str(json_str)
            .map_err(|e| format!("Invalid JSON: {}", e))?;

        let mut cookies = Vec::new();

        if let Some(array) = value.as_array() {
            for item in array {
                if let Some(cookie) = self.parse_single_cookie(item) {
                    cookies.push(cookie);
                }
            }
        } else if let Some(obj) = value.as_object() {
            if let Some(cookie) = self.parse_single_cookie(&serde_json::Value::Object(obj.clone())) {
                cookies.push(cookie);
            }
        }

        if cookies.is_empty() {
            return Err("No valid cookies found in JSON".to_string());
        }

        Ok(cookies)
    }

    fn parse_single_cookie(&self, value: &serde_json::Value) -> Option<CookieItem> {
        let obj = value.as_object()?;
        
        let name = obj.get("name")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())?;
        
        let value_str = obj.get("value")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())?;

        let domain = obj.get("domain")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .or_else(|| {
                obj.get("host")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim_start_matches('.').to_string())
            })
            .unwrap_or_else(|| "jd.com".to_string());

        let path = obj.get("path")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| "/".to_string());

        let expires = obj.get("expirationDate")
            .and_then(|v| v.as_f64())
            .map(|f| f as i64)
            .or_else(|| {
                obj.get("expires")
                    .and_then(|v| v.as_i64())
            });

        let secure = obj.get("secure")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let http_only = obj.get("httpOnly")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let same_site = obj.get("sameSite")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        Some(CookieItem {
            name,
            value: value_str,
            domain,
            path,
            expires,
            secure,
            http_only,
            same_site,
        })
    }
}
