// src-tauri/src/core/commands.rs
use crate::{
    auto_configure_dns, generate_custom_rule_config, generate_optimized_dns_config,
    get_auth_manager, get_status, get_vishera_manager, ping_server, quick_connect,
    quick_disconnect, CustomRuleRequest, DnsScanResult, RoutingMode, UserSession, VisheraConfig,
    VisheraStatus,
};
use serde_json;

#[tauri::command]
pub async fn connect(uri: String, mode: String) -> Result<VisheraStatus, String> {
    let routing_mode = match mode.as_str() {
        "global" => RoutingMode::Global,
        "rule" => RoutingMode::Rule,
        "custom" => RoutingMode::Custom,
        _ => return Err("Invalid routing mode".to_string()),
    };

    quick_connect(&uri, routing_mode)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn disconnect() -> Result<VisheraStatus, String> {
    quick_disconnect().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_app_status() -> Result<VisheraStatus, String> {
    Ok(get_status().await)
}

#[tauri::command]
pub async fn authenticate_user(user_key: String) -> Result<UserSession, String> {
    let auth_manager = get_auth_manager();
    auth_manager
        .authenticate_for_cli(&user_key)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_user_session() -> Result<Option<UserSession>, String> {
    let auth_manager = get_auth_manager();
    Ok(auth_manager.get_current_session().await)
}

#[tauri::command]
pub async fn validate_session() -> Result<UserSession, String> {
    let auth_manager = get_auth_manager();
    auth_manager
        .validate_session()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn logout_user() -> Result<bool, String> {
    log::info!("🔄 Processing logout request from UI");

    let auth_manager = get_auth_manager();

    match auth_manager.logout().await {
        Ok(()) => {
            log::info!("✅ User logged out successfully");

            match quick_disconnect().await {
                Ok(status) => {
                    log::info!("✅ VPN disconnected successfully");
                    log::info!(
                        "📊 VPN status: running={}, connected={}",
                        status.running,
                        status.connected
                    );
                    Ok(true)
                }
                Err(e) => {
                    log::warn!("⚠️ VPN disconnect failed: {}, but logout completed", e);
                    Ok(true)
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
    auth_manager
        .get_available_locations()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn connect_to_location(location: String, mode: String) -> Result<VisheraStatus, String> {
    let auth_manager = get_auth_manager();
    let routing_mode = match mode.as_str() {
        "global" => RoutingMode::Global,
        "rule" => RoutingMode::Rule,
        "custom" => RoutingMode::Custom,
        _ => return Err("Invalid routing mode".to_string()),
    };

    let server_uri = auth_manager
        .check_location_access(&location)
        .await
        .map_err(|e| e.to_string())?;

    let manager = get_vishera_manager();
    match VisheraConfig::from_vless_uri(&server_uri).await {
        Ok(config) => {
            let manager_guard = manager.lock().await;
            manager_guard
                .start(config, routing_mode)
                .await
                .map_err(|e| e.to_string())
        }
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub async fn auto_dns_configure() -> Result<DnsScanResult, String> {
    auto_configure_dns().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn generate_dns_config() -> Result<serde_json::Value, String> {
    generate_optimized_dns_config()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn ping_server_endpoint(server: String, port: u16) -> Result<Option<u64>, String> {
    Ok(ping_server(&server, port).await)
}

#[tauri::command]
pub async fn health_check() -> Result<bool, String> {
    Ok(true)
}

#[tauri::command]
pub async fn generate_advanced_rule_config(
    process_names: Vec<String>,
    custom_process_names: Vec<String>,
    domains: Vec<String>,
    ip_cidrs: Vec<String>,
) -> Result<bool, String> {
    let request = CustomRuleRequest {
        process_names,
        custom_process_names,
        domains,
        ip_cidrs,
    };

    generate_custom_rule_config(request).map_err(|e| e.to_string())?;
    Ok(true)
}
