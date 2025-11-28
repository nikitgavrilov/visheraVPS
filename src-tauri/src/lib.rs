// src/lib.rs
pub mod api;
pub mod core;
pub mod error;
pub mod services;
pub mod state;
pub mod utils;

// Re-exports for external usage
pub use api::commands::*;
pub use core::auth::AuthManager;
pub use core::config::{RoutingMode, VisheraConfig};
pub use core::manager::{VisheraManager, VisheraStatus};
pub use core::process::SingBoxProcess;
pub use core::session::SessionManager;
pub use error::VisheraError;
pub use services::db::DatabaseManager;
pub use services::dns::{DnsScanResult, DnsTester};
pub use services::net::{measure_latency as ping_server, measure_latency_batch};
pub use state::{
    get_auth_manager, get_database_manager, get_vishera_manager, is_backend_initialized,
};
pub use utils::constants::{CONFIGS_DIR, INET4_ADDRESS, TUN_INTERFACE, TUN_MTU};
pub use utils::ip::{
    cidr_to_ip_net, expand_cidr_to_ips, get_private_cidrs, is_ip_in_cidr, is_private_ip,
};

use serde::Deserialize;
use serde_json::json;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

// IMPORTS FOR TRAY AND WINDOW EVENTS
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    Manager, WindowEvent,
};

// --- Structures ---

#[derive(Debug, serde::Deserialize)]
pub struct CustomRuleRequest {
    pub process_names: Vec<String>,
    pub custom_process_names: Vec<String>,
    pub domains: Vec<String>,
    pub ip_cidrs: Vec<String>,
}

// Wrapper for reading the JSON file structure
#[derive(Debug, Deserialize)]
struct ProcessRoutingRoot {
    rules: Vec<ProcessRoutingItem>,
}

// Full mapping of the item in process_routing.json
#[derive(Debug, Deserialize)]
struct ProcessRoutingItem {
    name: String,

    #[serde(default)]
    process_names: Vec<String>,

    #[serde(default)]
    domains: Vec<String>,

    #[serde(default)]
    domain_suffixes: Vec<String>,

    #[serde(default)]
    domain_keywords: Vec<String>,

    #[serde(default)]
    ip_cidrs: Vec<String>,
}

// --- Helpers ---

pub fn get_app_data_dir() -> Result<PathBuf, VisheraError> {
    dirs::data_dir().map(|d| d.join("Vishera")).ok_or_else(|| {
        VisheraError::IoError(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "User data dir not found",
        ))
    })
}

pub fn get_configs_dir() -> Result<PathBuf, VisheraError> {
    let dir = get_app_data_dir()?.join("configs");
    if !dir.exists() {
        fs::create_dir_all(&dir)?;
    }
    Ok(dir)
}

pub fn get_app_data_file(filename: &str) -> Result<PathBuf, VisheraError> {
    let dir = get_app_data_dir()?;
    if !dir.exists() {
        fs::create_dir_all(&dir)?;
    }
    Ok(dir.join(filename))
}

fn find_source_asset(filename: &str) -> Option<PathBuf> {
    // 1. Dev environment (current dir)
    if let Ok(cwd) = std::env::current_dir() {
        let dev_path = cwd.join("configs").join(filename);
        if dev_path.exists() {
            return Some(dev_path);
        }
    }
    // 2. Prod environment (near exe)
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let prod_path = parent.join("configs").join(filename);
            if prod_path.exists() {
                return Some(prod_path);
            }
            // Fallback for some installer structures
            let prod_path_up = parent.join("../configs").join(filename);
            if prod_path_up.exists() {
                return Some(prod_path_up);
            }
        }
    }
    None
}

/// Ensures configs exist in AppData so they can be read uniformly
fn ensure_static_configs() -> Result<(), VisheraError> {
    let target_dir = get_configs_dir()?;
    let files_to_sync = vec!["process_routing.json", "custom_routing_ru.json"];

    for filename in files_to_sync {
        let target_path = target_dir.join(filename);
        // Copy if missing or in debug mode (to apply dev updates)
        if !target_path.exists() || cfg!(debug_assertions) {
            if let Some(source_path) = find_source_asset(filename) {
                log::info!("⚙️ Syncing config '{}' to AppData...", filename);
                if let Err(e) = fs::copy(&source_path, &target_path) {
                    log::error!("Failed to copy config {}: {}", filename, e);
                }
            } else {
                log::warn!(
                    "⚠️ Source config '{}' not found via relative paths.",
                    filename
                );
            }
        }
    }
    Ok(())
}

