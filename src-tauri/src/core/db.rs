use crate::core::VisheraError;
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::mysql::MySqlPoolOptions;
use sqlx::{MySql, Pool, Row};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: u32,
    pub user_id: String,
    pub subscription_date: NaiveDate,
    pub subscription_day_left: NaiveDate,
    pub user_key: String,
    pub servers: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub acquire_timeout: Duration,
    pub idle_timeout: Duration,
    pub max_lifetime: Duration,
    pub connect_timeout: Duration,
    pub health_check_interval: Duration,
    pub retry_attempts: u32,
    pub retry_delay: Duration,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: "mysql://vishera_user:l7SO8mzasEfAPja@146.19.247.155:3306/vishera_db".to_string(),
            max_connections: 20,
            min_connections: 5,
            acquire_timeout: Duration::from_secs(30),
            idle_timeout: Duration::from_secs(300),
            max_lifetime: Duration::from_secs(1800),
            connect_timeout: Duration::from_secs(30),
            health_check_interval: Duration::from_secs(60),
            retry_attempts: 3,
            retry_delay: Duration::from_secs(5),
        }
    }
}

#[derive(Debug)]
pub struct DatabaseManager {
    pool: Pool<MySql>,
    config: DatabaseConfig,
    columns_cache: Mutex<Option<(Vec<String>, Instant)>>,
    cache_valid: AtomicBool,
    // Убрано неиспользуемое поле health_check_task
}

impl DatabaseManager {
    pub async fn new(database_url: &str) -> Result<Self, VisheraError> {
        let config = DatabaseConfig {
            url: database_url.to_string(),
            ..Default::default()
        };
        Self::with_config(config).await
    }

    pub async fn with_config(config: DatabaseConfig) -> Result<Self, VisheraError> {
        let pool = Self::create_pool_with_retry(&config).await?;

        let manager = DatabaseManager {
            pool,
            config,
            columns_cache: Mutex::new(None),
            cache_valid: AtomicBool::new(false),
        };

        Ok(manager)
    }

    async fn create_pool_with_retry(config: &DatabaseConfig) -> Result<Pool<MySql>, VisheraError> {
        let mut last_error = None;

        for attempt in 0..config.retry_attempts {
            match Self::create_pool(config).await {
                Ok(pool) => {
                    if attempt > 0 {
                        log::info!(
                            "✅ Database connection established after {} attempts",
                            attempt + 1
                        );
                    }
                    return Ok(pool);
                }
                Err(e) => {
                    last_error = Some(e);
                    if attempt < config.retry_attempts - 1 {
                        let delay = config.retry_delay * (attempt + 1);
                        log::warn!(
                            "⚠️ Database connection attempt {}/{} failed: {}. Retrying in {:?}...",
                            attempt + 1,
                            config.retry_attempts,
                            last_error.as_ref().unwrap(),
                            delay
                        );
                        tokio::time::sleep(delay).await;
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| {
            VisheraError::DatabaseError("All database connection attempts failed".to_string())
        }))
    }

    async fn create_pool(config: &DatabaseConfig) -> Result<Pool<MySql>, VisheraError> {
        let pool = MySqlPoolOptions::new()
            .max_connections(config.max_connections)
            .min_connections(config.min_connections)
            .acquire_timeout(config.acquire_timeout)
            .idle_timeout(config.idle_timeout)
            .max_lifetime(config.max_lifetime)
            .test_before_acquire(true)
            .after_connect(|conn, _meta| {
                Box::pin(async move {
                    {
                        let conn_ref = &mut *conn;
                        sqlx::query("SET SESSION wait_timeout = 300")
                            .execute(conn_ref)
                            .await?;
                    }
                    {
                        let conn_ref = &mut *conn;
                        sqlx::query("SET SESSION sql_mode = 'TRADITIONAL'")
                            .execute(conn_ref)
                            .await?;
                    }
                    Ok(())
                })
            })
            .connect(&config.url)
            .await
            .map_err(|e| {
                VisheraError::DatabaseError(format!("Failed to connect to database: {}", e))
            })?;

        Ok(pool)
    }

    pub async fn get_user_by_id(&self, user_id: &str) -> Result<Option<User>, VisheraError> {
        let columns = self.get_cached_columns().await?;

        let query = self.build_dynamic_user_query(&columns);

        let row = sqlx::query(&query)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| VisheraError::DatabaseError(format!("Failed to get user: {}", e)))?;

        match row {
            Some(row) => {
                let id: u32 = row
                    .try_get("id")
                    .map_err(|e| VisheraError::DatabaseError(format!("Failed to get id: {}", e)))?;
                let user_id: String = row.try_get("user_id").map_err(|e| {
                    VisheraError::DatabaseError(format!("Failed to get user_id: {}", e))
                })?;
                let subscription_date: NaiveDate =
                    row.try_get("subscription_date").map_err(|e| {
                        VisheraError::DatabaseError(format!(
                            "Failed to get subscription_date: {}",
                            e
                        ))
                    })?;
                let subscription_day_left: NaiveDate =
                    row.try_get("subscription_day_left").map_err(|e| {
                        VisheraError::DatabaseError(format!(
                            "Failed to get subscription_day_left: {}",
                            e
                        ))
                    })?;
                let user_key: String = row.try_get("user_key").map_err(|e| {
                    VisheraError::DatabaseError(format!("Failed to get user_key: {}", e))
                })?;

                let servers = self.extract_servers_from_row(&row, &columns).await?;

                Ok(Some(User {
                    id,
                    user_id,
                    subscription_date,
                    subscription_day_left,
                    user_key,
                    servers,
                }))
            }
            None => Ok(None),
        }
    }

    pub async fn get_user_by_key(&self, user_key: &str) -> Result<Option<User>, VisheraError> {
        let columns = self.get_cached_columns().await?;
        let base_query = self.build_dynamic_user_query(&columns);
        let query = base_query.replace("WHERE user_id = ?", "WHERE user_key = ?");

        let row = sqlx::query(&query)
            .bind(user_key)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| {
                VisheraError::DatabaseError(format!("Failed to get user by key: {}", e))
            })?;

        match row {
            Some(row) => {
                let id: u32 = row
                    .try_get("id")
                    .map_err(|e| VisheraError::DatabaseError(format!("Failed to get id: {}", e)))?;
                let user_id: String = row.try_get("user_id").map_err(|e| {
                    VisheraError::DatabaseError(format!("Failed to get user_id: {}", e))
                })?;
                let subscription_date: NaiveDate =
                    row.try_get("subscription_date").map_err(|e| {
                        VisheraError::DatabaseError(format!(
                            "Failed to get subscription_date: {}",
                            e
                        ))
                    })?;
                let subscription_day_left: NaiveDate =
                    row.try_get("subscription_day_left").map_err(|e| {
                        VisheraError::DatabaseError(format!(
                            "Failed to get subscription_day_left: {}",
                            e
                        ))
                    })?;
                let user_key: String = row.try_get("user_key").map_err(|e| {
                    VisheraError::DatabaseError(format!("Failed to get user_key: {}", e))
                })?;

                let servers = self.extract_servers_from_row(&row, &columns).await?;

                Ok(Some(User {
                    id,
                    user_id,
                    subscription_date,
                    subscription_day_left,
                    user_key,
                    servers,
                }))
            }
            None => Ok(None),
        }
    }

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

