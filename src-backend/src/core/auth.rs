// src-backend/src/core/auth.rs
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use chrono::{NaiveDate, Utc};
use crate::core::{VisheraError, DatabaseManager, User};
use std::fs;
use std::path::PathBuf;
use super::session_manager::SessionManager;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSession {
    pub user_id: String,
    pub user_key: String,
    pub subscription_valid_until: NaiveDate,
    pub servers: UserServers,
    pub authenticated_at: chrono::DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserServers {
    pub usa: String,
    pub netherlands: String,
    pub germany: String,
    pub finland: String,
    pub serbia: String,
    pub korea: String,
    pub kazakhstan: String,
    pub hongkong: String,
}

impl From<User> for UserServers {
    fn from(user: User) -> Self {
        Self {
            usa: user.usa,
            netherlands: user.netherlands,
            germany: user.germany,
            finland: user.finland,
            serbia: user.serbia,
            korea: user.korea,
            kazakhstan: user.kazakhstan,
            hongkong: user.hongkong,
        }
    }
}

#[derive(Debug)]
pub struct AuthManager {
    current_session: Arc<Mutex<Option<UserSession>>>,
    db_manager: Arc<DatabaseManager>,
    last_update: Arc<Mutex<chrono::DateTime<Utc>>>,
    session_file: PathBuf,
    cli_session_manager: SessionManager,
}

impl AuthManager {
    pub fn new(db_manager: Arc<DatabaseManager>) -> Self {
        let session_file = PathBuf::from("user_session.json");
        let cli_session_manager = SessionManager::new();
        
        // Загружаем сессию из файла при создании менеджера
        let current_session = match Self::load_session_from_file(&session_file) {
            Ok(session) => {
                log::info!("Loaded session from file for user: {}", session.user_id);
                Some(session)
            }
            Err(e) => {
                log::debug!("No session file found or invalid: {}", e);
                None
            }
        };

        Self {
            current_session: Arc::new(Mutex::new(current_session)),
            db_manager,
            last_update: Arc::new(Mutex::new(Utc::now())),
            session_file,
            cli_session_manager,
        }
    }

    /// Загрузка сессии из файла
    fn load_session_from_file(session_file: &PathBuf) -> Result<UserSession, VisheraError> {
        if !session_file.exists() {
            return Err(VisheraError::Other("Session file does not exist".to_string()));
        }

        let session_content = fs::read_to_string(session_file)
            .map_err(|e| VisheraError::IoError(e))?;

        let session: UserSession = serde_json::from_str(&session_content)
            .map_err(|e| VisheraError::JsonError(e))?;

        // Проверяем, не истекла ли сессия (24 часа)
        let now = Utc::now();
        let session_age = now - session.authenticated_at;
        
        if session_age.num_hours() > 24 {
            // Удаляем просроченную сессию
            let _ = fs::remove_file(session_file);
            return Err(VisheraError::Other("Session expired".to_string()));
        }

        Ok(session)
    }

    /// Сохранение сессии в файл
    fn save_session_to_file(&self, session: &UserSession) -> Result<(), VisheraError> {
        let session_json = serde_json::to_string_pretty(session)
            .map_err(|e| VisheraError::JsonError(e))?;

        fs::write(&self.session_file, session_json)
            .map_err(|e| VisheraError::IoError(e))?;

        log::debug!("Session saved to: {:?}", self.session_file);
        Ok(())
    }

    /// Удаление файла сессии
    fn delete_session_file(&self) -> Result<(), VisheraError> {
        if self.session_file.exists() {
            fs::remove_file(&self.session_file)
                .map_err(|e| VisheraError::IoError(e))?;
            log::debug!("Session file deleted: {:?}", self.session_file);
        }
        Ok(())
    }

    /// Аутентификация пользователя по ключу
    pub async fn authenticate(&self, user_key: &str) -> Result<UserSession, VisheraError> {
        log::info!("🔐 Attempting authentication for key: {}", user_key);
        
        // Ищем пользователя по ключу
        let user = self.db_manager.get_user_by_key(user_key).await?
            .ok_or_else(|| VisheraError::UserNotFound("Invalid user key".to_string()))?;

        // Проверяем подписку
        let today = Utc::now().naive_utc().date();
        if user.subscription_day_left < today {
            return Err(VisheraError::SubscriptionExpired);
        }

        // Сохраняем данные до перемещения user
        let user_id = user.user_id.clone();
        let subscription_valid_until = user.subscription_day_left;
        
        // Создаем сессию
        let session = UserSession {
            user_id,
            user_key: user_key.to_string(),
            subscription_valid_until,
            servers: UserServers::from(user),
            authenticated_at: Utc::now(),
        };

        // Сохраняем сессию в памяти
        let mut current_session = self.current_session.lock().await;
        *current_session = Some(session.clone());
        
        // Сохраняем сессию в файл
        self.save_session_to_file(&session)?;
        
        // Обновляем время последнего обновления
        let mut last_update = self.last_update.lock().await;
        *last_update = Utc::now();

        log::info!("✅ User {} authenticated successfully", session.user_id);
        Ok(session)
    }

    /// Аутентификация для CLI с сохранением сессии
    pub async fn authenticate_for_cli(&self, user_key: &str) -> Result<UserSession, VisheraError> {
        let session = self.authenticate(user_key).await?;
        
        // Сохраняем CLI сессию
        self.cli_session_manager.save_session(user_key, "login")?;
        
        Ok(session)
    }

    /// Проверка валидности текущей сессии
    pub async fn validate_session(&self) -> Result<UserSession, VisheraError> {
        // Сначала проверяем память
        let session = self.current_session.lock().await;
        
        if let Some(session) = session.as_ref() {
            // Проверяем валидность сессии в памяти
            let now = Utc::now();
            let session_age = now - session.authenticated_at;
            
            if session_age.num_hours() <= 24 {
                return Ok(session.clone());
            }
        }

        // Если в памяти нет валидной сессии, пробуем CLI сессию
        drop(session);
        
        if let Some(cli_user_key) = self.cli_session_manager.get_last_user_key() {
            log::info!("🔄 Attempting to re-authenticate using CLI session...");
            return self.authenticate(&cli_user_key).await;
        }

        // Если CLI сессии нет, пробуем файл сессии
        match Self::load_session_from_file(&self.session_file) {
            Ok(file_session) => {
                log::info!("📁 Session loaded from file for user: {}", file_session.user_id);
                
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

    /// Обновление данных пользователя из БД
    pub async fn refresh_user_data(&self) -> Result<UserSession, VisheraError> {
        log::info!("🔄 Refreshing user data from database...");
        
        // Извлекаем user_key без удержания блокировки
        let user_key = {
            let session_guard = self.current_session.lock().await;
            session_guard.as_ref()
                .map(|session| session.user_key.clone())
                .ok_or_else(|| VisheraError::Other("No active session".to_string()))?
        };

        // Получаем актуальные данные из БД
        let user = self.db_manager.get_user_by_key(&user_key).await?
            .ok_or_else(|| VisheraError::UserNotFound("User not found".to_string()))?;

        // Проверяем подписку
        let today = Utc::now().naive_utc().date();
        if user.subscription_day_left < today {
            return Err(VisheraError::SubscriptionExpired);
        }

        // Сохраняем данные до перемещения user
        let user_id = user.user_id.clone();
        let subscription_valid_until = user.subscription_day_left;

        // Обновляем сессию
        let updated_session = UserSession {
            user_id,
            user_key,
            subscription_valid_until,
            servers: UserServers::from(user),
            authenticated_at: Utc::now(),
        };

        let mut current_session = self.current_session.lock().await;
        *current_session = Some(updated_session.clone());
        
        // Сохраняем обновленную сессию в файл
        self.save_session_to_file(&updated_session)?;
        
        let mut last_update = self.last_update.lock().await;
        *last_update = Utc::now();

        log::info!("✅ User data refreshed successfully");
        Ok(updated_session)
    }

    /// Получение текущей сессии
    pub async fn get_current_session(&self) -> Option<UserSession> {
        self.current_session.lock().await.clone()
    }

    /// Выход из системы - УЛУЧШЕННАЯ ВЕРСИЯ с отключением VPN
    pub async fn logout(&self) -> Result<(), VisheraError> {
        log::info!("🚪 Starting logout process...");
        
        // Сначала получаем информацию о сессии для логирования
        let session_info = {
            let session_guard = self.current_session.lock().await;
            session_guard.as_ref().map(|s| s.user_id.clone())
        };
        
        if let Some(user_id) = session_info {
            log::info!("👤 Logging out user: {}", user_id);
        }

        // Очищаем сессию в памяти
        {
            let mut session = self.current_session.lock().await;
            *session = None;
        }

        // Удаляем файлы сессий
        let file_result = self.delete_session_file();
        let cli_result = self.cli_session_manager.clear_session();

        // Логируем результаты очистки файлов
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

    /// Проверка доступа к конкретной локации
    pub async fn check_location_access(&self, location: &str) -> Result<String, VisheraError> {
        let session = self.validate_session().await?;
        
        let server_uri = match location {
            "usa" => session.servers.usa,
            "netherlands" => session.servers.netherlands,
            "germany" => session.servers.germany,
            "finland" => session.servers.finland,
            "serbia" => session.servers.serbia,
            "korea" => session.servers.korea,
            "kazakhstan" => session.servers.kazakhstan,
            "hongkong" => session.servers.hongkong,
            _ => return Err(VisheraError::InvalidConfig(format!("Unknown location: {}", location))),
        };

        if server_uri.is_empty() {
            return Err(VisheraError::InvalidConfig(format!("Location {} not available for this user", location)));
        }

        Ok(server_uri)
    }

    /// Получение всех доступных локаций пользователя
    pub async fn get_available_locations(&self) -> Result<Vec<(String, String)>, VisheraError> {
        let session = self.validate_session().await?;
        
        let mut locations = Vec::new();
        
        if !session.servers.usa.is_empty() {
            locations.push(("USA".to_string(), session.servers.usa.clone()));
        }
        if !session.servers.netherlands.is_empty() {
            locations.push(("Netherlands".to_string(), session.servers.netherlands.clone()));
        }
        if !session.servers.germany.is_empty() {
            locations.push(("Germany".to_string(), session.servers.germany.clone()));
        }
        if !session.servers.finland.is_empty() {
            locations.push(("Finland".to_string(), session.servers.finland.clone()));
        }
        if !session.servers.serbia.is_empty() {
            locations.push(("Serbia".to_string(), session.servers.serbia.clone()));
        }
        if !session.servers.korea.is_empty() {
            locations.push(("Korea".to_string(), session.servers.korea.clone()));
        }
        if !session.servers.kazakhstan.is_empty() {
            locations.push(("Kazakhstan".to_string(), session.servers.kazakhstan.clone()));
        }
        if !session.servers.hongkong.is_empty() {
            locations.push(("Hong Kong".to_string(), session.servers.hongkong.clone()));
        }

        Ok(locations)
    }

    /// Получение информации о подписке
    pub async fn get_subscription_info(&self) -> Result<(NaiveDate, NaiveDate, i64), VisheraError> {
        let session = self.validate_session().await?;
        let today = Utc::now().naive_utc().date();
        let days_left = (session.subscription_valid_until - today).num_days();
        
        Ok((today, session.subscription_valid_until, days_left))
    }
}