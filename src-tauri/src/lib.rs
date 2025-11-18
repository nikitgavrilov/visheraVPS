// src-tauri/src/lib.rs
pub mod core;

use once_cell::sync::OnceCell;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tauri::{Listener, Manager};
use tokio::sync::Mutex;

pub use core::{
    AuthManager, DatabaseManager, DnsConfig, DnsScanResult, DnsTester, ResolutionCacheStats,
    RoutingMode, SessionManager, User, UserSession, VisheraConfig, VisheraError, VisheraManager,
    VisheraStatus, CONFIGS_DIR, INET4_ADDRESS, TUN_INTERFACE, TUN_MTU,
};

use crate::core::commands::{
    authenticate_user, auto_dns_configure, check_subscription_status, connect, connect_to_location,
    disconnect, force_subscription_check, generate_advanced_rule_config, generate_dns_config,
    get_app_status, get_available_locations, get_subscription_info, get_user_session, logout_user,
    ping_server_endpoint, validate_session,
};

pub static VISHERA_MANAGER: OnceCell<Arc<Mutex<VisheraManager>>> = OnceCell::new();
pub static DATABASE_MANAGER: OnceCell<Arc<DatabaseManager>> = OnceCell::new();
pub static AUTH_MANAGER: OnceCell<Arc<AuthManager>> = OnceCell::new();
static SESSION_INITIALIZED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

// Глобальные метрики производительности
static PERFORMANCE_METRICS: OnceCell<Arc<GlobalMetrics>> = OnceCell::new();

// Защита от множественной одновременной инициализации
static BACKEND_INITIALIZATION_IN_PROGRESS: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

#[derive(Debug)]
struct GlobalMetrics {
    backend_initializations: std::sync::atomic::AtomicU64,
    command_invocations: std::sync::atomic::AtomicU64,
    errors: std::sync::atomic::AtomicU64,
    startup_time: std::sync::atomic::AtomicU64,
}

impl GlobalMetrics {
    fn new() -> Self {
        Self {
            backend_initializations: std::sync::atomic::AtomicU64::new(0),
            command_invocations: std::sync::atomic::AtomicU64::new(0),
            errors: std::sync::atomic::AtomicU64::new(0),
            startup_time: std::sync::atomic::AtomicU64::new(0),
        }
    }

