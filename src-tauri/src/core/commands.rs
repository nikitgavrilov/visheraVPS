use crate::{
    auto_configure_dns, generate_custom_rule_config, generate_optimized_dns_config,
    get_auth_manager, get_status, get_vishera_manager, ping_server, quick_connect,
    quick_disconnect, CustomRuleRequest, DnsScanResult, RoutingMode, UserSession, VisheraConfig,
    VisheraStatus,
};
use serde_json;

#[tauri::command]
pub async fn connect(uri: String, mode: String) -> Result<VisheraStatus, String> {
    // Валидация URI
    if !uri.starts_with("vless://") {
        return Err("Invalid protocol. Only vless:// is supported".to_string());
    }

    // Валидация длины URI
    if uri.len() > 10000 {
        return Err("URI too long".to_string());
    }

    // Проверка на потенциально опасные символы
    if uri.contains('\0') || uri.contains("..") {
        return Err("Invalid characters in URI".to_string());
    }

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
    // Валидация user_key
    if user_key.is_empty() {
        return Err("User key cannot be empty".to_string());
    }

    if user_key.len() > 256 {
        return Err("User key too long".to_string());
    }

    // Проверка на потенциально опасные символы
    if user_key.contains('\0')
        || user_key.contains("..")
        || user_key.contains('/')
        || user_key.contains('\\')
    {
        return Err("Invalid characters in user key".to_string());
    }

    let auth_manager = get_auth_manager();
    auth_manager
        .authenticate(&user_key)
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
    // Валидация location
    if location.is_empty() {
        return Err("Location cannot be empty".to_string());
    }

    if location.len() > 100 {
        return Err("Location name too long".to_string());
    }

    // Проверка на потенциально опасные символы
    if location.contains('\0')
        || location.contains("..")
        || location.contains('/')
        || location.contains('\\')
    {
        return Err("Invalid characters in location".to_string());
    }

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
    // Валидация server
    if server.is_empty() {
        return Err("Server cannot be empty".to_string());
    }

    if server.len() > 253 {
        // Максимальная длина доменного имени
        return Err("Server name too long".to_string());
    }

    // Проверка на потенциально опасные символы
    if server.contains('\0') || server.contains("..") {
        return Err("Invalid characters in server name".to_string());
    }

    // Валидация порта - исправлено бесполезное сравнение
    // Поскольку port имеет тип u16, он не может быть больше 65535
    if port == 0 {
        return Err("Invalid port number".to_string());
    }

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
    // Валидация входных данных
    if process_names.len() + custom_process_names.len() + domains.len() + ip_cidrs.len() > 1000 {
        return Err("Too many rules configured".to_string());
    }

    // Валидация доменов
    for domain in &domains {
        if domain.len() > 253 {
            return Err(format!("Domain too long: {}", domain));
        }

        if domain.contains('\0') || domain.contains("..") {
            return Err(format!("Invalid characters in domain: {}", domain));
        }
    }

    // Валидация IP CIDR
    for cidr in &ip_cidrs {
        if cidr.len() > 50 {
            return Err(format!("CIDR too long: {}", cidr));
        }

        if !cidr.contains('/') {
            return Err(format!("Invalid CIDR format: {}", cidr));
        }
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
