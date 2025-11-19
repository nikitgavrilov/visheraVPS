use crate::core::auth::UserSession;
use crate::core::config::{RoutingMode, VisheraConfig};
use crate::core::manager::VisheraStatus;
use crate::error::VisheraError;
use crate::services::dns::DnsScanResult;
use crate::services::net::measure_latency as ping_server;
use crate::state::get_auth_manager;
use crate::state::get_vishera_manager;
use crate::{
    auto_configure_dns as auto_conf_dns_fn, generate_custom_rule_config,
    generate_optimized_dns_config, get_status as get_status_fn, CustomRuleRequest,
};
use serde_json;
use std::net::IpAddr;
use std::str::FromStr;

// --- Validation Functions ---

fn validate_vless_uri(uri: &str) -> Result<(), String> {
    if !uri.starts_with("vless://") {
        return Err("Invalid protocol. Only vless:// is supported".to_string());
    }

    if uri.len() > 10000 {
        return Err("URI too long".to_string());
    }

    if uri.contains('\0') || uri.contains("..") {
        return Err("Invalid characters in URI".to_string());
    }

    let parts: Vec<&str> = uri.split('@').collect();
    if parts.len() != 2 {
        return Err("Invalid URI format. Expected: vless://uuid@host:port?params".to_string());
    }

    let credentials_and_host = parts[1];
    let host_port_parts: Vec<&str> = credentials_and_host
        .split('/')
        .next()
        .unwrap()
        .split(':')
        .collect();

    if host_port_parts.len() < 2 {
        return Err("Invalid URI format. Missing host or port".to_string());
    }

    if let Ok(port) = host_port_parts[1]
        .split('?')
        .next()
        .unwrap_or("")
        .parse::<u16>()
    {
        if port == 0 {
            return Err("Invalid port number".to_string());
        }
    } else {
        return Err("Invalid port number".to_string());
    }

    Ok(())
}

fn validate_user_key(user_key: &str) -> Result<(), String> {
    if user_key.is_empty() {
        return Err("User key cannot be empty".to_string());
    }
    if user_key.len() > 256 {
        return Err("User key too long".to_string());
    }
    if user_key.chars().any(|c| {
        matches!(
            c,
            '\0' | '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'
        )
    }) {
        return Err("Invalid characters in user key".to_string());
    }
    Ok(())
}

fn validate_domain(domain: &str) -> Result<(), String> {
    if domain.is_empty() {
        return Err("Domain cannot be empty".to_string());
    }
    if domain.len() > 253 {
        return Err("Domain too long".to_string());
    }
    if domain.contains('\0') || domain.contains("..") {
        return Err("Invalid characters in domain".to_string());
    }
    if domain.starts_with('-') || domain.ends_with('-') {
        return Err("Domain cannot start or end with hyphen".to_string());
    }
    Ok(())
}

fn validate_location(location: &str) -> Result<(), String> {
    if location.is_empty() {
        return Err("Location cannot be empty".to_string());
    }
    if location.len() > 100 {
        return Err("Location name too long".to_string());
    }
    if location.chars().any(|c| {
        matches!(
            c,
            '\0' | '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'
        )
    }) {
        return Err("Invalid characters in location".to_string());
    }
    Ok(())
}

fn validate_cidr(cidr: &str) -> Result<(), String> {
    if cidr.is_empty() {
        return Err("CIDR cannot be empty".to_string());
    }
    if cidr.len() > 50 {
        return Err("CIDR too long".to_string());
    }
    if !cidr.contains('/') {
        return Err("Invalid CIDR format. Expected: IP/CIDR".to_string());
    }
    let parts: Vec<&str> = cidr.split('/').collect();
    if parts.len() != 2 {
        return Err("Invalid CIDR format".to_string());
    }
    if IpAddr::from_str(parts[0]).is_err() {
        return Err("Invalid IP address in CIDR".to_string());
    }
    if let Ok(mask) = parts[1].parse::<u8>() {
        if mask > 32 {
            return Err("Invalid CIDR mask".to_string());
        }
    } else {
        return Err("Invalid CIDR mask".to_string());
    }
    Ok(())
}

// --- Helper Wrappers from crate root to ensure safety ---
// NOTE: quick_connect imported from lib.rs logic is exposed in Commands indirectly

async fn cmd_quick_connect(uri: String, mode: RoutingMode) -> Result<VisheraStatus, VisheraError> {
    // Delegate to library function
    crate::quick_connect(&uri, mode).await
}
async fn cmd_quick_disconnect() -> Result<VisheraStatus, VisheraError> {
    crate::quick_disconnect().await
}

// --- Commands ---

