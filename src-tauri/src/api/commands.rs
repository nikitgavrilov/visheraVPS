// src/api/commands.rs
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
use std::collections::HashMap;

// --- Helper Wrappers ---
async fn cmd_quick_connect(uri: String, mode: RoutingMode) -> Result<VisheraStatus, VisheraError> {
    crate::quick_connect(&uri, mode).await
}
async fn cmd_quick_disconnect() -> Result<VisheraStatus, VisheraError> {
    crate::quick_disconnect().await
}

// --- Validators ---
fn validate_vless_uri(uri: &str) -> Result<(), String> {
    if !uri.starts_with("vless://") {
        return Err("Invalid protocol".into());
    }
    if uri.len() > 10000 {
        return Err("URI too long".into());
    }
    Ok(())
}
fn validate_user_key(user_key: &str) -> Result<(), String> {
    if user_key.is_empty() {
        return Err("Empty key".into());
    }
    if user_key.len() > 256 {
        return Err("Key too long".into());
    }
    Ok(())
}
fn validate_domain(domain: &str) -> Result<(), String> {
    if domain.is_empty() {
        return Err("Empty domain".into());
    }
    if domain.len() > 253 {
        return Err("Domain too long".into());
    }
    Ok(())
}
fn validate_location(location: &str) -> Result<(), String> {
    if location.is_empty() {
        return Err("Empty location".into());
    }
    Ok(())
}
#[allow(dead_code)]
fn validate_cidr(cidr: &str) -> Result<(), String> {
    if !cidr.contains('/') {
        return Err("Invalid CIDR".into());
    }
    Ok(())
}

// --- Commands ---

#[tauri::command]
pub async fn connect(uri: String, mode: String) -> Result<VisheraStatus, String> {
    log::info!("➡️ [CMD] connect invoked (Legacy). Mode: {}", mode);
    validate_vless_uri(&uri)?;
    let routing_mode = match mode.as_str() {
        "global" => RoutingMode::Global,
        "custom ru" => RoutingMode::CustomRu,
        "custom" => RoutingMode::Custom,
        _ => return Err("Invalid routing mode".to_string()),
    };

    cmd_quick_connect(uri, routing_mode).await.map_err(|e| {
        log::error!("❌ [CMD] Connect failed: {}", e);
        e.to_string()
    })
}

#[tauri::command]
pub async fn disconnect() -> Result<VisheraStatus, String> {
    log::info!("➡️ [CMD] disconnect invoked");
    cmd_quick_disconnect().await.map_err(|e| {
        log::error!("❌ [CMD] Disconnect failed: {}", e);
        e.to_string()
    })
}

#[tauri::command]
pub async fn get_app_status() -> Result<VisheraStatus, String> {
    Ok(get_status_fn().await)
}

#[tauri::command]
pub async fn authenticate_user(user_key: String) -> Result<UserSession, String> {
    log::info!("🚀 [CMD START] authenticate_user.");

    if let Err(e) = validate_user_key(&user_key) {
        return Err(e);
    }

    let auth_manager = get_auth_manager();
    match auth_manager.authenticate(&user_key).await {
        Ok(session) => {
            log::info!("✅ [CMD SUCCESS] Auth OK: {}", session.user_id);
            if let Ok(json_dump) = serde_json::to_string(&session) {
                log::debug!("📦 [PAYLOAD]: {}", json_dump);
            }
            Ok(session)
        }
        Err(e) => {
            log::error!("❌ [CMD ERROR]: {}", e);
            Err(e.to_string())
        }
    }
}

#[tauri::command]
pub async fn get_user_session() -> Result<Option<UserSession>, String> {
    log::info!("➡️ [CMD] get_user_session");
    let auth_manager = get_auth_manager();
    match auth_manager.validate_session_with_refresh().await {
        Ok(session) => Ok(Some(session)),
        Err(_) => Ok(None),
    }
}