    fn record_initialization(&self) {
        self.backend_initializations
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    fn record_command(&self) {
        self.command_invocations
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    fn record_error(&self) {
        self.errors
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    fn set_startup_time(&self, time_ms: u64) {
        self.startup_time
            .store(time_ms, std::sync::atomic::Ordering::Relaxed);
    }

    fn get_metrics(&self) -> AppMetrics {
        AppMetrics {
            initializations: self
                .backend_initializations
                .load(std::sync::atomic::Ordering::Relaxed),
            commands: self
                .command_invocations
                .load(std::sync::atomic::Ordering::Relaxed),
            errors: self.errors.load(std::sync::atomic::Ordering::Relaxed),
            startup_time: self.startup_time.load(std::sync::atomic::Ordering::Relaxed),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AppMetrics {
    pub initializations: u64,
    pub commands: u64,
    pub errors: u64,
    pub startup_time: u64,
}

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

#[derive(Debug, Serialize)]
pub struct HealthStatus {
    pub database: bool,
    pub dns: bool,
    pub process_manager: bool,
    pub auth: bool,
    pub overall: bool,
    pub metrics: AppMetrics,
}

/// Получает директорию данных приложения
pub fn get_app_data_dir() -> Result<PathBuf, VisheraError> {
    #[cfg(windows)]
    {
        let local_app_data = std::env::var("LOCALAPPDATA")
            .map_err(|e| VisheraError::Other(format!("Failed to get LOCALAPPDATA: {}", e)))?;
        let app_dir = PathBuf::from(local_app_data).join("Vishera");
        std::fs::create_dir_all(&app_dir)?;
        Ok(app_dir)
    }

    #[cfg(not(windows))]
    {
        if let Some(home) = dirs::home_dir() {
            let app_dir = home.join(".vishera");
            std::fs::create_dir_all(&app_dir)?;
            Ok(app_dir)
        } else {
            let app_dir = PathBuf::from(".vishera");
            std::fs::create_dir_all(&app_dir)?;
            Ok(app_dir)
        }
    }
}

/// ПОЛУЧАЕТ ДИРЕКТОРИЮ ДЛЯ RUNTIME КОНФИГОВ (custom_routing.json)
/// В dev-режиме: %TEMP%/vishera_runtime_configs/
/// В production: %LOCALAPPDATA%/Vishera/runtime_configs/
pub fn get_runtime_config_dir() -> Result<PathBuf, VisheraError> {
    #[cfg(debug_assertions)]
    {
        // В dev-режиме используем временную папку, чтобы избежать перезапуска Tauri
        let dir = std::env::temp_dir().join("vishera_runtime_configs");
        std::fs::create_dir_all(&dir)?;
        
        // Проверяем права записи
        let test_file = dir.join(".write_test");
        if std::fs::write(&test_file, "test").is_err() {
            return Err(VisheraError::IoError(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                format!("Cannot write to dev runtime config directory: {:?}", dir)
            )));
        }
        let _ = std::fs::remove_file(test_file);
        
        Ok(dir)
    }
    
    #[cfg(not(debug_assertions))]
    {
        // В production используем папку данных приложения
        let dir = get_app_data_dir()?.join("runtime_configs");
        std::fs::create_dir_all(&dir)?;
        
        // Проверяем права записи
        let test_file = dir.join(".write_test");
        if std::fs::write(&test_file, "test").is_err() {
            return Err(VisheraError::IoError(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                format!("Cannot write to runtime config directory: {:?}", dir)
            )));
        }
        let _ = std::fs::remove_file(test_file);
        
        Ok(dir)
    }
}

pub fn get_app_data_file(filename: &str) -> Result<PathBuf, VisheraError> {
    Ok(get_app_data_dir()?.join(filename))
}

async fn initialize_database_with_retry(
    database_url: &str,
) -> Result<DatabaseManager, VisheraError> {
    let max_attempts = 3;
    let mut last_error = None;

    for attempt in 0..max_attempts {
        log::info!(
            "🔄 Database initialization attempt {}/{}",
            attempt + 1,
            max_attempts
        );

        match DatabaseManager::new(database_url).await {
            Ok(db_manager) => {
                if attempt > 0 {
                    log::info!(
                        "✅ Database initialized successfully after {} attempts",
                        attempt + 1
                    );
                }
                return Ok(db_manager);
            }
            Err(e) => {
                last_error = Some(e);
                if attempt < max_attempts - 1 {
                    let delay = Duration::from_secs(5 * (attempt + 1));
                    log::warn!(
                        "⚠️ Database initialization attempt {}/{} failed: {}. Retrying in {:?}...",
                        attempt + 1,
                        max_attempts,
                        last_error.as_ref().unwrap(),
                        delay
                    );
                    tokio::time::sleep(delay).await;
                }
            }
        }
    }

    Err(last_error.unwrap_or_else(|| {
        VisheraError::DatabaseError("All database connection attempts failed".to_string())
    }))
}

// Добавим функцию для фоновой проверки подписки
pub async fn start_subscription_monitor() {
    let auth_manager = get_auth_manager();

    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(300)); // Каждые 5 минут

        loop {
            interval.tick().await;

            // Проверяем только если есть активная сессия
            if let Ok(session) = auth_manager.validate_session().await {
                match auth_manager.check_subscription_status().await {
                    Ok(_) => {
                        log::debug!(
                            "✅ Subscription monitor: valid for user {}",
                            session.user_id
                        );
                    }
                    Err(VisheraError::SubscriptionExpired) => {
                        log::warn!(
                            "📅 Subscription monitor: expired for user {}",
                            session.user_id
                        );
                        // Уведомление для UI можно отправить через события Tauri
                    }
                    Err(e) => {
                        log::debug!("Subscription monitor check failed: {}", e);
                    }
                }
            }
        }
    });
}

pub async fn init_vishera_backend() -> Result<(), VisheraError> {
    // Защита от множественной одновременной инициализации
    if BACKEND_INITIALIZATION_IN_PROGRESS.swap(true, std::sync::atomic::Ordering::SeqCst) {
        log::info!("🔄 Backend initialization already in progress, waiting...");
        // Ждем завершения текущей инициализации
        tokio::time::sleep(Duration::from_secs(10)).await;
        if is_backend_initialized() {
            BACKEND_INITIALIZATION_IN_PROGRESS.store(false, std::sync::atomic::Ordering::SeqCst);
            return Ok(());
        } else {
            BACKEND_INITIALIZATION_IN_PROGRESS.store(false, std::sync::atomic::Ordering::SeqCst);
            return Err(VisheraError::Other(
                "Backend initialization timeout".to_string(),
            ));
        }
    }

    let start_time = std::time::Instant::now();

    log::info!("🚀 Initializing Vishera backend...");

    // Создаем папку configs, если она не существует
    let configs_dir = Path::new(CONFIGS_DIR);
    if !configs_dir.exists() {
        std::fs::create_dir_all(&configs_dir)?;
        log::info!("📁 Created configs directory at: {:?}", configs_dir);
    }

    // Создаем runtime директорию для custom конфигов
    match get_runtime_config_dir() {
        Ok(dir) => {
            log::info!("📁 Runtime config directory: {:?}", dir);
            log::info!("📁 Application data directory: {:?}", get_app_data_dir());
        },
        Err(e) => {
            log::warn!("⚠️ Failed to create runtime config directory: {}", e);
        }
    }

    if SESSION_INITIALIZED.load(std::sync::atomic::Ordering::SeqCst) {
        log::info!("✅ Vishera backend already initialized");
        BACKEND_INITIALIZATION_IN_PROGRESS.store(false, std::sync::atomic::Ordering::SeqCst);
        return Ok(());
    }

    // Инициализируем метрики
    let metrics = Arc::new(GlobalMetrics::new());
    PERFORMANCE_METRICS.set(metrics.clone()).map_err(|_| {
        BACKEND_INITIALIZATION_IN_PROGRESS.store(false, std::sync::atomic::Ordering::SeqCst);
        VisheraError::Other("Failed to initialize metrics".to_string())
    })?;

    // Устанавливаем переменную окружения RUST_LOG, если она не установлена
    if std::env::var("RUST_LOG").is_err() {
        std::env::set_var("RUST_LOG", "info");
    }

    log::info!("🔗 Initializing database connection...");

    let database_url =
        "mysql://vishera_user:l7SO8mzasEfAPja@146.19.247.155:3306/vishera_db".to_string();

    log::info!("Trying database URL: {}", database_url);

    // Добавляем повторные попытки для инициализации БД
    let db_manager = match initialize_database_with_retry(&database_url).await {
        Ok(db_manager) => db_manager,
        Err(e) => {
            BACKEND_INITIALIZATION_IN_PROGRESS.store(false, std::sync::atomic::Ordering::SeqCst);
            metrics.record_error();
            log::error!("❌ All database initialization attempts failed: {}", e);
            return Err(e);
        }
    };

    let db_arc = Arc::new(db_manager);
    DATABASE_MANAGER.set(db_arc.clone()).map_err(|_| {
        BACKEND_INITIALIZATION_IN_PROGRESS.store(false, std::sync::atomic::Ordering::SeqCst);
        metrics.record_error();
        VisheraError::Other("Failed to initialize database manager".to_string())
    })?;

    if db_arc.check_connection().await? {
        log::info!("✅ Database connection established successfully");
    } else {
        metrics.record_error();
        log::warn!("⚠️ Database connection check failed");
    }

    log::info!("🔐 Initializing authentication manager...");
    let auth_manager = Arc::new(AuthManager::new(db_arc.clone()));
    AUTH_MANAGER.set(auth_manager.clone()).map_err(|_| {
        BACKEND_INITIALIZATION_IN_PROGRESS.store(false, std::sync::atomic::Ordering::SeqCst);
        metrics.record_error();
        VisheraError::Other("Failed to initialize auth manager".to_string())
    })?;
    log::info!("✅ Authentication manager initialized");

    // После инициализации менеджера аутентификации проверяем активную сессию
    if let Some(auth_manager) = AUTH_MANAGER.get() {
        // Пытаемся загрузить существующую сессию
        if let Ok(session) = auth_manager.validate_session().await {
            log::info!("📋 Loaded existing session for user: {}", session.user_id);

            // Проверяем статус подписки при запуске
            match auth_manager.check_subscription_status().await {
                Ok(_) => {
                    log::info!("✅ Subscription valid for user: {}", session.user_id);
                }
                Err(VisheraError::SubscriptionExpired) => {
                    log::warn!(
                        "📅 Subscription expired on startup for user: {}",
                        session.user_id
                    );
                    // Сессия уже очищена в check_subscription_status
                }
                Err(e) => {
                    log::warn!("⚠️ Subscription check failed on startup: {}", e);
                }
            }
        }
    }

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

            // Запускаем фоновые задачи очистки DNS кэша
            dns_tester.start_cleanup_tasks();
        }
        Err(e) => {
            metrics.record_error();
            log::warn!("⚠️ DNS auto-configuration failed: {}, continuing...", e);
        }
    }

    let manager = Arc::new(Mutex::new(create_vishera_manager()));
    VISHERA_MANAGER.set(manager).map_err(|_| {
        BACKEND_INITIALIZATION_IN_PROGRESS.store(false, std::sync::atomic::Ordering::SeqCst);
        metrics.record_error();
        VisheraError::Other("Failed to initialize global manager".to_string())
    })?;

    SESSION_INITIALIZED.store(true, std::sync::atomic::Ordering::SeqCst);
    metrics.record_initialization();

    let startup_time = start_time.elapsed().as_millis() as u64;
    metrics.set_startup_time(startup_time);

    BACKEND_INITIALIZATION_IN_PROGRESS.store(false, std::sync::atomic::Ordering::SeqCst);

    log::info!(
        "✅ Vishera backend initialized successfully in {}ms",
        startup_time
    );
    Ok(())
}