#[tauri::command]
pub async fn connect(uri: String, mode: String) -> Result<VisheraStatus, String> {
    validate_vless_uri(&uri)?;

    let routing_mode = match mode.as_str() {
        "global" => RoutingMode::Global,
        "custom ru" => RoutingMode::CustomRu,
        "custom" => RoutingMode::Custom,
        _ => return Err("Invalid routing mode".to_string()),
    };

    cmd_quick_connect(uri, routing_mode).await.map_err(|e| {
        log::error!("Connection failed: {}", e);
        e.to_string()
    })
}

#[tauri::command]
pub async fn disconnect() -> Result<VisheraStatus, String> {
    cmd_quick_disconnect().await.map_err(|e| {
        log::error!("Disconnect failed: {}", e);
        e.to_string()
    })
}

#[tauri::command]
pub async fn get_app_status() -> Result<VisheraStatus, String> {
    Ok(get_status_fn().await)
}

#[tauri::command]
pub async fn authenticate_user(user_key: String) -> Result<UserSession, String> {
    validate_user_key(&user_key)?;

    let auth_manager = get_auth_manager();
    auth_manager.authenticate(&user_key).await.map_err(|e| {
        log::error!("Authentication failed: {}", e);
        e.to_string()
    })
}

#[tauri::command]
pub async fn get_user_session() -> Result<Option<UserSession>, String> {
    let auth_manager = get_auth_manager();

    // Проверяем статус подписки для активной сессии
    if let Ok(session) = auth_manager.validate_session_with_refresh().await {
        Ok(Some(session))
    } else {
        Ok(None)
    }
}

