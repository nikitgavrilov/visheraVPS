use serde::{Deserialize, Serialize};
use chrono::{NaiveDate, Utc};
use sqlx::{FromRow, Pool, MySql};
use sqlx::mysql::MySqlPoolOptions;
use crate::core::VisheraError;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: u32,
    pub user_id: String,
    pub subscription_date: NaiveDate,
    pub subscription_day_left: NaiveDate,
    pub user_key: String,
    pub usa: String,
    pub netherlands: String,
    pub germany: String,
    pub finland: String,
    pub serbia: String,
    pub korea: String,
    pub kazakhstan: String,
    pub hongkong: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub user_id: String,
    pub subscription_days: u32,
    pub user_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateUserRequest {
    pub user_id: String,
    pub subscription_days: Option<u32>,
    pub user_key: Option<String>,
    pub usa: Option<String>,
    pub netherlands: Option<String>,
    pub germany: Option<String>,
    pub finland: Option<String>,
    pub serbia: Option<String>,
    pub korea: Option<String>,
    pub kazakhstan: Option<String>,
    pub hongkong: Option<String>,
}

#[derive(Debug)]
pub struct DatabaseManager {
    pool: Pool<MySql>,
}

impl DatabaseManager {
    pub async fn new(database_url: &str) -> Result<Self, VisheraError> {
        let pool = MySqlPoolOptions::new()
            .max_connections(5)
            .connect(database_url)
            .await
            .map_err(|e| VisheraError::DatabaseError(format!("Failed to connect to database: {}", e)))?;
        
        Ok(DatabaseManager { pool })
    }

    /// Получить пользователя по ID
    pub async fn get_user_by_id(&self, user_id: &str) -> Result<Option<User>, VisheraError> {
        let user = sqlx::query_as::<_, User>(
            "SELECT id, user_id, subscription_date, subscription_day_left, user_key, usa, netherlands, germany, finland, serbia, korea, kazakhstan, hongkong FROM users WHERE user_id = ?"
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| VisheraError::DatabaseError(format!("Failed to get user: {}", e)))?;

        Ok(user)
    }

    /// Получить пользователя по ключу
    pub async fn get_user_by_key(&self, user_key: &str) -> Result<Option<User>, VisheraError> {
        let user = sqlx::query_as::<_, User>(
            "SELECT id, user_id, subscription_date, subscription_day_left, user_key, usa, netherlands, germany, finland, serbia, korea, kazakhstan, hongkong FROM users WHERE user_key = ?"
        )
        .bind(user_key)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| VisheraError::DatabaseError(format!("Failed to get user by key: {}", e)))?;