    pub async fn get_user_servers(
        &self,
        user_id: &str,
    ) -> Result<HashMap<String, String>, VisheraError> {
        let user = self
            .get_user_by_id(user_id)
            .await?
            .ok_or_else(|| VisheraError::DatabaseError("User not found".to_string()))?;

        let servers: HashMap<String, String> = user
            .servers
            .into_iter()
            .filter(|(_, uri)| !uri.is_empty())
            .collect();

        Ok(servers)
    }

    pub async fn check_connection(&self) -> Result<bool, VisheraError> {
        sqlx::query("SELECT 1")
            .execute(&self.pool)
            .await
            .map(|_| true)
            .map_err(|e| VisheraError::DatabaseError(format!("Database connection failed: {}", e)))
    }

    async fn get_cached_columns(&self) -> Result<Vec<String>, VisheraError> {
        {
            let cache_guard = self.columns_cache.lock().await;
            if let Some((columns, timestamp)) = cache_guard.as_ref() {
                if timestamp.elapsed() < Duration::from_secs(300) {
                    return Ok(columns.clone());
                }
            }
        }

        let columns = self.get_location_columns().await?;
        let mut cache_guard = self.columns_cache.lock().await;
        *cache_guard = Some((columns.clone(), Instant::now()));
        self.cache_valid.store(true, Ordering::Release);

        Ok(columns)
    }

    async fn get_location_columns(&self) -> Result<Vec<String>, VisheraError> {
        let query = "
            SELECT COLUMN_NAME 
            FROM INFORMATION_SCHEMA.COLUMNS 
            WHERE TABLE_NAME = ? 
            AND TABLE_SCHEMA = DATABASE()
            AND COLUMN_NAME NOT IN ('id', 'user_id', 'subscription_date', 'subscription_day_left', 'user_key')
        ";

        let columns: Vec<(String,)> = sqlx::query_as(query)
            .bind("users")
            .fetch_all(&self.pool)
            .await
            .map_err(|e| {
                VisheraError::DatabaseError(format!("Failed to get table columns: {}", e))
            })?;

        Ok(columns.into_iter().map(|(col,)| col).collect())
    }

    fn build_dynamic_user_query(&self, columns: &[String]) -> String {
        let selected_columns = columns.join(", ");
        format!(
            "SELECT id, user_id, subscription_date, subscription_day_left, user_key, {} FROM users WHERE user_id = ?",
            selected_columns
        )
    }

    async fn extract_servers_from_row(
        &self,
        row: &sqlx::mysql::MySqlRow,
        columns: &[String],
    ) -> Result<HashMap<String, String>, VisheraError> {
        let mut servers = HashMap::new();

        for column in columns {
            let value: String = row.try_get(column.as_str()).map_err(|e| {
                VisheraError::DatabaseError(format!("Failed to get column {}: {}", column, e))
            })?;
            servers.insert(column.clone(), value);
        }

        Ok(servers)
    }

    pub fn get_config(&self) -> &DatabaseConfig {
        &self.config
    }

    pub async fn invalidate_cache(&self) {
        let mut cache_guard = self.columns_cache.lock().await;
        *cache_guard = None;
        self.cache_valid.store(false, Ordering::Release);
        log::info!("Database cache invalidated");
    }

    pub fn is_cache_valid(&self) -> bool {
        self.cache_valid.load(Ordering::Acquire)
    }
}