pub async fn init_vishera_backend() -> Result<(), VisheraError> {
    let app_dir = get_app_data_dir()?;

    // 1. Prepare configs in AppData
    if let Err(e) = ensure_static_configs() {
        log::error!("Config sync failed: {}", e);
    }

    // 2. Find Sing-Box binary
    let singbox_filename = if cfg!(windows) {
        "sing-box.exe"
    } else {
        "sing-box"
    };
    let paths_to_check = vec![
        std::env::current_dir()
            .unwrap_or_default()
            .join("resources")
            .join(singbox_filename),
        app_dir.join("sing-box").join(singbox_filename),
        std::env::current_exe()
            .unwrap_or_default()
            .parent()
            .unwrap_or(&std::path::PathBuf::from("."))
            .join("resources")
            .join(singbox_filename),
        std::env::current_exe()
            .unwrap_or_default()
            .parent()
            .unwrap_or(&std::path::PathBuf::from("."))
            .join(singbox_filename),
    ];

    let mut singbox_path = paths_to_check[1].clone();
    let mut found = false;
    for path in paths_to_check {
        if path.exists() {
            singbox_path = path;
            found = true;
            break;
        }
    }
    if !found {
        log::warn!(
            "⚠️ Sing-box binary not found, trying fallback: {:?}",
            singbox_path
        );
    }

    // 3. Init State Managers

    // --- ВАЖНОЕ ИЗМЕНЕНИЕ: Работаем через Московский API шлюз ---
    let api_url = "https://visheramoscowdb.com";
    let db_manager = Arc::new(DatabaseManager::new(api_url).await?);
    // ------------------------------------------------------------

    let auth_manager = Arc::new(AuthManager::new(db_manager.clone()));
    let vishera_manager = Arc::new(Mutex::new(VisheraManager::new(singbox_path)));

    state::init_states(vishera_manager, auth_manager, db_manager);
    log::info!("Backend initialized successfully (API Mode)");
    Ok(())
}

// --- API Logic Wrappers ---

pub async fn auto_configure_dns() -> Result<DnsScanResult, VisheraError> {
    let tester = services::dns::DnsTester::new();
    tester.auto_configure_dns().await
}

pub async fn generate_optimized_dns_config() -> Result<serde_json::Value, VisheraError> {
    let tester = services::dns::DnsTester::new();
    let scan_result = tester.auto_configure_dns().await?;
    Ok(tester.generate_singbox_dns_config(&scan_result))
}

