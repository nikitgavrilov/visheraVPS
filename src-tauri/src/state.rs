use crate::core::auth::AuthManager;
use crate::core::manager::VisheraManager;
use crate::services::db::DatabaseManager;
use once_cell::sync::OnceCell;
use std::sync::Arc;
use tokio::sync::Mutex;

// Определяем глобальные объекты как статические
pub static VISHERA_MANAGER: OnceCell<Arc<Mutex<VisheraManager>>> = OnceCell::new();
pub static AUTH_MANAGER: OnceCell<Arc<AuthManager>> = OnceCell::new();
pub static DB_MANAGER: OnceCell<Arc<DatabaseManager>> = OnceCell::new();
pub static IS_INITIALIZED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

// Helper функции доступа
pub fn get_vishera_manager() -> Arc<Mutex<VisheraManager>> {
    VISHERA_MANAGER.get().expect("Vishera Manager not initialized").clone()
}

pub fn get_auth_manager() -> Arc<AuthManager> {
    AUTH_MANAGER.get().expect("Auth Manager not initialized").clone()
}

pub fn get_database_manager() -> Arc<DatabaseManager> {
    DB_MANAGER.get().expect("Database Manager not initialized").clone()
}

pub fn is_backend_initialized() -> bool {
    IS_INITIALIZED.load(std::sync::atomic::Ordering::Relaxed)
}

// Методы инициализации (вызываются в run() или main)
pub fn init_states(vm: Arc<Mutex<VisheraManager>>, am: Arc<AuthManager>, dm: Arc<DatabaseManager>) {
    let _ = VISHERA_MANAGER.set(vm);
    let _ = AUTH_MANAGER.set(am);
    let _ = DB_MANAGER.set(dm);
    IS_INITIALIZED.store(true, std::sync::atomic::Ordering::Relaxed);
}