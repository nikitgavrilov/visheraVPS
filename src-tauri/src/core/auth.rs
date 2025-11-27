use super::session::SessionManager;
use crate::error::VisheraError;
use crate::services::db::DatabaseManager;
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use chrono::{NaiveDate, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSession {
    // Добавляем ID, так как API его возвращает
    pub id: u32,
    pub user_id: String,
    pub user_key: String,

    // JSON поля для совместимости со старым GUI (rename)
    #[serde(rename = "subscription_date")]
    pub subscription_start: String,

    #[serde(rename = "subscription_day_left")]
    pub subscription_valid_until: String,

    pub servers: HashMap<String, String>,
    pub authenticated_at: chrono::DateTime<Utc>,
}

#[derive(Debug)]
pub struct AuthManager {
    current_session: Arc<Mutex<Option<UserSession>>>,
    db_manager: Arc<DatabaseManager>,
    session_file: PathBuf,
    cli_session_manager: SessionManager,
    available_locations: Arc<Mutex<Vec<String>>>,
    encryption_key: [u8; 32],
}

impl AuthManager {
    pub fn new(db_manager: Arc<DatabaseManager>) -> Self {
        let session_file = crate::get_app_data_file("user_session.json")
            .unwrap_or_else(|_| PathBuf::from("user_session.json"));
        let cli_session_manager = SessionManager::new();
        let encryption_key = Self::derive_encryption_key();

        // Загрузка с диска
        let current_session = Self::load_session_from_file(&session_file, &encryption_key).ok();
        if let Some(ref s) = current_session {
            log::info!("📦 Loaded session for: {}", s.user_id);
        }

        Self {
            current_session: Arc::new(Mutex::new(current_session)),
            db_manager,
            session_file,
            cli_session_manager,
            available_locations: Arc::new(Mutex::new(Vec::new())),
            encryption_key,
        }
    }

    fn derive_encryption_key() -> [u8; 32] {
        use sha2::{Digest, Sha256};
        let input_key = b"vishera_encryption_key_2024";
        let mut hasher = Sha256::new();
        hasher.update(input_key);
        let result = hasher.finalize();
        let mut key = [0u8; 32];
        key.copy_from_slice(&result);
        key
    }

    // Crypto
    #[allow(deprecated)]
    fn encrypt_data(key: &[u8; 32], data: &str) -> Result<String, VisheraError> {
        let cipher =
            Aes256Gcm::new_from_slice(key).map_err(|e| VisheraError::CryptoError(e.to_string()))?;
        let mut nonce = [0u8; 12];
        rand::thread_rng().fill_bytes(&mut nonce);
        let ciphertext = cipher
            .encrypt(Nonce::from_slice(&nonce), data.as_bytes())
            .map_err(|e| VisheraError::CryptoError(e.to_string()))?;
        let mut result = nonce.to_vec();
        result.extend_from_slice(&ciphertext);
        Ok(hex::encode(result))
    }
    #[allow(deprecated)]
    fn decrypt_data(key: &[u8; 32], encrypted_data: &str) -> Result<String, VisheraError> {
        let data =
            hex::decode(encrypted_data).map_err(|e| VisheraError::CryptoError(e.to_string()))?;
        if data.len() < 12 {
            return Err(VisheraError::CryptoError("Data too short".into()));
        }
        let cipher =
            Aes256Gcm::new_from_slice(key).map_err(|e| VisheraError::CryptoError(e.to_string()))?;
        let plaintext = cipher
            .decrypt(Nonce::from_slice(&data[..12]), &data[12..])
            .map_err(|e| VisheraError::CryptoError(e.to_string()))?;
        String::from_utf8(plaintext).map_err(|e| VisheraError::CryptoError(e.to_string()))
    }

    // Storage
    fn load_session_from_file(path: &PathBuf, key: &[u8; 32]) -> Result<UserSession, VisheraError> {
        if !path.exists() {
            return Err(VisheraError::NotRunning);
        }
        let content = fs::read_to_string(path).map_err(VisheraError::IoError)?;
        let json = Self::decrypt_data(key, &content)?;
        let session: UserSession = serde_json::from_str(&json).map_err(VisheraError::JsonError)?;
        if (Utc::now() - session.authenticated_at).num_hours() > 24 {
            let _ = fs::remove_file(path);
            return Err(VisheraError::SubscriptionExpired);
        }
        Ok(session)
    }
    fn save_session_to_file(&self, session: &UserSession) -> Result<(), VisheraError> {
        let json = serde_json::to_string(session).map_err(VisheraError::JsonError)?;
        let encrypted = Self::encrypt_data(&self.encryption_key, &json)?;
        fs::write(&self.session_file, encrypted).map_err(VisheraError::IoError)
    }
    fn delete_session_file(&self) -> Result<(), VisheraError> {
        if self.session_file.exists() {
            fs::remove_file(&self.session_file).map_err(VisheraError::IoError)?;
        }
        Ok(())
    }

    // --- Main ---
    pub async fn authenticate(&self, user_key: &str) -> Result<UserSession, VisheraError> {
        let user_opt = self.db_manager.get_user_by_key(user_key).await?;
        let user = user_opt.ok_or_else(|| VisheraError::UserNotFound("Key invalid".to_string()))?;

        // Проверяем дату (если она корректна)
        if let Ok(end) = NaiveDate::parse_from_str(&user.subscription_day_left, "%Y-%m-%d") {
            if end < Utc::now().naive_utc().date() {
                return Err(VisheraError::SubscriptionExpired);
            }
        }

        let session = UserSession {
            id: user.id,
            user_id: user.user_id,
            user_key: user.user_key,
            subscription_start: user.subscription_date,
            subscription_valid_until: user.subscription_day_left,
            servers: user.servers,
            authenticated_at: Utc::now(),
        };

        self.update_available_locations(&session.servers).await;
        *self.current_session.lock().await = Some(session.clone());
        self.save_session_to_file(&session)?;

        Ok(session)
    }

    pub async fn validate_session(&self) -> Result<UserSession, VisheraError> {
        if let Some(s) = self.current_session.lock().await.clone() {
            if (Utc::now() - s.authenticated_at).num_hours() <= 24 {
                return Ok(s);
            }
        }
        if let Ok(s) = Self::load_session_from_file(&self.session_file, &self.encryption_key) {
            self.update_available_locations(&s.servers).await;
            *self.current_session.lock().await = Some(s.clone());
            return Ok(s);
        }
        Err(VisheraError::NotRunning)
    }

    pub async fn validate_session_with_refresh(&self) -> Result<UserSession, VisheraError> {
        self.validate_session().await
    }

    // Методы
    pub async fn check_location_access(&self, location: &str) -> Result<String, VisheraError> {
        let session = self.validate_session().await?;
        let search = location.trim().to_lowercase();
        if let Some(uri) = session.servers.get(location) {
            if !uri.is_empty() {
                return Ok(uri.clone());
            }
        }
        for (key, uri) in &session.servers {
            if key.trim().to_lowercase() == search && !uri.is_empty() {
                return Ok(uri.clone());
            }
        }
        Err(VisheraError::InvalidConfig(format!(
            "Access denied: {}",
            location
        )))
    }

    pub async fn get_available_locations(&self) -> Result<Vec<(String, String)>, VisheraError> {
        let session = self.validate_session().await?;
        let mut list = Vec::new();
        
        // Список технических полей, которые приходят с бекенда, но не являются серверами
        // Фильтруем language и username
        let ignored_keys = ["language", "username"];

        for (key, val) in &session.servers {
            // Проверяем, не является ли ключ одним из игнорируемых (case-insensitive)
            if ignored_keys.contains(&key.to_lowercase().as_str()) {
                continue;
            }

            if !val.is_empty() {
                // Исправлено: используем метод для красивого форматирования (germany -> Germany)
                let d_name = self.location_id_to_name(key);
                list.push((d_name, key.clone()));
            }
        }
        list.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(list)
    }

    // Хелпер был unused, теперь используется выше в get_available_locations
    fn location_id_to_name(&self, location_id: &str) -> String {
        let mut name = location_id.replace('_', " ");
        if let Some(c) = name.get_mut(0..1) {
            c.make_ascii_uppercase();
        }
        name
    }

    async fn update_available_locations(&self, servers: &HashMap<String, String>) {
        *self.available_locations.lock().await = servers.keys().cloned().collect();
    }

    pub async fn get_available_locations_list(&self) -> Vec<String> {
        self.available_locations.lock().await.clone()
    }

    pub async fn get_current_session(&self) -> Option<UserSession> {
        self.current_session.lock().await.clone()
    }

    // UI Formatters
    pub async fn get_subscription_info(&self) -> Result<(String, String, i64), VisheraError> {
        let s = self.validate_session().await?;
        let today = Utc::now().naive_utc().date();
        let end =
            NaiveDate::parse_from_str(&s.subscription_valid_until, "%Y-%m-%d").unwrap_or(today);
        Ok((
            today.to_string(),
            s.subscription_valid_until.clone(),
            (end - today).num_days(),
        ))
    }

    pub async fn get_detailed_subscription_info(
        &self,
    ) -> Result<DetailedSubscriptionInfo, VisheraError> {
        let s = self.validate_session().await?;
        let today = Utc::now().naive_utc().date();
        let end =
            NaiveDate::parse_from_str(&s.subscription_valid_until, "%Y-%m-%d").unwrap_or(today);
        let start = NaiveDate::parse_from_str(&s.subscription_start, "%Y-%m-%d").unwrap_or(today);

        Ok(DetailedSubscriptionInfo {
            user_id: s.user_id,
            subscription_start: s.subscription_start,
            subscription_end: s.subscription_valid_until,
            days_remaining: (end - today).num_days(),
            is_active: end >= today,
            total_duration: (end - start).num_days(),
            today: today.to_string(),
        })
    }

    pub async fn check_subscription_status(&self) -> Result<bool, VisheraError> {
        let s = self.validate_session().await?;
        if let Ok(end) = NaiveDate::parse_from_str(&s.subscription_valid_until, "%Y-%m-%d") {
            if end < Utc::now().naive_utc().date() {
                let _ = self.logout().await;
                return Err(VisheraError::SubscriptionExpired);
            }
        }
        Ok(true)
    }

    pub async fn logout(&self) -> Result<(), VisheraError> {
        *self.current_session.lock().await = None;
        let _ = self.delete_session_file();
        let _ = self.cli_session_manager.clear_session();
        Ok(())
    }

    pub async fn get_location_names(&self) -> Result<Vec<String>, VisheraError> {
        let s = self.validate_session().await?;
        Ok(s.servers.keys().cloned().collect())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DetailedSubscriptionInfo {
    pub user_id: String,
    #[serde(rename = "subscription_date")]
    pub subscription_start: String,
    #[serde(rename = "subscription_day_left")]
    pub subscription_end: String,
    pub days_remaining: i64,
    pub is_active: bool,
    pub total_duration: i64,
    pub today: String,
}