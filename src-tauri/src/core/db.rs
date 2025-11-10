use crate::core::VisheraError;
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::mysql::MySqlPoolOptions;
use sqlx::{MySql, Pool, Row};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: u32,
    pub user_id: String,
    pub subscription_date: NaiveDate,
    pub subscription_day_left: NaiveDate,
    pub user_key: String,
    pub servers: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub user_id: String,
    pub subscription_days: u32,
    pub user_key: String,
    pub servers: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateUserRequest {
    pub user_id: String,
    pub subscription_days: Option<u32>,
    pub user_key: Option<String>,
    pub servers: Option<HashMap<String, String>>,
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
            .map_err(|e| {
                VisheraError::DatabaseError(format!("Failed to connect to database: {}", e))
            })?;

        Ok(DatabaseManager { pool })
    }

    pub async fn get_user_by_id(&self, user_id: &str) -> Result<Option<User>, VisheraError> {
        let columns = self.get_location_columns().await?;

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
        let columns = self.get_location_columns().await?;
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

    pub async fn get_all_users(&self) -> Result<Vec<User>, VisheraError> {
        let columns = self.get_location_columns().await?;
        let mut users = Vec::new();

        let base_query = self
            .build_dynamic_user_query(&columns)
            .replace("WHERE user_id = ?", "");

        let rows = sqlx::query(&base_query)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| VisheraError::DatabaseError(format!("Failed to get users: {}", e)))?;

        for row in rows {
            let id: u32 = row
                .try_get("id")
                .map_err(|e| VisheraError::DatabaseError(format!("Failed to get id: {}", e)))?;
            let user_id: String = row.try_get("user_id").map_err(|e| {
                VisheraError::DatabaseError(format!("Failed to get user_id: {}", e))
            })?;
            let subscription_date: NaiveDate = row.try_get("subscription_date").map_err(|e| {
                VisheraError::DatabaseError(format!("Failed to get subscription_date: {}", e))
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

            users.push(User {
                id,
                user_id,
                subscription_date,
                subscription_day_left,
                user_key,
                servers,
            });
        }

        Ok(users)
    }

    pub async fn create_user(&self, request: CreateUserRequest) -> Result<User, VisheraError> {
        let subscription_date = Utc::now().naive_utc().date();
        let subscription_day_left =
            subscription_date + chrono::Duration::days(request.subscription_days as i64);

        let servers = request.servers.unwrap_or_default();
        let columns = self.get_location_columns().await?;

        // Строим динамический INSERT запрос
        let column_names: Vec<String> = columns.iter().cloned().collect();
        let placeholders: Vec<String> = columns.iter().map(|_| "?".to_string()).collect();

        let query = format!(
            "INSERT INTO users (user_id, subscription_date, subscription_day_left, user_key, {}) VALUES (?, ?, ?, ?, {})",
            column_names.join(", "),
            placeholders.join(", ")
        );

        let mut query_builder = sqlx::query(&query)
            .bind(&request.user_id)
            .bind(subscription_date)
            .bind(subscription_day_left)
            .bind(&request.user_key);

        for column in &columns {
            if let Some(server_uri) = servers.get(column) {
                query_builder = query_builder.bind(server_uri);
            } else {
                query_builder = query_builder.bind("");
            }
        }

        query_builder
            .execute(&self.pool)
            .await
            .map_err(|e| VisheraError::DatabaseError(format!("Failed to create user: {}", e)))?;

        self.get_user_by_id(&request.user_id).await?.ok_or_else(|| {
            VisheraError::DatabaseError("Failed to retrieve created user".to_string())
        })
    }

    pub async fn update_user(&self, request: UpdateUserRequest) -> Result<User, VisheraError> {
        let current_user = self
            .get_user_by_id(&request.user_id)
            .await?
            .ok_or_else(|| VisheraError::DatabaseError("User not found".to_string()))?;

        let subscription_day_left = if let Some(days) = request.subscription_days {
            Utc::now().naive_utc().date() + chrono::Duration::days(days as i64)
        } else {
            current_user.subscription_day_left
        };

        let user_key = request.user_key.unwrap_or(current_user.user_key);
        let servers = request.servers.unwrap_or(current_user.servers);
        let columns = self.get_location_columns().await?;

        // Строим динамический UPDATE запрос
        let set_parts: Vec<String> = columns.iter().map(|col| format!("{} = ?", col)).collect();

        let query = format!(
            "UPDATE users SET subscription_day_left = ?, user_key = ?, {} WHERE user_id = ?",
            set_parts.join(", ")
        );

        let mut query_builder = sqlx::query(&query)
            .bind(subscription_day_left)
            .bind(user_key);

        for column in &columns {
            if let Some(server_uri) = servers.get(column) {
                query_builder = query_builder.bind(server_uri);
            } else {
                query_builder = query_builder.bind("");
            }
        }

        query_builder = query_builder.bind(&request.user_id);

        query_builder
            .execute(&self.pool)
            .await
            .map_err(|e| VisheraError::DatabaseError(format!("Failed to update user: {}", e)))?;

        self.get_user_by_id(&request.user_id).await?.ok_or_else(|| {
            VisheraError::DatabaseError("Failed to retrieve updated user".to_string())
        })
    }

    pub async fn delete_user(&self, user_id: &str) -> Result<bool, VisheraError> {
        let result = sqlx::query("DELETE FROM users WHERE user_id = ?")
            .bind(user_id)
            .execute(&self.pool)
            .await
            .map_err(|e| VisheraError::DatabaseError(format!("Failed to delete user: {}", e)))?;

        Ok(result.rows_affected() > 0)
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

        // Фильтруем только непустые серверы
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

    // Вспомогательные методы для динамической работы с БД

    async fn get_location_columns(&self) -> Result<Vec<String>, VisheraError> {
        // Получаем все колонки таблицы users, исключая системные
        let query = "
            SELECT COLUMN_NAME 
            FROM INFORMATION_SCHEMA.COLUMNS 
            WHERE TABLE_NAME = 'users' 
            AND TABLE_SCHEMA = DATABASE()
            AND COLUMN_NAME NOT IN ('id', 'user_id', 'subscription_date', 'subscription_day_left', 'user_key')
        ";

        let columns: Vec<(String,)> =
            sqlx::query_as(query)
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
}