// Добавляем функцию для принудительной переинициализации
pub async fn reinitialize_backend() -> Result<(), VisheraError> {
    log::info!("🔄 Forcing backend reinitialization...");

    // Сначала останавливаем текущий бэкенд
    if let Err(e) = shutdown_vishera_backend().await {
        log::warn!("⚠️ Error during shutdown before reinitialization: {}", e);
    }

    // Сбрасываем флаги инициализации
    SESSION_INITIALIZED.store(false, std::sync::atomic::Ordering::SeqCst);
    BACKEND_INITIALIZATION_IN_PROGRESS.store(false, std::sync::atomic::Ordering::SeqCst);

    // Переинициализируем
    init_vishera_backend().await
}

pub async fn shutdown_vishera_backend() -> Result<(), VisheraError> {
    log::info!("🔄 Shutting down Vishera backend...");

    // Остановка всех процессов
    if let Some(manager) = VISHERA_MANAGER.get() {
        let manager_guard = manager.lock().await;
        let _ = manager_guard.stop().await;
    }

    // Очистка сессий
    if let Some(auth_manager) = AUTH_MANAGER.get() {
        let _ = auth_manager.logout().await;
    }

    // Очистка DNS кэша
    let dns_tester = DnsTester::new();
    let _ = dns_tester.clear_scan_cache().await;

    SESSION_INITIALIZED.store(false, std::sync::atomic::Ordering::SeqCst);
    log::info!("✅ Vishera backend shutdown completed");
    Ok(())
}