/// Core logic to generate custom_routing.json
pub fn generate_custom_rule_config(req: CustomRuleRequest) -> Result<(), VisheraError> {
    // All operations are done inside AppData/Vishera/configs
    let configs_dir = get_configs_dir()?;
    let target_path = configs_dir.join("custom_routing.json");

    // Accumulators for matching items
    let mut matched_process_names = Vec::new();
    let mut matched_domains = Vec::new();
    let mut matched_suffixes = Vec::new();
    let mut matched_keywords = Vec::new();
    let mut matched_ip_cidrs = Vec::new();

    // 1. Load predefined process DB
    let process_db_path = configs_dir.join("process_routing.json");
    let mut process_db: Vec<ProcessRoutingItem> = Vec::new();

    if process_db_path.exists() {
        match fs::read_to_string(&process_db_path) {
            Ok(content) => {
                // Trying to parse { "rules": [...] }
                match serde_json::from_str::<ProcessRoutingRoot>(&content) {
                    Ok(root) => {
                        process_db = root.rules;
                        log::info!("📚 Loaded DB: {} defined services", process_db.len());
                    }
                    Err(e) => {
                        log::error!("❌ JSON Parse error: {}", e);
                    }
                }
            }
            Err(e) => log::error!("❌ IO Read Error: {}", e),
        }
    } else {
        log::warn!(
            "⚠️ process_routing.json NOT FOUND in AppData/configs. Only manual rules will apply."
        );
    }

    // 2. Match User Selections (Case Insensitive)
    if !req.process_names.is_empty() {
        for requested_app in &req.process_names {
            let search = requested_app.trim().to_lowercase();

            if let Some(item) = process_db.iter().find(|i| i.name.to_lowercase() == search) {
                // Append all fields from DB
                if !item.process_names.is_empty() {
                    matched_process_names.extend(item.process_names.clone());
                }
                if !item.domains.is_empty() {
                    matched_domains.extend(item.domains.clone());
                }
                if !item.domain_suffixes.is_empty() {
                    matched_suffixes.extend(item.domain_suffixes.clone());
                }
                if !item.domain_keywords.is_empty() {
                    matched_keywords.extend(item.domain_keywords.clone());
                }
                if !item.ip_cidrs.is_empty() {
                    matched_ip_cidrs.extend(item.ip_cidrs.clone());
                }

                log::info!(
                    "✅ Matched '{}' (Processes: {}, Suffixes: {})",
                    item.name,
                    item.process_names.len(),
                    item.domain_suffixes.len()
                );
            } else {
                log::warn!(
                    "⚠️ GUI requested app '{}', but no rule found in DB.",
                    requested_app
                );
            }
        }
    }

    // 3. Merge Manual Custom Inputs
    if !req.custom_process_names.is_empty() {
        matched_process_names.extend(req.custom_process_names);
    }
    if !req.domains.is_empty() {
        matched_domains.extend(req.domains);
    }
    if !req.ip_cidrs.is_empty() {
        matched_ip_cidrs.extend(req.ip_cidrs);
    }

    // --- Deduplication & Cleanup ---
    matched_process_names.sort();
    matched_process_names.dedup();
    matched_domains.sort();
    matched_domains.dedup();
    matched_suffixes.sort();
    matched_suffixes.dedup();
    matched_keywords.sort();
    matched_keywords.dedup();
    matched_ip_cidrs.sort();
    matched_ip_cidrs.dedup();

    // --- LOGIC: DETECT YOUTUBE ---
    // Нам нужно знать, выбран ли YouTube (через GUI или вручную),
    // чтобы применить стабилизатор протокола (QUIC Block).
    // Сами домены googlevideo.com подтянутся автоматически из process_routing.json.
    let youtube_detected = matched_domains.iter().any(|d| d.contains("youtube"))
        || matched_keywords.iter().any(|k| k.contains("youtube"));

    // 4. Build Rules Vector (Sing-box format)
    let mut rules = Vec::new();

    // --- IMPROVEMENT 1: SYSTEM & LAN SAFETY GUARD (Всегда первое) ---
    // Защищаем доступ к локалке (192.168.x.x) и системным службам Windows
    // от случайного попадания в прокси.
    rules.push(json!({
        "type": "logical",
        "mode": "or",
        "rules": [
             { "ip_is_private": true },
             { "process_name": ["svchost.exe", "System", "ntoskrnl.exe", "lsass.exe", "wininit.exe", "services.exe", "csrss.exe", "explorer.exe"] }
        ],
        "outbound": "direct"
    }));

    // --- IMPROVEMENT 2: YOUTUBE STABILIZER (Block QUIC) ---
    // Если Ютуб обнаружен, блокируем протокол QUIC (UDP/443).
    // Это заставляет браузер использовать TCP (HTTP/2), который работает
    // гораздо стабильнее через VLESS/Reality без буферизации.
    if youtube_detected {
        log::info!("🛡️ YouTube Stability: Blocking UDP/443 (QUIC) to force TCP playback");
        rules.push(json!({
            "protocol": "udp",
            "port": 443,
            // Применяем блокировку только к доменам гугла, чтобы не сломать другие UDP сервисы
            "domain_suffix": [".youtube.com", ".googlevideo.com", ".ggpht.com"],
            "domain_keyword": ["youtube", "googlevideo"],
            "outbound": "block"
        }));
    }

    // Standard User Rules (Все, что набрано в GUI или подтянуто из process_routing.json)
    if !matched_process_names.is_empty() {
        rules.push(json!({ "process_name": matched_process_names, "outbound": "proxy" }));
    }
    if !matched_domains.is_empty() {
        rules.push(json!({ "domain": matched_domains, "outbound": "proxy" }));
    }
    if !matched_suffixes.is_empty() {
        rules.push(json!({ "domain_suffix": matched_suffixes, "outbound": "proxy" }));
    }
    if !matched_keywords.is_empty() {
        rules.push(json!({ "domain_keyword": matched_keywords, "outbound": "proxy" }));
    }
    if !matched_ip_cidrs.is_empty() {
        rules.push(json!({ "ip_cidr": matched_ip_cidrs, "outbound": "proxy" }));
    }

    // --- IMPROVEMENT 3: UDP/VoIP/Game Helper ---
    // Если есть правила (значит пользователь что-то настраивает),
    // открываем STUN/TURN порты для работы звонков (Discord/TG) и игр.
    // Это правило сработает, только если процесс не был System/svchost (см. Guard выше).
    if !rules.is_empty() {
        log::info!("🎮 Adding UDP/STUN helper rules for Voice and Games compatibility");
        rules.push(json!({
            "protocol": "udp",
            "port": [3478, 3479, 3480, 5349, 5350, 49152, 65535],
            "outbound": "proxy"
        }));
    }

    // 5. Write Final JSON
    let output_json = json!({
        "route_rules": rules,
        "final_outbound": "direct"
    });

    if let Err(e) = fs::write(&target_path, serde_json::to_string_pretty(&output_json)?) {
        log::error!("❌ Failed to write custom_routing.json: {}", e);
        return Err(VisheraError::IoError(e));
    }

    log::info!(
        "💾 Generated config at: {:?} (Rules count: {})",
        target_path,
        rules.len()
    );
    Ok(())
}

