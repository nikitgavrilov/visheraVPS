// src-backend/src/core/mod.rs
pub mod auth;
pub mod config;
pub mod db;
pub mod dns;
pub mod error;
pub mod net_utils;
pub mod process;
pub mod session_manager;
pub mod vishera;

#[cfg(feature = "tauri")]
pub mod commands;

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
pub const INET6_ADDRESS: &str = "fdfe:dcba:9876::1/126";

pub use auth::{AuthManager, UserServers, UserSession};
pub use config::{RoutingMode, VisheraConfig};
pub use db::{CreateUserRequest, DatabaseManager, UpdateUserRequest, User};
pub use dns::{
    CacheStats, DnsConfig, DnsScanResult, DnsTestResults, DnsTester, ResolutionCacheStats,
};
pub use error::VisheraError;
pub use net_utils::measure_latency;
pub use process::SingBoxProcess;
pub use session_manager::SessionManager;
pub use vishera::{VisheraManager, VisheraStatus};

// Убраны конфликтующие импорты функций