pub async fn health_check() -> Result<HealthStatus, VisheraError> {
    let mut status = HealthStatus {
        database: false,
        dns: false,
        process_manager: false,
        auth: false,
        overall: false,
        metrics: AppMetrics {
            initializations: 0,
            commands: 0,
            errors: 0,
            startup_time: 0,
        },
    };

    // Получаем метрики
    if let Some(metrics) = PERFORMANCE_METRICS.get() {
        status.metrics = metrics.get_metrics();
    }

    // Проверка БД
    if let Some(db) = DATABASE_MANAGER.get() {
        status.database = db.check_connection().await.unwrap_or(false);
    }

    // Проверка DNS
    let dns_tester = DnsTester::new();
    status.dns = dns_tester.get_cache_info().await.is_ok();

    // Проверка менеджера процессов
    status.process_manager = is_vishera_manager_initialized();

    // Проверка аутентификации
    status.auth = is_auth_manager_initialized();

    status.overall = status.database && status.dns && status.process_manager && status.auth;

    Ok(status)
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
    record_command_metric();

    log::info!("🔌 Starting quick connect with automatic DNS optimization...");
    let config = core::config::VisheraConfig::from_vless_uri(uri).await?;
    let manager = get_vishera_manager();
    let manager_guard = manager.lock().await;
    manager_guard.start(config, mode).await
}

