// src-backend/src/core/commands.rs
use crate::core::auth::UserSession;
use crate::core::db::{CreateUserRequest, UpdateUserRequest, User};
use crate::core::DnsScanResult;
use crate::core::DnsTestResults;
use crate::core::DnsTester;
use crate::core::RoutingMode;
use crate::core::VisheraConfig;
use crate::core::VisheraError;
use crate::core::VisheraStatus;
use crate::get_auth_manager;
use crate::get_database_manager;
use crate::get_vishera_manager;
use crate::quick_connect;
use crate::quick_disconnect;
use serde::{Deserialize, Serialize};
use tauri::command;

#[derive(Serialize, Deserialize, Debug)]
pub struct ConnectRequest {
    pub uri: String,
    pub mode: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PingRequest {
    pub server: String,
    pub port: u16,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CommandResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

// Общий обработчик ошибок
fn handle_result<T, E: std::fmt::Display>(result: Result<T, E>) -> CommandResponse<T> {
    match result {
        Ok(data) => CommandResponse {
            success: true,
            data: Some(data),
            error: None,
        },
        Err(err) => CommandResponse {
            success: false,
            data: None,
            error: Some(err.to_string()),
        },
    }
}

// Команды аутентификации и управления пользователями
#[command]
pub async fn authenticate_user(user_key: String) -> CommandResponse<UserSession> {
    log::info!("Received authenticate_user request");

    let auth_manager = get_auth_manager();
    let result = auth_manager.authenticate_for_cli(&user_key).await;
    handle_result(result)
}

#[command]
pub async fn get_user_session() -> CommandResponse<Option<UserSession>> {
    log::info!("Received get_user_session request");

    let auth_manager = get_auth_manager();
    let session = auth_manager.get_current_session().await;

    CommandResponse {
        success: true,
        data: Some(session),
        error: None,
    }
}

#[command]
pub async fn validate_session() -> CommandResponse<UserSession> {
    log::info!("Received validate_session request");

    let auth_manager = get_auth_manager();
    let result = auth_manager.validate_session().await;
    handle_result(result)
}

#[command]
pub async fn logout_user() -> CommandResponse<bool> {
    log::info!("Received logout_user request");

    let auth_manager = get_auth_manager();

    // Используем let _ = для обработки Result и избежания предупреждения
    match auth_manager.logout().await {
        Ok(()) => {
            log::info!("Logout completed successfully");
            CommandResponse {
                success: true,
                data: Some(true),
                error: None,
            }
        }
        Err(e) => {
            log::error!("Logout failed: {}", e);
            CommandResponse {
                success: false,
                data: Some(false),
                error: Some(e.to_string()),
            }
        }
    }
}

#[command]
pub async fn get_available_locations() -> CommandResponse<Vec<(String, String)>> {
    log::info!("Received get_available_locations request");

    let auth_manager = get_auth_manager();
    let result = auth_manager.get_available_locations().await;
    handle_result(result)
}

#[command]
pub async fn connect_to_location(location: String, mode: String) -> CommandResponse<VisheraStatus> {
    log::info!(
        "Received connect_to_location request: location={}, mode={}",
        location,
        mode
    );

    let auth_manager = get_auth_manager();
    let routing_mode = match mode.as_str() {
        "global" => RoutingMode::Global,
        "rule" => RoutingMode::Rule,
        "custom" => RoutingMode::Custom,
        _ => {
            return CommandResponse {
                success: false,
                data: None,
                error: Some(format!("Invalid routing mode: {}", mode)),
            };
        }
    };

    let server_uri = match auth_manager.check_location_access(&location).await {
        Ok(uri) => uri,
        Err(e) => {
            return CommandResponse {
                success: false,
                data: None,
                error: Some(e.to_string()),
            };
        }
    };

    let manager = get_vishera_manager();

    match VisheraConfig::from_vless_uri(&server_uri).await {
        Ok(config) => {
            let manager_guard = manager.lock().await;
            let result = manager_guard.start(config, routing_mode).await;
            handle_result(result)
        }
        Err(e) => CommandResponse {
            success: false,
            data: None,
            error: Some(e.to_string()),
        },
    }
}

#[command]
pub async fn refresh_user_data() -> CommandResponse<UserSession> {
    log::info!("Received refresh_user_data request");

    let auth_manager = get_auth_manager();
    let result = auth_manager.refresh_user_data().await;
    handle_result(result)
}

#[command]
pub async fn get_subscription_info() -> CommandResponse<(chrono::NaiveDate, chrono::NaiveDate, i64)>
{
    log::info!("Received get_subscription_info request");

    let auth_manager = get_auth_manager();
    let result = auth_manager.get_subscription_info().await;
    handle_result(result)
}

// Существующие команды (оставляем для обратной совместимости)
#[command]
pub async fn connect(request: ConnectRequest) -> CommandResponse<VisheraStatus> {
    log::info!("Received connect request: {:?}", request);

    let mode = match request.mode.as_str() {
        "global" => RoutingMode::Global,
        "rule" => RoutingMode::Rule,
        "custom" => RoutingMode::Custom,
        _ => {
            log::error!("Invalid routing mode: {}", request.mode);
            return CommandResponse {
                success: false,
                data: None,
                error: Some(format!("Invalid routing mode: {}", request.mode)),
            };
        }
    };

    let result = quick_connect(&request.uri, mode).await;
    handle_result(result)
}

#[command]
pub async fn disconnect() -> CommandResponse<VisheraStatus> {
    log::info!("Received disconnect request");
    let result = quick_disconnect().await;
    handle_result(result)
}

// Используем другое имя для избежания конфликта
#[command]
pub async fn get_app_status() -> CommandResponse<VisheraStatus> {
    log::info!("Received status request");
    let status = crate::get_status().await;
    CommandResponse {
        success: true,
        data: Some(status),
        error: None,
    }
}

// Используем другие имена для DNS функций
#[command]
pub async fn test_dns() -> CommandResponse<DnsTestResults> {
    log::info!("Received test DNS servers request");
    let result = crate::test_dns_servers().await;
    handle_result(result)
}

#[command]
pub async fn auto_dns_configure() -> CommandResponse<DnsScanResult> {
    log::info!("Received auto-configure DNS request");
    let result = crate::auto_configure_dns().await;
    handle_result(result)
}

#[command]
pub async fn generate_dns_config() -> CommandResponse<serde_json::Value> {
    log::info!("Received generate optimized DNS config request");
    let result = crate::generate_optimized_dns_config().await;
    handle_result(result)
}

#[command]
pub async fn clear_dns_cache() -> CommandResponse<bool> {
    log::info!("Received clear DNS cache request");

    let dns_tester = DnsTester::new();
    dns_tester.clear_cache().await;

    CommandResponse {
        success: true,
        data: Some(true),
        error: None,
    }
}

#[command]
pub async fn get_dns_cache_stats() -> CommandResponse<crate::core::CacheStats> {
    log::info!("Received get DNS cache stats request");

    let dns_tester = DnsTester::new();
    let stats = dns_tester.get_cache_stats().await;

    CommandResponse {
        success: true,
        data: Some(stats),
        error: None,
    }
}

#[command]
pub async fn quick_dns_scan() -> CommandResponse<DnsScanResult> {
    log::info!("Received quick DNS scan request");

    let dns_tester = DnsTester::new();
    let result = dns_tester.auto_configure_dns().await;
    handle_result(result)
}

#[command]
pub async fn ping_server_endpoint(request: PingRequest) -> CommandResponse<Option<u64>> {
    log::info!("Received ping server request: {:?}", request);
    let latency = crate::ping_server(&request.server, request.port).await;
    CommandResponse {
        success: true,
        data: Some(latency),
        error: None,
    }
}

#[command]
pub async fn generate_rule_config(process_names: Vec<String>) -> CommandResponse<bool> {
    log::info!(
        "Received generate custom rule config request for processes: {:?}",
        process_names
    );

    if process_names.is_empty() {
        return CommandResponse {
            success: false,
            data: None,
            error: Some("Process names list cannot be empty".to_string()),
        };
    }

    let result = crate::generate_custom_rule_config(process_names);
    handle_result(result.map(|_| true))
}

#[command]
pub async fn health_check() -> CommandResponse<bool> {
    log::info!("Received health check request");
    CommandResponse {
        success: true,
        data: Some(true),
        error: None,
    }
}

// Новые команды для DNS-кеширования
#[command]
pub async fn get_dns_resolution_cache_stats() -> CommandResponse<crate::core::ResolutionCacheStats>
{
    log::info!("Received get DNS resolution cache stats request");

    let dns_tester = DnsTester::new();
    let stats = dns_tester.get_resolution_cache_stats().await;

    CommandResponse {
        success: true,
        data: Some(stats),
        error: None,
    }
}

#[command]
pub async fn clear_dns_resolution_cache() -> CommandResponse<bool> {
    log::info!("Received clear DNS resolution cache request");

    let dns_tester = DnsTester::new();
    dns_tester.clear_resolution_cache().await;

    CommandResponse {
        success: true,
        data: Some(true),
        error: None,
    }
}

#[command]
pub async fn cleanup_expired_dns_resolutions() -> CommandResponse<usize> {
    log::info!("Received cleanup expired DNS resolutions request");

    let dns_tester = DnsTester::new();
    let removed_count = dns_tester.cleanup_expired_resolutions().await;

    CommandResponse {
        success: true,
        data: Some(removed_count),
        error: None,
    }
}

#[command]
pub async fn resolve_domain_with_cache(domain: String) -> CommandResponse<Vec<String>> {
    log::info!("Received resolve domain with cache request: {}", domain);

    let dns_tester = DnsTester::new();
    let result = dns_tester.resolve_domain_with_cache(&domain).await;

    match result {
        Ok(ips) => {
            let ip_strings: Vec<String> = ips.iter().map(|ip| ip.to_string()).collect();
            CommandResponse {
                success: true,
                data: Some(ip_strings),
                error: None,
            }
        }
        Err(e) => CommandResponse {
            success: false,
            data: None,
            error: Some(e.to_string()),
        },
    }
}

// Команды управления пользователями (административные)
#[command]
pub async fn get_user(user_id: String) -> CommandResponse<User> {
    log::info!("Received get_user request for: {}", user_id);

    let db_manager = get_database_manager();
    let result = db_manager
        .get_user_by_id(&user_id)
        .await
        .and_then(|user| user.ok_or_else(|| VisheraError::UserNotFound(user_id)));

    handle_result(result)
}

#[command]
pub async fn get_all_users() -> CommandResponse<Vec<User>> {
    log::info!("Received get_all_users request");

    let db_manager = get_database_manager();
    let result = db_manager.get_all_users().await;

    handle_result(result)
}

#[command]
pub async fn create_user(request: CreateUserRequest) -> CommandResponse<User> {
    log::info!("Received create_user request for: {}", request.user_id);

    let db_manager = get_database_manager();
    let result = db_manager.create_user(request).await;

    handle_result(result)
}

#[command]
pub async fn update_user(request: UpdateUserRequest) -> CommandResponse<User> {
    log::info!("Received update_user request for: {}", request.user_id);

    let db_manager = get_database_manager();
    let result = db_manager.update_user(request).await;

    handle_result(result)
}

#[command]
pub async fn delete_user(user_id: String) -> CommandResponse<bool> {
    log::info!("Received delete_user request for: {}", user_id);

    let db_manager = get_database_manager();
    let result = db_manager.delete_user(&user_id).await;

    handle_result(result)
}

#[command]
pub async fn check_subscription(user_id: String) -> CommandResponse<bool> {
    log::info!("Received check_subscription request for: {}", user_id);

    let db_manager = get_database_manager();
    let result = db_manager.check_subscription(&user_id).await;

    handle_result(result)
}

#[command]
pub async fn get_user_servers(user_id: String) -> CommandResponse<Vec<(String, String)>> {
    log::info!("Received get_user_servers request for: {}", user_id);

    let db_manager = get_database_manager();
    let result = db_manager.get_user_servers(&user_id).await;

    handle_result(result)
}

#[command]
pub async fn check_database_connection() -> CommandResponse<bool> {
    log::info!("Received check_database_connection request");

    let db_manager = get_database_manager();
    let result = db_manager.check_connection().await;

    handle_result(result)
}

#[command]
pub async fn validate_user_access(
    user_id: String,
    server_location: String,
) -> CommandResponse<bool> {
    log::info!(
        "Received validate_user_access request for user: {} to server: {}",
        user_id,
        server_location
    );

    let db_manager = get_database_manager();

    let has_subscription = match db_manager.check_subscription(&user_id).await {
        Ok(result) => result,
        Err(e) => {
            return CommandResponse {
                success: false,
                data: Some(false),
                error: Some(e.to_string()),
            };
        }
    };

    if !has_subscription {
        return CommandResponse {
            success: false,
            data: Some(false),
            error: Some("Subscription expired".to_string()),
        };
    }

    let user = match db_manager.get_user_by_id(&user_id).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return CommandResponse {
                success: false,
                data: Some(false),
                error: Some("User not found".to_string()),
            };
        }
        Err(e) => {
            return CommandResponse {
                success: false,
                data: Some(false),
                error: Some(e.to_string()),
            };
        }
    };

    let has_access = match server_location.as_str() {
        "usa" => !user.usa.is_empty(),
        "netherlands" => !user.netherlands.is_empty(),
        "germany" => !user.germany.is_empty(),
        "finland" => !user.finland.is_empty(),
        "serbia" => !user.serbia.is_empty(),
        "korea" => !user.korea.is_empty(),
        "kazakhstan" => !user.kazakhstan.is_empty(),
        "hongkong" => !user.hongkong.is_empty(),
        _ => false,
    };

    CommandResponse {
        success: true,
        data: Some(has_access),
        error: None,
    }
}
