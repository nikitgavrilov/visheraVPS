// src-backend/src/core/mod.rs
pub mod config;
pub mod vishera;
pub mod process;
pub mod error;
pub mod dns;
pub mod net_utils;
pub mod db;
pub mod auth;
pub mod session_manager;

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

pub use config::{VisheraConfig, RoutingMode};
pub use vishera::{VisheraManager, VisheraStatus};
pub use error::VisheraError;
pub use process::SingBoxProcess;
pub use dns::{DnsTester, DnsConfig, DnsScanResult, DnsTestResults, CacheStats};
pub use net_utils::measure_latency;
pub use db::{DatabaseManager, User, CreateUserRequest, UpdateUserRequest};
pub use auth::{AuthManager, UserSession, UserServers};
pub use session_manager::SessionManager;

// Убраны конфликтующие импорты функций