pub async fn quick_disconnect() -> Result<VisheraStatus, VisheraError> {
    record_command_metric();

    let manager = get_vishera_manager();
    let manager_guard = manager.lock().await;
    manager_guard.stop().await
}

pub async fn get_status() -> VisheraStatus {
    record_command_metric();

    let manager = get_vishera_manager();
    let manager_guard = manager.lock().await;
    manager_guard.status().await
}

pub fn create_compatible_test_config() -> String {
    core::config::VisheraConfig::create_compatible_test_config()
}

pub fn generate_custom_rule_config(request: CustomRuleRequest) -> Result<(), VisheraError> {
    record_command_metric();

    use std::fs;

    log::info!(
        "Generating custom rule config with: processes={:?}, custom_processes={:?}, domains={:?}, ip_cidrs={:?}",
        request.process_names,
        request.custom_process_names,
        request.domains,
        request.ip_cidrs
    );

    let process_rules_path = Path::new(CONFIGS_DIR).join("process_routing.json");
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

    // ИСПОЛЬЗУЕМ RUNTIME ДИРЕКТОРИЮ ВМЕСТО CONFIGS_DIR
    let config_dir = get_runtime_config_dir()?;
    let config_path = config_dir.join("custom_routing.json");
    
    log::info!("💾 Saving custom config to: {:?}", config_path);
    log::info!("📂 Runtime config directory: {:?}", config_dir);

    fs::write(
        &config_path,
        serde_json::to_string_pretty(&custom_config).map_err(|e| VisheraError::JsonError(e))?,
    )
    .map_err(|e| VisheraError::IoError(e))?;

    log::info!("✅ Custom rule configuration saved successfully");
    log::info!("  - Process rules: {}", all_process_names.len());
    log::info!("  - Domain rules: {}", all_domains.len());
    log::info!("  - Domain suffix rules: {}", all_domain_suffixes.len());
    log::info!("  - Domain keyword rules: {}", all_domain_keywords.len());
    log::info!("  - IP CIDR rules: {}", all_ip_cidrs.len());

    Ok(())
}

pub async fn auto_configure_dns() -> Result<DnsScanResult, VisheraError> {
    record_command_metric();

    let dns_tester = core::dns::DnsTester::new();
    dns_tester.auto_configure_dns().await
}

pub async fn get_dns_scan_results() -> Result<DnsScanResult, VisheraError> {
    record_command_metric();

    let dns_tester = core::dns::DnsTester::new();
    let results = dns_tester.auto_configure_dns().await?;
    Ok(results)
}

pub async fn generate_optimized_dns_config() -> Result<serde_json::Value, VisheraError> {
    record_command_metric();

    let dns_tester = core::dns::DnsTester::new();
    let scan_result = dns_tester.auto_configure_dns().await?;
    Ok(dns_tester.generate_singbox_dns_config(&scan_result))
}

