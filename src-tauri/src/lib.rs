// src-tauri/src/lib.rs
use vishera_backend::init_vishera_backend;

// Обновляем имена команд в соответствии с исправлениями
#[tauri::command]
async fn connect(uri: String, mode: String) -> Result<vishera_backend::VisheraStatus, String> {
    let routing_mode = match mode.as_str() {
        "global" => vishera_backend::RoutingMode::Global,
        "rule" => vishera_backend::RoutingMode::Rule,
        "custom" => vishera_backend::RoutingMode::Custom,
        _ => return Err("Invalid routing mode".to_string()),
    };

    vishera_backend::quick_connect(&uri, routing_mode)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn disconnect() -> Result<vishera_backend::VisheraStatus, String> {
    vishera_backend::quick_disconnect()
        .await
        .map_err(|e| e.to_string())
}

// Используем обновленное имя команды
#[tauri::command]
async fn get_app_status() -> Result<vishera_backend::VisheraStatus, String> {
    Ok(vishera_backend::get_status().await)
}

#[tauri::command]
async fn authenticate_user(user_key: String) -> Result<vishera_backend::UserSession, String> {
    let auth_manager = vishera_backend::get_auth_manager();
    auth_manager
        .authenticate_for_cli(&user_key)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_user_session() -> Result<Option<vishera_backend::UserSession>, String> {
    let auth_manager = vishera_backend::get_auth_manager();
    Ok(auth_manager.get_current_session().await)
}

#[tauri::command]
async fn validate_session() -> Result<vishera_backend::UserSession, String> {
    let auth_manager = vishera_backend::get_auth_manager();
    auth_manager
        .validate_session()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn logout_user() -> Result<bool, String> {
    log::info!("🔄 Processing logout request from UI");

    let auth_manager = vishera_backend::get_auth_manager();

    // Сначала выходим из системы
    match auth_manager.logout().await {
        Ok(()) => {
            log::info!("✅ User logged out successfully");

            // Затем отключаем VPN соединение
            match vishera_backend::quick_disconnect().await {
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
                    // Все равно возвращаем успех, так как выход из системы выполнен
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
async fn get_available_locations() -> Result<Vec<(String, String)>, String> {
    let auth_manager = vishera_backend::get_auth_manager();
    auth_manager
        .get_available_locations()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn connect_to_location(
    location: String,
    mode: String,
) -> Result<vishera_backend::VisheraStatus, String> {
    let auth_manager = vishera_backend::get_auth_manager();
    let routing_mode = match mode.as_str() {
        "global" => vishera_backend::RoutingMode::Global,
        "rule" => vishera_backend::RoutingMode::Rule,
        "custom" => vishera_backend::RoutingMode::Custom,
        _ => return Err("Invalid routing mode".to_string()),
    };

    let server_uri = auth_manager
        .check_location_access(&location)
        .await
        .map_err(|e| e.to_string())?;

    let manager = vishera_backend::get_vishera_manager();
    match vishera_backend::VisheraConfig::from_vless_uri(&server_uri).await {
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

// Используем обновленные имена DNS команд
#[tauri::command]
async fn test_dns() -> Result<vishera_backend::DnsTestResults, String> {
    vishera_backend::test_dns_servers()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn auto_dns_configure() -> Result<vishera_backend::DnsScanResult, String> {
    vishera_backend::auto_configure_dns()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn ping_server_endpoint(server: String, port: u16) -> Result<Option<u64>, String> {
    Ok(vishera_backend::ping_server(&server, port).await)
}

#[tauri::command]
async fn health_check() -> Result<bool, String> {
    Ok(true)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|_app| {
            // Добавляем подчеркивание к неиспользуемой переменной
            tauri::async_runtime::block_on(async {
                if let Err(e) = init_vishera_backend().await {
                    eprintln!("Failed to initialize backend: {}", e);
                } else {
                    println!("✅ Backend initialized successfully");
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            connect,
            disconnect,
            get_app_status, // Обновленное имя
            authenticate_user,
            get_user_session,
            validate_session,
            logout_user,
            get_available_locations,
            connect_to_location,
            test_dns,             // Обновленное имя
            auto_dns_configure,   // Обновленное имя
            ping_server_endpoint, // Обновленное имя
            health_check
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
