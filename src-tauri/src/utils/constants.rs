// src/utils/constants.rs

#[cfg(target_os = "windows")]
pub const TUN_INTERFACE: &str = "VisheraTUN";
#[cfg(target_os = "linux")]
pub const TUN_INTERFACE: &str = "VisheraTUN";
#[cfg(target_os = "macos")]
pub const TUN_INTERFACE: &str = "utunVTH";
#[cfg(target_os = "ios")]
pub const TUN_INTERFACE: &str = "utunVTH";
#[cfg(target_os = "android")]
pub const TUN_INTERFACE: &str = "tunVTH";

pub const TUN_MTU: u32 = 9000;
pub const INET4_ADDRESS: &str = "172.19.0.1/30";

// Папка для всех конфигурационных файлов
pub const CONFIGS_DIR: &str = "configs";

// Порт для старого Health Check (оставляем как fallback для inbound)
pub const HEALTH_CHECK_PORT: u16 = 23456;

// --- SING-BOX API ---
// Порт API контроллера (Clash API Compatible)
pub const CONTROLLER_PORT: u16 = 9090;
pub const CONTROLLER_HOST: &str = "127.0.0.1";
pub const API_SECRET: &str = "vishera_secret_2025"; // Секрет для защиты API