pub fn get_dns_scan_results() -> Option<DnsScanResult> {
    None
}

pub async fn get_status() -> VisheraStatus {
    if is_backend_initialized() {
        get_vishera_manager().lock().await.status().await
    } else {
        VisheraStatus {
            running: false,
            pid: None,
            connected: false,
            interface: None,
            diagnostics: None,
            state: core::manager::ConnectionState::Disconnected,
        }
    }
}

pub async fn quick_connect(uri: &str, mode: RoutingMode) -> Result<VisheraStatus, VisheraError> {
    let manager_arc = get_vishera_manager();
    let config = VisheraConfig::from_vless_uri(uri).await?;
    let guard = manager_arc.lock().await;
    guard.start(config, mode).await
}

pub async fn quick_disconnect() -> Result<VisheraStatus, VisheraError> {
    get_vishera_manager().lock().await.stop().await
}

pub fn run() {
    // Setup Logger (default to Info if not set)
    if std::env::var("RUST_LOG").is_err() {
        std::env::set_var("RUST_LOG", "info");
    }
    env_logger::init();

    log::info!("🚀 Starting Vishera Tauri Application...");

    tauri::Builder::default()
        // --- 1. SINGLE INSTANCE LOCK ---
        // Если приложение уже запущено, этот callback сработает в ПЕРВОЙ инстанции,
        // а вторая (текущая попытка запуска) сразу закроется.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            log::info!("Second instance launched. Focusing existing window.");
            if let Some(window) = app.get_webview_window("main") {
                // Важно: сначала show(), если окно свернуто в трей или скрыто
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        // -------------------------------
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        // --- TRAY AND WINDOW EVENTS SETUP ---
        .setup(|app| {
            tauri::async_runtime::block_on(async {
                match init_vishera_backend().await {
                    Ok(_) => log::info!("✅ Vishera backend initialized and ready"),
                    Err(e) => log::error!("❌ Backend init failed: {}", e),
                }
            });

            // 1. Create Tray Menu
            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let show_i = MenuItem::with_id(app, "show", "Show", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_i, &quit_i])?;

            // 2. Build Tray
            // Note: We use the default app icon. Ensure your tauri.conf.json has icons configured.
            let _tray = TrayIconBuilder::new()
                .menu(&menu)
                .show_menu_on_left_click(false) // Right click -> Menu
                .icon(app.default_window_icon().unwrap().clone())
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "quit" => {
                        log::info!("🛑 Quit requested from Tray. Disconnecting VPN before exit...");
                        let app_handle = app.clone();

                        // Запускаем асинхронную задачу для корректного отключения
                        tauri::async_runtime::spawn(async move {
                            // 1. Попытка отключения VPN
                            match quick_disconnect().await {
                                Ok(_) => log::info!("✅ VPN disconnected successfully."),
                                Err(e) => log::warn!("⚠️ Warning during disconnect on quit: {}", e),
                            }

                            // 2. Дополнительная защита: убеждаемся, что процесс Sing-box убит
                            if is_backend_initialized() {
                                let manager = get_vishera_manager();
                                let manager_guard = manager.lock().await;
                                if let Err(e) = manager_guard.force_cleanup().await {
                                    log::error!("❌ Failed to force cleanup zombies: {}", e);
                                }
                            }

                            // 3. Теперь безопасно закрываем приложение
                            log::info!("👋 Exiting application now.");
                            app_handle.exit(0);
                        });
                    }
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        ..
                    } = event
                    {
                        // Toggle Window visibility on Left Click
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            if window.is_visible().unwrap_or(false) {
                                let _ = window.hide();
                            } else {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        // 3. Handle Window Close Event -> Hide instead of Kill
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                // Prevent the app from closing
                window.hide().unwrap();
                api.prevent_close();
            }
        })
        // ------------------------------------
        .invoke_handler(tauri::generate_handler![
            api::commands::connect,
            api::commands::disconnect,
            api::commands::get_app_status,
            api::commands::authenticate_user,
            api::commands::get_user_session,
            api::commands::validate_session,
            api::commands::logout_user,
            api::commands::get_available_locations,
            api::commands::connect_to_location,
            api::commands::auto_dns_configure,
            api::commands::generate_dns_config,
            api::commands::ping_server_endpoint,
            api::commands::health_check,
            api::commands::generate_advanced_rule_config,
            api::commands::get_subscription_info,
            api::commands::check_subscription_status,
            api::commands::force_subscription_check,
            api::commands::is_process_elevated
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