#[tauri::command]
pub async fn validate_session() -> Result<UserSession, String> {
    get_auth_manager()
        .validate_session_with_refresh()
        .await
        .map_err(|e| e.to_string())
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct LogoutResult {
    pub success: bool,
    pub vpn_disconnected: bool,
    pub message: String,
}

#[tauri::command]
pub async fn logout_user() -> Result<LogoutResult, String> {
    log::info!("➡️ [CMD] logout_user");
    let auth = get_auth_manager();
    let dis = cmd_quick_disconnect().await;
    auth.logout().await.map_err(|e| e.to_string())?;
    Ok(LogoutResult {
        success: true,
        vpn_disconnected: dis.is_ok(),
        message: "OK".into(),
    })
}

#[tauri::command]
pub async fn get_available_locations() -> Result<Vec<(String, String)>, String> {
    get_auth_manager()
        .get_available_locations()
        .await
        .map_err(|e| e.to_string())
}

// --- SMART CONNECT LOGIC ---
fn are_servers_equal(
    old_servers: &HashMap<String, String>,
    new_servers: &HashMap<String, String>,
) -> bool {
    if old_servers.len() != new_servers.len() {
        return false;
    }
    for (key, val) in old_servers {
        match new_servers.get(key) {
            Some(new_val) => {
                if val != new_val {
                    return false;
                }
            }
            None => return false,
        }
    }
    true
}

#[tauri::command]
pub async fn connect_to_location(location: String, mode: String) -> Result<VisheraStatus, String> {
    log::info!("➡️ [CMD] connect_to_location: {} ({})", location, mode);

    if let Err(e) = validate_location(&location) {
        return Err(e);
    }

    let auth = get_auth_manager();

    // 1. Запоминаем текущую (старую) сессию ПЕРЕД обновлением
    let old_session_opt = auth.get_current_session().await;

    // 2. Получаем СВЕЖУЮ сессию с сервера
    let fresh_session = auth
        .validate_session_with_refresh()
        .await
        .map_err(|e| e.to_string())?;

    let routing_mode = match mode.as_str() {
        "global" => RoutingMode::Global,
        "custom ru" => RoutingMode::CustomRu,
        "custom" => RoutingMode::Custom,
        _ => return Err("Invalid routing mode".to_string()),
    };

    let manager = get_vishera_manager();
    let manager_guard = manager.lock().await;

    // 3. Проверяем статус процесса
    let status = manager_guard.status().await;

    if status.running && status.connected {
        // Проверяем, изменились ли конфиги серверов
        let need_restart = if let Some(old_s) = old_session_opt {
            !are_servers_equal(&old_s.servers, &fresh_session.servers)
        } else {
            true // Если старой сессии нет, а процесс есть (странно), лучше перезагрузить
        };

        if !need_restart {
            log::info!(
                "🔄 Config match. Attempting API Hot-Swap to '{}'...",
                location
            );
            match manager_guard.switch_server(&location).await {
                Ok(_) => {
                    log::info!("✨ Hot-swap successful!");
                    return Ok(status);
                }
                Err(e) => {
                    log::warn!("⚠️ Hot-swap failed: {}. Fallback to restart.", e);
                }
            }
        } else {
            log::info!("♻️ Server configuration changed in DB. Forcing restart to apply new keys.");
        }
    }

    // 4. Полный старт (или рестарт при изменении конфига)
    log::info!("🚀 Generating FRESH config and starting core...");

    let config = VisheraConfig::from_user_session(&fresh_session, &location)
        .await
        .map_err(|e| e.to_string())?;

    manager_guard
        .start(config, routing_mode)
        .await
        .map_err(|e| {
            log::error!("Core failed: {}", e);
            e.to_string()
        })
}

#[tauri::command]
pub async fn auto_dns_configure() -> Result<DnsScanResult, String> {
    auto_conf_dns_fn().await.map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn generate_dns_config() -> Result<serde_json::Value, String> {
    generate_optimized_dns_config()
        .await
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn ping_server_endpoint(server: String, port: u16) -> Result<Option<u64>, String> {
    validate_domain(&server)?;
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
    let sess = get_auth_manager().get_current_session().await;
    Ok(HealthCheckResult {
        healthy: true,
        vpn_running: status.running,
        vpn_connected: status.connected,
        authenticated: sess.is_some(),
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
        return Err("Too many rules".to_string());
    }
    for d in &domains {
        validate_domain(d)?;
    }
    for c in &ip_cidrs {
        validate_cidr(c)?;
    }

    let request = CustomRuleRequest {
        process_names,
        custom_process_names,
        domains,
        ip_cidrs,
    };
    generate_custom_rule_config(request).map_err(|e| e.to_string())?;
    Ok(true)
}

// --- UI HELPERS ---

#[derive(Debug, Clone, serde::Serialize)]
pub struct SubscriptionInfo {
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

#[tauri::command]
pub async fn get_subscription_info() -> Result<SubscriptionInfo, String> {
    match get_auth_manager().get_detailed_subscription_info().await {
        Ok(info) => Ok(SubscriptionInfo {
            user_id: info.user_id,
            subscription_start: info.subscription_start,
            subscription_end: info.subscription_end,
            days_remaining: info.days_remaining,
            is_active: info.is_active,
            total_duration: info.total_duration,
            today: info.today,
        }),
        Err(e) => Err(e.to_string()),
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SubscriptionStatus {
    pub is_active: bool,
    pub days_remaining: i64,
    pub valid_until: String,
    pub today: String,
}

#[tauri::command]
pub async fn check_subscription_status() -> Result<SubscriptionStatus, String> {
    match get_auth_manager().get_subscription_info().await {
        Ok((today_str, valid_until_str, days)) => Ok(SubscriptionStatus {
            is_active: days > 0,
            days_remaining: days,
            valid_until: valid_until_str,
            today: today_str,
        }),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub async fn force_subscription_check() -> Result<bool, String> {
    let auth = get_auth_manager();
    match auth.check_subscription_status().await {
        Ok(_) => Ok(true),
        Err(VisheraError::SubscriptionExpired) => Err("Subscription expired".to_string()),
        Err(e) => Err(e.to_string()),
    }
}

// --- ELEVATION CHECK ---

#[tauri::command]
pub async fn is_process_elevated() -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::mem;
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::Security::{
            GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
        };
        use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

        unsafe {
            let mut token = HANDLE::default();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_ok() {
                let mut elevation = TOKEN_ELEVATION::default();
                let mut size = 0;
                if GetTokenInformation(
                    token,
                    TokenElevation,
                    Some(&mut elevation as *mut _ as *mut _),
                    mem::size_of::<TOKEN_ELEVATION>() as u32,
                    &mut size,
                )
                .is_ok()
                {
                    return elevation.TokenIsElevated != 0;
                }
            }
        }
        false
    }

    #[cfg(not(target_os = "windows"))]
    {
        use nix::unistd::Uid;
        Uid::effective().is_root()
    }
}