pub async fn get_dns_resolution_cache_stats() -> ResolutionCacheStats {
    record_command_metric();

    let dns_tester = core::dns::DnsTester::new();
    dns_tester.get_resolution_cache_stats().await
}

pub async fn clear_dns_resolution_cache() {
    record_command_metric();

    let dns_tester = core::dns::DnsTester::new();
    dns_tester.clear_resolution_cache().await;
}

pub async fn cleanup_expired_dns_resolutions() -> usize {
    record_command_metric();

    let dns_tester = core::dns::DnsTester::new();
    dns_tester.cleanup_expired_resolutions().await
}

pub async fn resolve_domain_with_cache(
    domain: &str,
) -> Result<Vec<std::net::IpAddr>, VisheraError> {
    record_command_metric();

    let dns_tester = core::dns::DnsTester::new();
    dns_tester.resolve_domain_with_cache(domain).await
}

pub async fn ping_server(server: &str, port: u16) -> Option<u64> {
    record_command_metric();

    core::net_utils::measure_latency(server, port).await
}

pub async fn debug_manager_state() -> String {
    record_command_metric();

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

// Вспомогательная функция для записи метрик команд
fn record_command_metric() {
    if let Some(metrics) = PERFORMANCE_METRICS.get() {
        metrics.record_command();
    }
}

// Функция для получения метрик приложения
pub fn get_app_metrics() -> Option<AppMetrics> {
    PERFORMANCE_METRICS.get().map(|m| m.get_metrics())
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
        .setup(|app| {
            // Получаем AppHandle для использования в замыканиях
            let app_handle = app.handle().clone();

            // Исправляем обработку событий окна для Tauri 2.x
            if let Some(window) = app_handle.get_webview_window("main") {
                // Клонируем AppHandle для использования в замыкании
                let app_handle_clone = app_handle.clone();

                // Используем правильный метод для Tauri 2.x - слушаем событие "close-requested"
                let _ = window.listen("close-requested", move |_event| {
                    log::info!("🔄 Application close requested, starting graceful shutdown...");

                    // Клонируем AppHandle для асинхронной задачи
                    let handle = app_handle_clone.clone();
                    tauri::async_runtime::spawn(async move {
                        if let Err(e) = shutdown_vishera_backend().await {
                            log::error!("❌ Graceful shutdown failed: {}", e);
                        } else {
                            log::info!("✅ Graceful shutdown completed");
                        }

                        // Выход из приложения
                        handle.exit(0);
                    });
                });
            } else {
                log::warn!("⚠️ Main window not found, graceful shutdown handler not installed");
            }

            tauri::async_runtime::block_on(async {
                // Добавляем повторные попытки инициализации бэкенда
                match init_vishera_backend().await {
                    Ok(()) => {
                        log::info!("✅ Backend initialized successfully");

                        // Запускаем монитор подписки
                        start_subscription_monitor().await;
                    }
                    Err(e) => {
                        log::error!("❌ Backend initialization failed: {}", e);
                        log::info!("🔄 Attempting to reinitialize backend...");

                        // Попытка переинициализации через 5 секунд
                        tokio::time::sleep(Duration::from_secs(5)).await;

                        match reinitialize_backend().await {
                            Ok(()) => {
                                log::info!("✅ Backend reinitialized successfully");

                                // Запускаем монитор подписки
                                start_subscription_monitor().await;
                            }
                            Err(e2) => {
                                log::error!("❌ Backend reinitialization failed: {}", e2);
                                // Приложение может работать в ограниченном режиме без БД
                                log::warn!(
                                    "⚠️ Application running in limited mode without database"
                                );
                            }
                        }
                    }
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
            get_subscription_info,
            check_subscription_status,
            get_available_locations,
            connect_to_location,
            auto_dns_configure,
            generate_dns_config,
            ping_server_endpoint,
            crate::core::commands::health_check,
            generate_advanced_rule_config,
            force_subscription_check
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}