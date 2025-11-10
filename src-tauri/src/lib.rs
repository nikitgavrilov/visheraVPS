pub mod core;

use once_cell::sync::OnceCell;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

pub use core::{
    AuthManager, CreateUserRequest, DatabaseManager, DnsConfig, DnsScanResult, DnsTester,
    ResolutionCacheStats, RoutingMode, SessionManager, UpdateUserRequest, User, UserSession,
    VisheraConfig, VisheraError, VisheraManager, VisheraStatus, INET4_ADDRESS, INET6_ADDRESS,
    TUN_INTERFACE, TUN_MTU,
};

use crate::core::commands::{
    authenticate_user, auto_dns_configure, connect, connect_to_location, disconnect,
    generate_advanced_rule_config, generate_dns_config, get_app_status, get_available_locations,
    get_user_session, health_check, logout_user, ping_server_endpoint, validate_session,
};

pub static VISHERA_MANAGER: OnceCell<Arc<Mutex<VisheraManager>>> = OnceCell::new();
pub static DATABASE_MANAGER: OnceCell<Arc<DatabaseManager>> = OnceCell::new();
pub static AUTH_MANAGER: OnceCell<Arc<AuthManager>> = OnceCell::new();
static SESSION_INITIALIZED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

#[derive(Debug, Deserialize, Serialize)]
pub struct ProcessRule {
    name: String,
    process_names: Vec<String>,
    domains: Vec<String>,
    domain_suffixes: Vec<String>,
    domain_keywords: Vec<String>,
    ip_cidrs: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ProcessRulesConfig {
    rules: Vec<ProcessRule>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CustomRuleRequest {
    pub process_names: Vec<String>,
    pub custom_process_names: Vec<String>,
    pub domains: Vec<String>,
    pub ip_cidrs: Vec<String>,
}

pub fn get_app_data_dir() -> Result<PathBuf, VisheraError> {
    #[cfg(windows)]
    {
        let local_app_data = std::env::var("LOCALAPPDATA")
            .map_err(|e| VisheraError::Other(format!("Failed to get LOCALAPPDATA: {}", e)))?;
        let app_dir = PathBuf::from(local_app_data).join("visheravps");
        std::fs::create_dir_all(&app_dir)?;
        Ok(app_dir)
    }

    #[cfg(not(windows))]
    {
        if let Some(home) = dirs::home_dir() {
            let app_dir = home.join(".visheravps");
            std::fs::create_dir_all(&app_dir)?;
            Ok(app_dir)
        } else {
            let app_dir = PathBuf::from(".visheravps");
            std::fs::create_dir_all(&app_dir)?;
            Ok(app_dir)
        }
    }
}

pub fn get_app_data_file(filename: &str) -> Result<PathBuf, VisheraError> {
    Ok(get_app_data_dir()?.join(filename))
}

pub async fn init_vishera_backend() -> Result<(), VisheraError> {
    log::info!("🚀 Initializing Vishera backend...");

    if SESSION_INITIALIZED.load(std::sync::atomic::Ordering::SeqCst) {
        log::info!("✅ Vishera backend already initialized");
        return Ok(());
    }

    // Устанавливаем переменную окружения RUST_LOG, если она не установлена
    if std::env::var("RUST_LOG").is_err() {
        std::env::set_var("RUST_LOG", "info");
    }

    log::info!("🔗 Initializing database connection...");

    let database_url =
        "mysql://vishera_user:l7SO8mzasEfAPja@146.19.247.155:3306/vishera_db".to_string();

    log::info!("Trying database URL: {}", database_url);
    let db_manager = DatabaseManager::new(&database_url).await.map_err(|e| {
        log::warn!("❌ Database connection failed: {}", e);
        e
    })?;

    let db_arc = Arc::new(db_manager);
    DATABASE_MANAGER
        .set(db_arc.clone())
        .map_err(|_| VisheraError::Other("Failed to initialize database manager".to_string()))?;

    if db_arc.check_connection().await? {
        log::info!("✅ Database connection established successfully");
    } else {
        log::warn!("⚠️ Database connection check failed");
    }

    log::info!("🔐 Initializing authentication manager...");
    let auth_manager = Arc::new(AuthManager::new(db_arc.clone()));
    AUTH_MANAGER
        .set(auth_manager.clone())
        .map_err(|_| VisheraError::Other("Failed to initialize auth manager".to_string()))?;
    log::info!("✅ Authentication manager initialized");

    log::info!("🔧 Starting automatic DNS configuration...");
    let dns_tester = DnsTester::new();
    match dns_tester.auto_configure_dns().await {
        Ok(scan_result) => {
            log::info!("✅ DNS auto-configuration completed successfully");
            log::info!(
                "   📊 Scanned {} servers, {} successful",
                scan_result.total_servers_scanned,
                scan_result.successful_servers
            );
        }
        Err(e) => {
            log::warn!("⚠️ DNS auto-configuration failed: {}, continuing...", e);
        }
    }

    let manager = Arc::new(Mutex::new(create_vishera_manager()));
    VISHERA_MANAGER
        .set(manager)
        .map_err(|_| VisheraError::Other("Failed to initialize global manager".to_string()))?;

    SESSION_INITIALIZED.store(true, std::sync::atomic::Ordering::SeqCst);
    log::info!("✅ Vishera backend initialized successfully");
    Ok(())
}

pub fn is_backend_initialized() -> bool {
    SESSION_INITIALIZED.load(std::sync::atomic::Ordering::SeqCst)
}

pub fn create_vishera_manager() -> VisheraManager {
    let exe_dir = std::env::current_exe()
        .expect("Failed to get exe path")
        .parent()
        .expect("Failed to get exe directory")
        .to_path_buf();

    let mut singbox_path = exe_dir.join("resources");

    if !singbox_path.exists() {
        singbox_path = std::env::current_dir()
            .expect("Failed to get current dir")
            .join("src-tauri")
            .join("resources");
    }

    #[cfg(target_os = "windows")]
    singbox_path.push("sing-box.exe");
    #[cfg(not(target_os = "windows"))]
    singbox_path.push("sing-box");

    log::debug!("Sing-box path resolved to: {:?}", singbox_path);
    core::vishera::VisheraManager::new(singbox_path)
}

pub fn get_vishera_manager() -> Arc<Mutex<VisheraManager>> {
    VISHERA_MANAGER
        .get()
        .expect("Vishera manager not initialized. Call init_vishera_backend() first.")
        .clone()
}

pub fn get_database_manager() -> Arc<DatabaseManager> {
    DATABASE_MANAGER
        .get()
        .expect("Database manager not initialized")
        .clone()
}

pub fn get_auth_manager() -> Arc<AuthManager> {
    AUTH_MANAGER
        .get()
        .expect("Auth manager not initialized")
        .clone()
}

pub async fn quick_connect(uri: &str, mode: RoutingMode) -> Result<VisheraStatus, VisheraError> {
    log::info!("🔌 Starting quick connect with automatic DNS optimization...");
    let config = core::config::VisheraConfig::from_vless_uri(uri).await?;
    let manager = get_vishera_manager();
    let manager_guard = manager.lock().await;
    manager_guard.start(config, mode).await
}

pub async fn quick_disconnect() -> Result<VisheraStatus, VisheraError> {
    let manager = get_vishera_manager();
    let manager_guard = manager.lock().await;
    manager_guard.stop().await
}

pub async fn get_status() -> VisheraStatus {
    let manager = get_vishera_manager();
    let manager_guard = manager.lock().await;
    manager_guard.status().await
}

pub fn create_compatible_test_config() -> String {
    core::config::VisheraConfig::create_compatible_test_config()
}

pub fn generate_custom_rule_config(request: CustomRuleRequest) -> Result<(), VisheraError> {
    use std::fs;

    log::info!(
        "Generating custom rule config with: processes={:?}, custom_processes={:?}, domains={:?}, ip_cidrs={:?}",
        request.process_names,
        request.custom_process_names,
        request.domains,
        request.ip_cidrs
    );

    let process_rules_path = PathBuf::from("process_rules.json");
    let mut all_process_names = Vec::new();
    let mut all_domains = Vec::new();
    let mut all_domain_suffixes = Vec::new();
    let mut all_domain_keywords = Vec::new();
    let mut all_ip_cidrs = Vec::new();

    if process_rules_path.exists() && !request.process_names.is_empty() {
        let rules_content =
            fs::read_to_string(&process_rules_path).map_err(|e| VisheraError::IoError(e))?;

        let process_rules: ProcessRulesConfig =
            serde_json::from_str(&rules_content).map_err(|e| VisheraError::JsonError(e))?;

        let selected_rules: Vec<&ProcessRule> = process_rules
            .rules
            .iter()
            .filter(|rule| request.process_names.contains(&rule.name))
            .collect();

        for rule in &selected_rules {
            all_process_names.extend(rule.process_names.clone());
            all_domains.extend(rule.domains.clone());
            all_domain_suffixes.extend(rule.domain_suffixes.clone());
            all_domain_keywords.extend(rule.domain_keywords.clone());
            all_ip_cidrs.extend(rule.ip_cidrs.clone());
        }
    }

    all_process_names.extend(request.custom_process_names);
    all_domains.extend(request.domains);
    all_ip_cidrs.extend(request.ip_cidrs);

    all_process_names.sort_unstable();
    all_process_names.dedup();
    all_domains.sort_unstable();
    all_domains.dedup();
    all_domain_suffixes.sort_unstable();
    all_domain_suffixes.dedup();
    all_domain_keywords.sort_unstable();
    all_domain_keywords.dedup();
    all_ip_cidrs.sort_unstable();
    all_ip_cidrs.dedup();

    let mut route_rules = Vec::new();

    if !all_process_names.is_empty() {
        route_rules.push(serde_json::json!({
            "process_name": all_process_names,
            "outbound": "proxy"
        }));
    }

    if !all_domains.is_empty() {
        route_rules.push(serde_json::json!({
            "domain": all_domains,
            "outbound": "proxy"
        }));
    }

    if !all_domain_suffixes.is_empty() {
        route_rules.push(serde_json::json!({
            "domain_suffix": all_domain_suffixes,
            "outbound": "proxy"
        }));
    }

    if !all_domain_keywords.is_empty() {
        route_rules.push(serde_json::json!({
            "domain_keyword": all_domain_keywords,
            "outbound": "proxy"
        }));
    }

    if !all_ip_cidrs.is_empty() {
        route_rules.push(serde_json::json!({
            "ip_cidr": all_ip_cidrs,
            "outbound": "proxy"
        }));
    }

    route_rules.push(serde_json::json!({
        "ip_cidr": ["10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16", "127.0.0.0/8", "169.254.0.0/16"],
        "outbound": "direct"
    }));

    let custom_config = serde_json::json!({
        "final_outbound": "direct",
        "final_dns": "local",
        "route_rules": route_rules
    });

    let config_path = PathBuf::from("custom_rule_set.json");
    fs::write(
        &config_path,
        serde_json::to_string_pretty(&custom_config).map_err(|e| VisheraError::JsonError(e))?,
    )
    .map_err(|e| VisheraError::IoError(e))?;

    log::info!("Custom rule configuration saved to: {:?}", config_path);
    log::info!("  - Process rules: {}", all_process_names.len());
    log::info!("  - Domain rules: {}", all_domains.len());
    log::info!("  - Domain suffix rules: {}", all_domain_suffixes.len());
    log::info!("  - Domain keyword rules: {}", all_domain_keywords.len());
    log::info!("  - IP CIDR rules: {}", all_ip_cidrs.len());

    Ok(())
}

pub async fn auto_configure_dns() -> Result<DnsScanResult, VisheraError> {
    let dns_tester = core::dns::DnsTester::new();
    dns_tester.auto_configure_dns().await
}

pub async fn get_dns_scan_results() -> Result<DnsScanResult, VisheraError> {
    let dns_tester = core::dns::DnsTester::new();
    let results = dns_tester.auto_configure_dns().await?;
    Ok(results)
}

pub async fn generate_optimized_dns_config() -> Result<serde_json::Value, VisheraError> {
    let dns_tester = core::dns::DnsTester::new();
    let scan_result = dns_tester.auto_configure_dns().await?;
    Ok(dns_tester.generate_singbox_dns_config(&scan_result))
}

pub async fn get_dns_resolution_cache_stats() -> ResolutionCacheStats {
    let dns_tester = core::dns::DnsTester::new();
    dns_tester.get_resolution_cache_stats().await
}

pub async fn clear_dns_resolution_cache() {
    let dns_tester = core::dns::DnsTester::new();
    dns_tester.clear_resolution_cache().await;
}

pub async fn cleanup_expired_dns_resolutions() -> usize {
    let dns_tester = core::dns::DnsTester::new();
    dns_tester.cleanup_expired_resolutions().await
}

pub async fn resolve_domain_with_cache(
    domain: &str,
) -> Result<Vec<std::net::IpAddr>, VisheraError> {
    let dns_tester = core::dns::DnsTester::new();
    dns_tester.resolve_domain_with_cache(domain).await
}

pub async fn ping_server(server: &str, port: u16) -> Option<u64> {
    core::net_utils::measure_latency(server, port).await
}

pub async fn debug_manager_state() -> String {
    let manager = get_vishera_manager();
    let manager_guard = manager.lock().await;
    let status = manager_guard.status().await;
    format!("Manager state: {:?}", status)
}

pub fn is_database_manager_initialized() -> bool {
    DATABASE_MANAGER.get().is_some()
}

pub fn is_auth_manager_initialized() -> bool {
    AUTH_MANAGER.get().is_some()
}

pub fn is_vishera_manager_initialized() -> bool {
    VISHERA_MANAGER.get().is_some()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Инициализация логгера только здесь
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_os::init())
        // Закомментирован плагин updater, так как в текущей версии он вызывает ошибки
        // .plugin(tauri_plugin_updater::init())
        .setup(|_app| {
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
            get_app_status,
            authenticate_user,
            get_user_session,
            validate_session,
            logout_user,
            get_available_locations,
            connect_to_location,
            auto_dns_configure,
            generate_dns_config,
            ping_server_endpoint,
            health_check,
            generate_advanced_rule_config
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
