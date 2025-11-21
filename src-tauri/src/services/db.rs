use crate::error::VisheraError;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;
use reqwest::Client;

// DTO пользователя, которое присылает сервер.
// Важно: Даты берем строками, чтобы парсить их позже. 
// Серверные динамические колонки прилетают в поле `servers`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: u32,
    pub user_id: String,
    
    // "2025-01-01"
    pub subscription_date: String, 
    pub subscription_day_left: String,
    
    pub user_key: String,
    
    // Ключ - имя колонки (локация), Значение - содержимое (vless://...)
    pub servers: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub api_url: String,
    pub timeout: Duration,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            // Адрес прокси сервера в Москве. Он сам перешлет запрос в Германию.
            api_url: "https://visheramoscowdb.com".to_string(),
            timeout: Duration::from_secs(20), // Даем запас на пересылку
        }
    }
}

#[derive(Debug)]
pub struct DatabaseManager {
    http_client: Client,
    config: DatabaseConfig,
}

impl DatabaseManager {
    /// Создает новый менеджер с указанным URL API
    pub async fn new(api_url: &str) -> Result<Self, VisheraError> {
        let config = DatabaseConfig {
            api_url: api_url.to_string(),
            ..Default::default()
        };
        Self::with_config(config).await
    }

    pub async fn with_config(config: DatabaseConfig) -> Result<Self, VisheraError> {
        let client = Client::builder()
            .timeout(config.timeout)
            .user_agent("VisheraClient/0.1.0") 
            .build()
            .map_err(|e| VisheraError::NetworkError(format!("Failed to init HTTP client: {}", e)))?;

        Ok(Self {
            http_client: client,
            config,
        })
    }

    // --- API Methods ---

    /// Главный метод получения данных. 
    /// Отправляет user_key, получает полный профиль пользователя со всеми серверами.
    pub async fn get_user_by_key(&self, user_key: &str) -> Result<Option<User>, VisheraError> {
        let endpoint = format!("{}/api/user/auth", self.config.api_url);
        
        // Тело запроса (соответствует LoginRequest на сервере)
        let request_body = serde_json::json!({ "user_key": user_key });

        log::info!("🌍 Connecting to API: {}", endpoint);

        // 1. Отправка запроса
        let response = self.http_client.post(&endpoint)
            .json(&request_body)
            .send()
            .await
            .map_err(|e| VisheraError::NetworkError(format!("Network request failed: {}", e)))?;

        let status = response.status();
        
        // 2. Читаем ответ как текст для отладки и безопасности парсинга
        let raw_body = response.text().await.map_err(|e| {
            VisheraError::NetworkError(format!("Failed to read response body: {}", e))
        })?;

        // Логируем то, что реально пришло (очень полезно при отладке Nginx/Cloudflare)
        if raw_body.len() < 1000 {
             log::debug!("📥 API Response (Status {}): {}", status, raw_body);
        } else {
             log::debug!("📥 API Response (Status {}): [Long Body > 1000 chars]", status);
        }

        if status.is_success() {
            // 3. Десериализация в структуру User
            match serde_json::from_str::<User>(&raw_body) {
                Ok(user) => {
                    log::info!("✅ User verified: ID={}, Locations={}", user.user_id, user.servers.len());
                    Ok(Some(user))
                },
                Err(e) => {
                    log::error!("❌ Critical: Server response does not match User structure!");
                    log::error!("Error: {}", e);
                    // Это ошибка "Сломанный контракт с сервером"
                    Err(VisheraError::JsonError(e))
                }
            }
        } else {
            // Обработка ошибок (404 Not Found или бизнес-логика)
            // Если сервер вернул текст, содержащий "not found" - это корректный ответ "Нет такого юзера"
            if status.as_u16() == 404 || status.as_u16() == 500 {
                if raw_body.to_lowercase().contains("not found") {
                    log::warn!("⚠️ API: User key not found");
                    return Ok(None);
                }
            }
            
            // Прочие ошибки (502, 504 и т.д.)
            log::error!("❌ API Error: HTTP {}", status);
            Err(VisheraError::DatabaseError(format!("Remote API Error: {} - {}", status, raw_body)))
        }
    }

    // Метод проверки здоровья (пингует /health)
    pub async fn check_connection(&self) -> Result<bool, VisheraError> {
        let endpoint = format!("{}/health", self.config.api_url);
        match self.http_client.get(&endpoint).send().await {
            Ok(resp) => Ok(resp.status().is_success()),
            Err(e) => {
                log::warn!("Health check failed: {}", e);
                Ok(false)
            }
        }
    }

    // Заглушки для совместимости с кодом, который ожидал старую логику DB
    // (Эти методы больше не имеют смысла в API архитектуре, но их наличие предотвращает поломку компиляции)
    pub async fn get_user_by_id(&self, _id: &str) -> Result<Option<User>, VisheraError> { Ok(None) }
    pub async fn get_user_servers(&self, _id: &str) -> Result<HashMap<String, String>, VisheraError> { 
        Ok(HashMap::new()) // Сервера теперь приходят сразу в User
    }
    pub async fn invalidate_cache(&self) {} // Кэша колонок больше нет, API делает это
    pub fn is_cache_valid(&self) -> bool { true }
}