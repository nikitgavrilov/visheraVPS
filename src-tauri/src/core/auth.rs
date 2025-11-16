use super::session_manager::SessionManager;
use crate::core::{DatabaseManager, VisheraError};
use chrono::{NaiveDate, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSession {
    pub user_id: String,
    pub user_key: String,
    pub subscription_start: Option<NaiveDate>, // Добавлено: дата начала подписки
    pub subscription_valid_until: NaiveDate,
    pub servers: HashMap<String, String>,
    pub authenticated_at: chrono::DateTime<Utc>,
}

#[derive(Debug)]
pub struct AuthManager {
    current_session: Arc<Mutex<Option<UserSession>>>,
    db_manager: Arc<DatabaseManager>,
    last_update: Arc<Mutex<chrono::DateTime<Utc>>>,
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

        // Генерация ключа шифрования (в продакшене должен храниться безопасно)
        let encryption_key = Self::derive_encryption_key();

        let current_session = match Self::load_session_from_file(&session_file, &encryption_key) {
            Ok(session) => {
                log::info!(
                    "Loaded encrypted session from file for user: {}",
                    session.user_id
                );
                Some(session)
            }
            Err(e) => {
                log::debug!("No valid session file found: {}", e);
                None
            }
        };

        Self {
            current_session: Arc::new(Mutex::new(current_session)),
            db_manager,
            last_update: Arc::new(Mutex::new(Utc::now())),
            session_file,
            cli_session_manager,
            available_locations: Arc::new(Mutex::new(Vec::new())),
            encryption_key,
        }
    }

    fn derive_encryption_key() -> [u8; 32] {
        // Используем ХЕШИРОВАНИЕ для гарантированного получения 32 байт
        use sha2::{Digest, Sha256};

        let input_key = b"vishera_encryption_key_2024"; // Может быть любой длины
        let mut hasher = Sha256::new();
        hasher.update(input_key);
        let result = hasher.finalize();

        // Результат всегда будет 32 байта
        let mut key = [0u8; 32];
        key.copy_from_slice(&result);
        key
    }

    // Используем #[allow(deprecated)] для временного решения
    #[allow(deprecated)]
    fn encrypt_session_data(&self, data: &str) -> Result<String, VisheraError> {
        let cipher = Aes256Gcm::new_from_slice(&self.encryption_key)
            .map_err(|e| VisheraError::CryptoError(format!("Failed to create cipher: {}", e)))?;

        // Генерируем случайный nonce (12 байт)
        let mut nonce = [0u8; 12];
        rand::thread_rng().fill_bytes(&mut nonce);
        let nonce = Nonce::from_slice(&nonce);

        let ciphertext = cipher
            .encrypt(nonce, data.as_bytes())
            .map_err(|e| VisheraError::CryptoError(format!("Encryption failed: {}", e)))?;

        let mut result = nonce.to_vec();
        result.extend_from_slice(&ciphertext);
        Ok(hex::encode(result))
    }

    // Используем #[allow(deprecated)] для временного решения
    #[allow(deprecated)]
    fn decrypt_session_data(&self, encrypted_data: &str) -> Result<String, VisheraError> {
        let data = hex::decode(encrypted_data)
            .map_err(|e| VisheraError::CryptoError(format!("Hex decode failed: {}", e)))?;

        if data.len() < 12 {
            return Err(VisheraError::CryptoError(
                "Invalid encrypted data".to_string(),
            ));
        }

        let cipher = Aes256Gcm::new_from_slice(&self.encryption_key)
            .map_err(|e| VisheraError::CryptoError(format!("Failed to create cipher: {}", e)))?;

        let nonce = Nonce::from_slice(&data[..12]);
        let ciphertext = &data[12..];

        let decrypted_data = cipher
            .decrypt(nonce, ciphertext)
            .map_err(|e| VisheraError::CryptoError(format!("Decryption failed: {}", e)))?;

        String::from_utf8(decrypted_data)
            .map_err(|e| VisheraError::CryptoError(format!("UTF-8 conversion failed: {}", e)))
    }

    fn load_session_from_file(
        session_file: &PathBuf,
        encryption_key: &[u8; 32],
    ) -> Result<UserSession, VisheraError> {
        if !session_file.exists() {
            return Err(VisheraError::Other(
                "Session file does not exist".to_string(),
            ));
        }

        let session_content =
            fs::read_to_string(session_file).map_err(|e| VisheraError::IoError(e))?;

        // Создаем временный AuthManager для дешифровки
        let temp_manager = Self {
            current_session: Arc::new(Mutex::new(None)),
            db_manager: Arc::clone(&crate::get_database_manager()),
            last_update: Arc::new(Mutex::new(Utc::now())),
            session_file: session_file.clone(),
            cli_session_manager: SessionManager::new(),
            available_locations: Arc::new(Mutex::new(Vec::new())),
            encryption_key: *encryption_key,
        };

        let decrypted_content = temp_manager.decrypt_session_data(&session_content)?;

        let session: UserSession =
            serde_json::from_str(&decrypted_content).map_err(|e| VisheraError::JsonError(e))?;

        let now = Utc::now();
        let session_age = now - session.authenticated_at;

        if session_age.num_hours() > 24 {
            let _ = fs::remove_file(session_file);
            return Err(VisheraError::Other("Session expired".to_string()));
        }

        Ok(session)
    }

    fn save_session_to_file(&self, session: &UserSession) -> Result<(), VisheraError> {
        let session_json =
            serde_json::to_string(session).map_err(|e| VisheraError::JsonError(e))?;

        let encrypted_data = self.encrypt_session_data(&session_json)?;

        fs::write(&self.session_file, encrypted_data).map_err(|e| VisheraError::IoError(e))?;

        log::debug!("Encrypted session saved to: {:?}", self.session_file);
        Ok(())
    }

    fn delete_session_file(&self) -> Result<(), VisheraError> {
        if self.session_file.exists() {
            fs::remove_file(&self.session_file).map_err(|e| VisheraError::IoError(e))?;
            log::debug!("Session file deleted: {:?}", self.session_file);
        }
        Ok(())
    }

    pub async fn authenticate(&self, user_key: &str) -> Result<UserSession, VisheraError> {
        log::info!("🔐 Attempting authentication for key: {}", user_key);

        let user = self
            .db_manager
            .get_user_by_key(user_key)
            .await?
            .ok_or_else(|| VisheraError::UserNotFound("Invalid user key".to_string()))?;

        let today = Utc::now().naive_utc().date();
        if user.subscription_day_left < today {
            return Err(VisheraError::SubscriptionExpired);
        }

        let user_id = user.user_id.clone();
        let subscription_valid_until = user.subscription_day_left;

        let session = UserSession {
            user_id,
            user_key: user_key.to_string(),
            subscription_start: Some(user.subscription_date), // Сохраняем дату начала подписки
            subscription_valid_until,
            servers: user.servers,
            authenticated_at: Utc::now(),
        };

        // Обновляем список доступных локаций
        self.update_available_locations(&session.servers).await;

        let mut current_session = self.current_session.lock().await;
        *current_session = Some(session.clone());

        self.save_session_to_file(&session)?;

        let mut last_update = self.last_update.lock().await;
        *last_update = Utc::now();

        log::info!("✅ User {} authenticated successfully", session.user_id);
        log::info!(
            "📍 Available locations: {:?}",
            self.get_available_locations_list().await
        );
        Ok(session)
    }

    pub async fn validate_session(&self) -> Result<UserSession, VisheraError> {
        let session = self.current_session.lock().await;

        if let Some(session) = session.as_ref() {
            let now = Utc::now();
            let session_age = now - session.authenticated_at;

            if session_age.num_hours() <= 24 {
                return Ok(session.clone());
            }
        }

        drop(session);

        if let Ok(Some(cli_session)) = self.cli_session_manager.load_session() {
            log::info!("🔄 Attempting to re-authenticate using CLI session...");
            return self.authenticate(&cli_session.user_key).await;
        }

        match Self::load_session_from_file(&self.session_file, &self.encryption_key) {
            Ok(file_session) => {
                log::info!(
                    "📁 Session loaded from file for user: {}",
                    file_session.user_id
                );

                let mut current_session = self.current_session.lock().await;
                *current_session = Some(file_session.clone());

                let mut last_update = self.last_update.lock().await;
                *last_update = Utc::now();

                Ok(file_session)
            }
            Err(e) => {
                log::debug!("No valid session found: {}", e);
                Err(VisheraError::NotRunning)
            }
        }
    }

    /// Проверяет статус подписки пользователя и автоматически очищает сессию при истечении
    pub async fn check_subscription_status(&self) -> Result<bool, VisheraError> {
        let session = {
            let session_guard = self.current_session.lock().await;
            session_guard.clone()
        };

        if let Some(session) = session {
            let today = Utc::now().naive_utc().date();
            
            if session.subscription_valid_until < today {
                log::warn!("📅 Subscription expired for user: {}. Logging out...", session.user_id);
                
                // Автоматически очищаем сессию
                self.logout().await?;
                return Err(VisheraError::SubscriptionExpired);
            }
            
            // Проверяем, осталось ли меньше 3 дней до окончания подписки
            let days_remaining = (session.subscription_valid_until - today).num_days();
            if days_remaining <= 3 {
                log::info!("⚠️ Subscription for user {} expires in {} days", session.user_id, days_remaining);
            }
            
            Ok(true)
        } else {
            Err(VisheraError::Other("No active session".to_string()))
        }
    }

    /// Обновляет данные пользователя из БД без переаутентификации
    pub async fn refresh_user_data(&self) -> Result<UserSession, VisheraError> {
        log::info!("🔄 Refreshing user data from database...");

        let user_key = {
            let session_guard = self.current_session.lock().await;
            session_guard
                .as_ref()
                .map(|session| session.user_key.clone())
                .ok_or_else(|| VisheraError::Other("No active session".to_string()))?
        };

        // Получаем актуальные данные из БД
        let user = self
            .db_manager
            .get_user_by_key(&user_key)
            .await?
            .ok_or_else(|| VisheraError::UserNotFound("User not found".to_string()))?;

        let today = Utc::now().naive_utc().date();
        if user.subscription_day_left < today {
            log::warn!("📅 Subscription expired during refresh for user: {}", user.user_id);
            self.logout().await?;
            return Err(VisheraError::SubscriptionExpired);
        }

        let updated_session = UserSession {
            user_id: user.user_id.clone(),
            user_key: user_key.clone(),
            subscription_start: Some(user.subscription_date),
            subscription_valid_until: user.subscription_day_left,
            servers: user.servers,
            authenticated_at: Utc::now(), // Обновляем время аутентификации
        };

        // Обновляем сессию
        let mut current_session = self.current_session.lock().await;
        *current_session = Some(updated_session.clone());

        // Сохраняем обновленную сессию
        self.save_session_to_file(&updated_session)?;

        log::info!("✅ User data refreshed successfully for user: {}", updated_session.user_id);
        Ok(updated_session)
    }

    /// Проверяет валидность сессии с обновлением данных из БД
    pub async fn validate_session_with_refresh(&self) -> Result<UserSession, VisheraError> {
        let session = self.validate_session().await?;
        
        // Проверяем, не прошло ли больше 1 часа с последнего обновления
        let now = Utc::now();
        let time_since_last_auth = now - session.authenticated_at;
        
        if time_since_last_auth.num_hours() >= 1 {
            // Обновляем данные из БД
            return self.refresh_user_data().await;
        }
        
        // Проверяем статус подписки
        self.check_subscription_status().await?;
        
        Ok(session)
    }

    pub async fn get_current_session(&self) -> Option<UserSession> {
        self.current_session.lock().await.clone()
    }

    pub async fn logout(&self) -> Result<(), VisheraError> {
        log::info!("🚪 Starting logout process...");

        let session_info = {
            let session_guard = self.current_session.lock().await;
            session_guard.as_ref().map(|s| s.user_id.clone())
        };

        if let Some(user_id) = session_info {
            log::info!("👤 Logging out user: {}", user_id);
        }

        {
            let mut session = self.current_session.lock().await;
            *session = None;
        }

        // Очищаем список доступных локаций
        {
            let mut locations = self.available_locations.lock().await;
            *locations = Vec::new();
        }

        let file_result = self.delete_session_file();
        let cli_result = self.cli_session_manager.clear_session();

        if let Err(e) = file_result {
            log::warn!("⚠️ Failed to delete session file: {}", e);
        } else {
            log::debug!("✅ Session file deleted");
        }

        if let Err(e) = cli_result {
            log::warn!("⚠️ Failed to clear CLI session: {}", e);
        } else {
            log::debug!("✅ CLI session cleared");
        }

        log::info!("✅ Logout completed successfully");
        Ok(())
    }

    pub async fn check_location_access(&self, location: &str) -> Result<String, VisheraError> {
        let session = self.validate_session_with_refresh().await?;

        // Динамически проверяем доступ к локации
        if let Some(server_uri) = session.servers.get(location) {
            if !server_uri.is_empty() {
                return Ok(server_uri.clone());
            }
        }

        Err(VisheraError::InvalidConfig(format!(
            "Location '{}' not available for this user or not configured",
            location
        )))
    }

    pub async fn get_available_locations(&self) -> Result<Vec<(String, String)>, VisheraError> {
        let session = self.validate_session_with_refresh().await?;

        let mut locations = Vec::new();

        // Динамически собираем все доступные локации
        for (location_id, server_uri) in &session.servers {
            if !server_uri.is_empty() {
                let location_name = self.location_id_to_name(location_id);
                locations.push((location_name, location_id.clone()));
            }
        }

        // Сортируем по имени для удобства
        locations.sort_by(|a, b| a.0.cmp(&b.0));

        Ok(locations)
    }

    pub async fn get_subscription_info(&self) -> Result<(NaiveDate, NaiveDate, i64), VisheraError> {
        let session = self.validate_session_with_refresh().await?;
        let today = Utc::now().naive_utc().date();
        let days_left = (session.subscription_valid_until - today).num_days();

        Ok((today, session.subscription_valid_until, days_left))
    }

    // Добавлено: метод для получения расширенной информации о подписке
    pub async fn get_detailed_subscription_info(
        &self,
    ) -> Result<DetailedSubscriptionInfo, VisheraError> {
        let session = self.validate_session_with_refresh().await?;
        let today = Utc::now().naive_utc().date();
        let days_left = (session.subscription_valid_until - today).num_days();

        let subscription_start = session
            .subscription_start
            .unwrap_or(session.authenticated_at.naive_utc().date());

        Ok(DetailedSubscriptionInfo {
            user_id: session.user_id,
            subscription_start,
            subscription_end: session.subscription_valid_until,
            days_remaining: days_left,
            is_active: days_left > 0,
            total_duration: (session.subscription_valid_until - subscription_start).num_days(),
            today,
        })
    }

    // Вспомогательные методы

    async fn update_available_locations(&self, servers: &HashMap<String, String>) {
        let available_locations: Vec<String> = servers
            .iter()
            .filter(|(_, uri)| !uri.is_empty())
            .map(|(location, _)| location.clone())
            .collect();

        let mut locations_guard = self.available_locations.lock().await;
        *locations_guard = available_locations;
    }

    async fn get_available_locations_list(&self) -> Vec<String> {
        let locations_guard = self.available_locations.lock().await;
        locations_guard.clone()
    }

    fn location_id_to_name(&self, location_id: &str) -> String {
        // Преобразуем ID локации в читаемое название
        let mut name = location_id.replace('_', " ");
        if let Some(first_char) = name.get_mut(0..1) {
            first_char.make_ascii_uppercase();
        }
        name
    }

    // Новый метод для получения всех доступных локаций (без URI)
    pub async fn get_location_names(&self) -> Result<Vec<String>, VisheraError> {
        let locations = self.get_available_locations().await?;
        Ok(locations.into_iter().map(|(name, _)| name).collect())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DetailedSubscriptionInfo {
    pub user_id: String,
    pub subscription_start: NaiveDate,
    pub subscription_end: NaiveDate,
    pub days_remaining: i64,
    pub is_active: bool,
    pub total_duration: i64,
    pub today: NaiveDate,
}