        Ok(user)
    }

    /// Получить всех пользователей
    pub async fn get_all_users(&self) -> Result<Vec<User>, VisheraError> {
        let users = sqlx::query_as::<_, User>(
            "SELECT id, user_id, subscription_date, subscription_day_left, user_key, usa, netherlands, germany, finland, serbia, korea, kazakhstan, hongkong FROM users"
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| VisheraError::DatabaseError(format!("Failed to get users: {}", e)))?;

        Ok(users)
    }

    /// Создать нового пользователя
    pub async fn create_user(&self, request: CreateUserRequest) -> Result<User, VisheraError> {
        let subscription_date = Utc::now().naive_utc().date();
        let subscription_day_left = subscription_date + chrono::Duration::days(request.subscription_days as i64);

        let _result = sqlx::query(
            "INSERT INTO users (user_id, subscription_date, subscription_day_left, user_key, usa, netherlands, germany, finland, serbia, korea, kazakhstan, hongkong) 
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(&request.user_id)
        .bind(subscription_date)
        .bind(subscription_day_left)
        .bind(&request.user_key)
        .bind("")  // usa
        .bind("")  // netherlands
        .bind("")  // germany
        .bind("")  // finland
        .bind("")  // serbia
        .bind("")  // korea
        .bind("")  // kazakhstan
        .bind("")  // hongkong
        .execute(&self.pool)
        .await
        .map_err(|e| VisheraError::DatabaseError(format!("Failed to create user: {}", e)))?;

        // Получить созданного пользователя
        self.get_user_by_id(&request.user_id)
            .await?
            .ok_or_else(|| VisheraError::DatabaseError("Failed to retrieve created user".to_string()))
    }

    /// Обновить пользователя
    pub async fn update_user(&self, request: UpdateUserRequest) -> Result<User, VisheraError> {
        // Сначала получаем текущего пользователя
        let current_user = self.get_user_by_id(&request.user_id)
            .await?
            .ok_or_else(|| VisheraError::DatabaseError("User not found".to_string()))?;

        // Обновляем только переданные поля
        let subscription_day_left = if let Some(days) = request.subscription_days {
            Utc::now().naive_utc().date() + chrono::Duration::days(days as i64)
        } else {
            current_user.subscription_day_left
        };

        let user_key = request.user_key.unwrap_or(current_user.user_key);
        let usa = request.usa.unwrap_or(current_user.usa);
        let netherlands = request.netherlands.unwrap_or(current_user.netherlands);
        let germany = request.germany.unwrap_or(current_user.germany);
        let finland = request.finland.unwrap_or(current_user.finland);
        let serbia = request.serbia.unwrap_or(current_user.serbia);
        let korea = request.korea.unwrap_or(current_user.korea);
        let kazakhstan = request.kazakhstan.unwrap_or(current_user.kazakhstan);
        let hongkong = request.hongkong.unwrap_or(current_user.hongkong);

        sqlx::query(
            "UPDATE users SET subscription_day_left = ?, user_key = ?, usa = ?, netherlands = ?, germany = ?, finland = ?, serbia = ?, korea = ?, kazakhstan = ?, hongkong = ? WHERE user_id = ?"
        )
        .bind(subscription_day_left)
        .bind(user_key)
        .bind(usa)
        .bind(netherlands)
        .bind(germany)
        .bind(finland)
        .bind(serbia)
        .bind(korea)
        .bind(kazakhstan)
        .bind(hongkong)
        .bind(&request.user_id)
        .execute(&self.pool)
        .await
        .map_err(|e| VisheraError::DatabaseError(format!("Failed to update user: {}", e)))?;

        self.get_user_by_id(&request.user_id)
            .await?
            .ok_or_else(|| VisheraError::DatabaseError("Failed to retrieve updated user".to_string()))
    }

    /// Удалить пользователя
    pub async fn delete_user(&self, user_id: &str) -> Result<bool, VisheraError> {
        let result = sqlx::query("DELETE FROM users WHERE user_id = ?")
            .bind(user_id)
            .execute(&self.pool)
            .await
            .map_err(|e| VisheraError::DatabaseError(format!("Failed to delete user: {}", e)))?;

        Ok(result.rows_affected() > 0)
    }

    /// Проверить подписку пользователя
    pub async fn check_subscription(&self, user_id: &str) -> Result<bool, VisheraError> {
        let user = self.get_user_by_id(user_id).await?;
        
        match user {
            Some(user) => {
                let today = Utc::now().naive_utc().date();
                Ok(user.subscription_day_left >= today)
            }
            None => Ok(false),
        }
    }

    /// Получить серверы пользователя
    pub async fn get_user_servers(&self, user_id: &str) -> Result<Vec<(String, String)>, VisheraError> {
        let user = self.get_user_by_id(user_id)
            .await?
            .ok_or_else(|| VisheraError::DatabaseError("User not found".to_string()))?;

        let mut servers = Vec::new();
        
        if !user.usa.is_empty() {
            servers.push(("USA".to_string(), user.usa));
        }
        if !user.netherlands.is_empty() {
            servers.push(("Netherlands".to_string(), user.netherlands));
        }
        if !user.germany.is_empty() {
            servers.push(("Germany".to_string(), user.germany));
        }
        if !user.finland.is_empty() {
            servers.push(("Finland".to_string(), user.finland));
        }
        if !user.serbia.is_empty() {
            servers.push(("Serbia".to_string(), user.serbia));
        }
        if !user.korea.is_empty() {
            servers.push(("Korea".to_string(), user.korea));
        }
        if !user.kazakhstan.is_empty() {
            servers.push(("Kazakhstan".to_string(), user.kazakhstan));
        }
        if !user.hongkong.is_empty() {
            servers.push(("Hong Kong".to_string(), user.hongkong));
        }

        Ok(servers)
    }

    /// Проверить соединение с базой данных
    pub async fn check_connection(&self) -> Result<bool, VisheraError> {
        sqlx::query("SELECT 1")
            .execute(&self.pool)
            .await
            .map(|_| true)
            .map_err(|e| VisheraError::DatabaseError(format!("Database connection failed: {}", e)))
    }
}