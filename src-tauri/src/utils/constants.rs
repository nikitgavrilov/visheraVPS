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

// Порт для проверки жизни процесса (Health Check)
// Используется для мгновенного определения успешного запуска
pub const HEALTH_CHECK_PORT: u16 = 23456;