#[tauri::command]
pub async fn validate_session() -> Result<UserSession, String> {
    let auth_manager = get_auth_manager();

    // Используем расширенную проверку с обновлением данных
    auth_manager
        .validate_session_with_refresh()
        .await
        .map_err(|e| {
            if let VisheraError::SubscriptionExpired = e {
                log::warn!("Session validation failed: subscription expired");
            }
            log::error!("Session validation failed: {}", e);
            e.to_string()
        })
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct LogoutResult {
    pub success: bool,
    pub vpn_disconnected: bool,
    pub message: String,
}

#[tauri::command]
pub async fn logout_user() -> Result<LogoutResult, String> {
    log::info!("🔄 Processing logout request from UI");

    let auth_manager = get_auth_manager();
    let disconnect_result = cmd_quick_disconnect().await;

    match auth_manager.logout().await {
        Ok(()) => {
            log::info!("✅ User logged out successfully");

            match disconnect_result {
                Ok(status) => {
                    log::info!("✅ VPN disconnected successfully");
                    log::info!(
                        "📊 VPN status: running={}, connected={}",
                        status.running,
                        status.connected
                    );
                    Ok(LogoutResult {
                        success: true,
                        vpn_disconnected: true,
                        message: "Logout completed successfully".to_string(),
                    })
                }
                Err(e) => {
                    log::warn!("⚠️ VPN disconnect failed: {}, but logout completed", e);
                    Ok(LogoutResult {
                        success: true,
                        vpn_disconnected: false,
                        message: format!("Logout completed but VPN disconnect failed: {}", e),
                    })
                }
            }
        }
        Err(e) => {
            log::error!("❌ Logout failed: {}", e);
            Err(format!("Logout failed: {}", e))
        }
    }
}

#[tauri::command]
pub async fn get_available_locations() -> Result<Vec<(String, String)>, String> {
    let auth_manager = get_auth_manager();
    auth_manager.get_available_locations().await.map_err(|e| {
        log::error!("Failed to get available locations: {}", e);
        e.to_string()
    })
}

#[tauri::command]
pub async fn connect_to_location(location: String, mode: String) -> Result<VisheraStatus, String> {
    validate_location(&location)?;

    let auth_manager = get_auth_manager();

    // Проверяем сессию с обновлением данных
    let _session = auth_manager
        .validate_session_with_refresh()
        .await
        .map_err(|e| {
            log::error!("Session validation failed: {}", e);
            e.to_string()
        })?;

    let routing_mode = match mode.as_str() {
        "global" => RoutingMode::Global,
        "custom ru" => RoutingMode::CustomRu,
        "custom" => RoutingMode::Custom,
        _ => return Err("Invalid routing mode".to_string()),
    };

    let server_uri = auth_manager
        .check_location_access(&location)
        .await
        .map_err(|e| {
            log::error!("Location access check failed: {}", e);
            e.to_string()
        })?;

    validate_vless_uri(&server_uri)?;

    let manager = get_vishera_manager();
    match VisheraConfig::from_vless_uri(&server_uri).await {
        Ok(config) => {
            let manager_guard = manager.lock().await;
            manager_guard
                .start(config, routing_mode)
                .await
                .map_err(|e| {
                    log::error!("Failed to start connection: {}", e);
                    e.to_string()
                })
        }
        Err(e) => {
            log::error!("Failed to parse VLESS URI: {}", e);
            Err(e.to_string())
        }
    }
}

#[tauri::command]
pub async fn auto_dns_configure() -> Result<DnsScanResult, String> {
    auto_conf_dns_fn().await.map_err(|e| {
        log::error!("DNS auto-configuration failed: {}", e);
        e.to_string()
    })
}

#[tauri::command]
pub async fn generate_dns_config() -> Result<serde_json::Value, String> {
    generate_optimized_dns_config().await.map_err(|e| {
        log::error!("DNS configuration generation failed: {}", e);
        e.to_string()
    })
}

#[tauri::command]
pub async fn ping_server_endpoint(server: String, port: u16) -> Result<Option<u64>, String> {
    validate_domain(&server)?;

    if port == 0 {
        return Err("Invalid port number".to_string());
    }

    Ok(ping_server(&server, port).await)
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct HealthCheckResult {
    pub healthy: bool,
    pub vpn_running: bool,
    pub vpn_connected: bool,
    pub authenticated: bool,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[tauri::command]
pub async fn health_check() -> Result<HealthCheckResult, String> {
    let status = get_status_fn().await;
    let auth_manager = get_auth_manager();
    let session = auth_manager.get_current_session().await;

    Ok(HealthCheckResult {
        healthy: true,
        vpn_running: status.running,
        vpn_connected: status.connected,
        authenticated: session.is_some(),
        timestamp: chrono::Utc::now(),
    })
}

#[tauri::command]
pub async fn generate_advanced_rule_config(
    process_names: Vec<String>,
    custom_process_names: Vec<String>,
    domains: Vec<String>,
    ip_cidrs: Vec<String>,
) -> Result<bool, String> {
    if process_names.len() + custom_process_names.len() + domains.len() + ip_cidrs.len() > 1000 {
        return Err("Too many rules configured".to_string());
    }

    for domain in &domains {
        validate_domain(domain)?;
    }

    for cidr in &ip_cidrs {
        validate_cidr(cidr)?;
    }

    let request = CustomRuleRequest {
        process_names,
        custom_process_names,
        domains,
        ip_cidrs,
    };

    generate_custom_rule_config(request).map_err(|e| {
        log::error!("Custom rule generation failed: {}", e);
        e.to_string()
    })?;
    Ok(true)
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SubscriptionInfo {
    pub user_id: String,
    pub subscription_start: chrono::NaiveDate,
    pub subscription_end: chrono::NaiveDate,
    pub days_remaining: i64,
    pub is_active: bool,
    pub total_duration: i64,
    pub today: chrono::NaiveDate,
}

#[tauri::command]
pub async fn get_subscription_info() -> Result<SubscriptionInfo, String> {
    let auth_manager = get_auth_manager();
    let session = auth_manager.validate_session().await.map_err(|e| {
        log::error!("Session validation failed: {}", e);
        e.to_string()
    })?;

    let (today, valid_until, days_left) =
        auth_manager.get_subscription_info().await.map_err(|e| {
            log::error!("Failed to get subscription info: {}", e);
            e.to_string()
        })?;

    let subscription_start = session
        .subscription_start
        .unwrap_or(session.authenticated_at.naive_utc().date());

    Ok(SubscriptionInfo {
        user_id: session.user_id,
        subscription_start,
        subscription_end: valid_until,
        days_remaining: days_left,
        is_active: days_left > 0,
        total_duration: (valid_until - subscription_start).num_days(),
        today,
    })
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SubscriptionStatus {
    pub is_active: bool,
    pub days_remaining: i64,
    pub valid_until: chrono::NaiveDate,
    pub today: chrono::NaiveDate,
}

#[tauri::command]
pub async fn check_subscription_status() -> Result<SubscriptionStatus, String> {
    let auth_manager = get_auth_manager();
    let (today, valid_until, days_left) =
        auth_manager.get_subscription_info().await.map_err(|e| {
            log::error!("Failed to get subscription status: {}", e);
            e.to_string()
        })?;

    Ok(SubscriptionStatus {
        is_active: days_left > 0,
        days_remaining: days_left,
        valid_until,
        today,
    })
}

#[tauri::command]
pub async fn force_subscription_check() -> Result<bool, String> {
    let auth_manager = get_auth_manager();

    match auth_manager.check_subscription_status().await {
        Ok(_) => Ok(true),
        Err(VisheraError::SubscriptionExpired) => {
            log::warn!("Subscription check: subscription expired");
            Err("Subscription expired".to_string())
        }
        Err(e) => {
            log::error!("Subscription check failed: {}", e);
            Err(e.to_string())
        }
    }
}
