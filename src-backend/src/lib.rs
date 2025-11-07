// src-backend/src/lib.rs
pub mod core;

use once_cell::sync::OnceCell;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

// Реэкспортируем основные типы
pub use core::{
    AuthManager, CreateUserRequest, DatabaseManager, DnsConfig, DnsScanResult, DnsTestResults,
    DnsTester, ResolutionCacheStats, RoutingMode, SessionManager, UpdateUserRequest, User,
    UserServers, UserSession, VisheraConfig, VisheraError, VisheraManager, VisheraStatus,
    INET4_ADDRESS, INET6_ADDRESS, TUN_INTERFACE, TUN_MTU,
};

// Безопасные глобальные переменные
pub static VISHERA_MANAGER: OnceCell<Arc<Mutex<VisheraManager>>> = OnceCell::new();
pub static DATABASE_MANAGER: OnceCell<Arc<DatabaseManager>> = OnceCell::new();
pub static AUTH_MANAGER: OnceCell<Arc<AuthManager>> = OnceCell::new();
static SESSION_INITIALIZED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

#[derive(Debug, Deserialize, Serialize)]
struct ProcessRule {
    name: String,
    process_names: Vec<String>,
    domains: Vec<String>,
    domain_suffixes: Vec<String>,
    domain_keywords: Vec<String>,
    ip_cidrs: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct ProcessRulesConfig {
    rules: Vec<ProcessRule>,
}

pub async fn init_vishera_backend() -> Result<(), VisheraError> {
    log::info!("🚀 Initializing Vishera backend...");

    if SESSION_INITIALIZED.load(std::sync::atomic::Ordering::SeqCst) {
        log::info!("✅ Vishera backend already initialized");
        return Ok(());
    }

    log::info!("🔗 Initializing database connection...");

    let database_urls = ["mysql://root:root@localhost/vishera_db"];

    let mut db_manager = None;
    let mut last_error = None;

    for database_url in database_urls {
        log::info!("Trying database URL: {}", database_url);
        match DatabaseManager::new(database_url).await {
            Ok(manager) => {
                log::info!("✅ Successfully connected with: {}", database_url);
                db_manager = Some(manager);
                break;
            }
            Err(e) => {
                log::warn!("❌ Failed with {}: {}", database_url, e);
                last_error = Some(e);
            }
        }
    }

    let db_manager = db_manager.ok_or_else(|| {
        last_error.unwrap_or(VisheraError::DatabaseError(
            "All connection attempts failed".to_string(),
        ))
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
    let dns_tester = core::dns::DnsTester::new();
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

// Функция для проверки инициализации
pub fn is_backend_initialized() -> bool {
    SESSION_INITIALIZED.load(std::sync::atomic::Ordering::SeqCst)
}

pub fn create_vishera_manager() -> VisheraManager {
    let mut singbox_path = std::env::current_dir()
        .expect("Failed to get current directory")
        .join("resources");
    #[cfg(target_os = "windows")]
    singbox_path.push("sing-box.exe");
    #[cfg(target_os = "macos")]
    singbox_path.push("sing-box");
    #[cfg(target_os = "ios")]
    singbox_path.push("sing-box");
    #[cfg(target_os = "android")]
    singbox_path.push("sing-box");
    #[cfg(target_os = "linux")]
    singbox_path.push("sing-box");
    core::vishera::VisheraManager::new(singbox_path)
}

// Функция для получения глобального менеджера с лучшей диагностикой
pub fn get_vishera_manager() -> Arc<Mutex<VisheraManager>> {
    VISHERA_MANAGER
        .get()
        .unwrap_or_else(|| {
            log::error!("❌ Vishera manager not initialized! Call init_vishera_backend() first.");
            panic!("Vishera manager not initialized");
        })
        .clone()
}

// Функция для получения глобального менеджера базы данных
pub fn get_database_manager() -> Arc<DatabaseManager> {
    DATABASE_MANAGER
        .get()
        .expect("Database manager not initialized")
        .clone()
}

// Функция для получения глобального менеджера аутентификации
pub fn get_auth_manager() -> Arc<AuthManager> {
    AUTH_MANAGER
        .get()
        .expect("Auth manager not initialized")
        .clone()
}

// Основные функции для CLI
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

pub fn create_test_config() -> String {
    core::config::VisheraConfig::create_test_config()
}

pub fn create_compatible_test_config() -> String {
    core::config::VisheraConfig::create_compatible_test_config()
}

/// Генерирует кастомный конфигурационный файл правил на основе выбранных процессов
pub fn generate_custom_rule_config(process_names: Vec<String>) -> Result<(), VisheraError> {
    log::info!(
        "Generating custom rule config for processes: {:?}",
        process_names
    );

    let process_rules_path = PathBuf::from("process_rules.json");

    if !process_rules_path.exists() {
        log::error!("Process rules file not found at: {:?}", process_rules_path);
        return Err(VisheraError::InvalidConfig(
            "Process rules file not found".to_string(),
        ));
    }

    let rules_content =
        fs::read_to_string(&process_rules_path).map_err(|e| VisheraError::IoError(e))?;

    let process_rules: ProcessRulesConfig =
        serde_json::from_str(&rules_content).map_err(|e| VisheraError::JsonError(e))?;

    let selected_rules: Vec<&ProcessRule> = process_rules
        .rules
        .iter()
        .filter(|rule| process_names.contains(&rule.name))
        .collect();

    if selected_rules.is_empty() {
        log::warn!("No matching process rules found for the selected processes");
        return Err(VisheraError::InvalidConfig(
            "No matching process rules found".to_string(),
        ));
    }

    let mut all_domains = Vec::new();
    let mut all_domain_suffixes = Vec::new();
    let mut all_domain_keywords = Vec::new();
    let mut all_ip_cidrs = Vec::new();

    for rule in &selected_rules {
        all_domains.extend(rule.domains.clone());
        all_domain_suffixes.extend(rule.domain_suffixes.clone());
        all_domain_keywords.extend(rule.domain_keywords.clone());
        all_ip_cidrs.extend(rule.ip_cidrs.clone());
    }

    all_domains.sort_unstable();
    all_domains.dedup();

    all_domain_suffixes.sort_unstable();
    all_domain_suffixes.dedup();

    all_domain_keywords.sort_unstable();
    all_domain_keywords.dedup();

    all_ip_cidrs.sort_unstable();
    all_ip_cidrs.dedup();

    let mut route_rules = Vec::new();

    if !selected_rules.is_empty() {
        let mut process_names_list = Vec::new();
        for rule in &selected_rules {
            process_names_list.extend(rule.process_names.clone());
        }

        process_names_list.sort_unstable();
        process_names_list.dedup();

        route_rules.push(serde_json::json!({
            "process_name": process_names_list,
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
        "final_outbound": "proxy",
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
    log::info!("  - Process rules: {}", selected_rules.len());
    log::info!("  - Domain rules: {}", all_domains.len());
    log::info!("  - Domain suffix rules: {}", all_domain_suffixes.len());
    log::info!("  - Domain keyword rules: {}", all_domain_keywords.len());
    log::info!("  - IP CIDR rules: {}", all_ip_cidrs.len());

    Ok(())
}

// Функции для автоматической DNS конфигурации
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

// Новые функции для DNS-кеширования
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

// Сохраняем старые функции для обратной совместимости
pub async fn test_dns_servers() -> Result<DnsTestResults, VisheraError> {
    let dns_tester = core::dns::DnsTester::new();
    dns_tester.test_dns_servers().await
}

pub async fn get_optimized_dns_config() -> Result<serde_json::Value, VisheraError> {
    let dns_tester = core::dns::DnsTester::new();
    let results = dns_tester.test_dns_servers().await?;
    Ok(dns_tester.get_optimized_dns_config(&results))
}

pub async fn ping_server(server: &str, port: u16) -> Option<u64> {
    crate::core::net_utils::measure_latency(server, port).await
}

// Функция для диагностики
pub async fn debug_manager_state() -> String {
    let manager = get_vishera_manager();
    let manager_guard = manager.lock().await;
    let status = manager_guard.status().await;

    format!("Manager state: {:?}", status)
}
