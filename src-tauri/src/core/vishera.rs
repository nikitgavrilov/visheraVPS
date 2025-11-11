use serde::Serialize;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::core::RoutingMode;
use crate::core::SingBoxProcess;
use crate::core::VisheraConfig;
use crate::core::VisheraError;
use crate::core::TUN_INTERFACE;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected { pid: u32, interface: String },
    Disconnecting,
    Error(String),
}

#[derive(Debug, Clone, Serialize)]
pub struct VisheraStatus {
    pub running: bool,
    pub pid: Option<u32>,
    pub connected: bool,
    pub interface: Option<String>,
    pub diagnostics: Option<String>,
    pub state: ConnectionState,
}

impl From<ConnectionState> for VisheraStatus {
    fn from(state: ConnectionState) -> Self {
        match &state {
            ConnectionState::Connected { pid, interface } => VisheraStatus {
                running: true,
                pid: Some(*pid),
                connected: true,
                interface: Some(interface.clone()),
                diagnostics: None,
                state,
            },
            ConnectionState::Connecting => VisheraStatus {
                running: false,
                pid: None,
                connected: false,
                interface: None,
                diagnostics: Some("Connecting in progress".to_string()),
                state,
            },
            ConnectionState::Disconnecting => VisheraStatus {
                running: false,
                pid: None,
                connected: false,
                interface: None,
                diagnostics: Some("Disconnecting in progress".to_string()),
                state,
            },
            ConnectionState::Disconnected => VisheraStatus {
                running: false,
                pid: None,
                connected: false,
                interface: None,
                diagnostics: None,
                state,
            },
            ConnectionState::Error(msg) => VisheraStatus {
                running: false,
                pid: None,
                connected: false,
                interface: None,
                diagnostics: Some(msg.clone()),
                state,
            },
        }
    }
}

#[derive(Debug)]
pub struct VisheraManager {
    process: Arc<Mutex<Option<SingBoxProcess>>>,
    singbox_path: PathBuf,
    state: Arc<Mutex<ConnectionState>>,
    performance_metrics: Arc<PerformanceMetrics>,
}

#[derive(Debug)]
struct PerformanceMetrics {
    connection_attempts: std::sync::atomic::AtomicU64,
    successful_connections: std::sync::atomic::AtomicU64,
    failed_connections: std::sync::atomic::AtomicU64,
    total_uptime: std::sync::atomic::AtomicU64,
}

impl PerformanceMetrics {
    fn new() -> Self {
        Self {
            connection_attempts: std::sync::atomic::AtomicU64::new(0),
            successful_connections: std::sync::atomic::AtomicU64::new(0),
            failed_connections: std::sync::atomic::AtomicU64::new(0),
            total_uptime: std::sync::atomic::AtomicU64::new(0),
        }
    }

    fn record_connection_attempt(&self) {
        self.connection_attempts
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    fn record_successful_connection(&self) {
        self.successful_connections
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    fn record_failed_connection(&self) {
        self.failed_connections
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    fn get_stats(&self) -> ConnectionStats {
        ConnectionStats {
            attempts: self
                .connection_attempts
                .load(std::sync::atomic::Ordering::Relaxed),
            successful: self
                .successful_connections
                .load(std::sync::atomic::Ordering::Relaxed),
            failed: self
                .failed_connections
                .load(std::sync::atomic::Ordering::Relaxed),
            uptime: self.total_uptime.load(std::sync::atomic::Ordering::Relaxed),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ConnectionStats {
    pub attempts: u64,
    pub successful: u64,
    pub failed: u64,
    pub uptime: u64,
}

impl VisheraManager {
    pub fn new(singbox_path: PathBuf) -> Self {
        Self {
            process: Arc::new(Mutex::new(None)),
            singbox_path,
            state: Arc::new(Mutex::new(ConnectionState::Disconnected)),
            performance_metrics: Arc::new(PerformanceMetrics::new()),
        }
    }

    pub fn singbox_path(&self) -> &PathBuf {
        &self.singbox_path
    }

    pub async fn start(
        &self,
        mut config: VisheraConfig,
        mode: RoutingMode,
    ) -> Result<VisheraStatus, VisheraError> {
        self.performance_metrics.record_connection_attempt();

        {
            let mut state_guard = self.state.lock().await;
            *state_guard = ConnectionState::Connecting;
        }

        let mut guard = self.process.lock().await;

        // Перед запуском нового процесса убедимся, что старый полностью завершен
        if let Some(process) = guard.as_ref() {
            if process.is_running().await {
                log::warn!("Process is already running, returning current status");
                let state_guard = self.state.lock().await;
                return Ok(state_guard.clone().into());
            } else {
                // Если процесс не запущен, но еще существует, завершим его
                log::debug!("Cleaning up previous process instance");
                *guard = None;
                // Даем время для cleanup
                tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
            }
        }

        log::info!("Starting Vishera with routing mode: {:?}", mode);
        config.set_routing_mode(mode);

        let config_json = config.to_singbox_config().await?;

        // Сохраняем конфиг для отладки
        if let Err(e) = std::fs::write(crate::get_app_data_file("debug_config.json")?, &config_json)
        {
            log::warn!("Failed to save debug config: {}", e);
        }

        log::debug!("Spawning sing-box process from: {:?}", self.singbox_path);

        if !self.singbox_path.exists() {
            log::error!("Sing-box executable not found at: {:?}", self.singbox_path);
            let mut state_guard = self.state.lock().await;
            *state_guard = ConnectionState::Error("Sing-box executable not found".to_string());
            self.performance_metrics.record_failed_connection();
            return Err(VisheraError::SingBoxNotFound);
        }

        let process = match SingBoxProcess::spawn(&config_json, &self.singbox_path).await {
            Ok(process) => {
                self.performance_metrics.record_successful_connection();
                process
            }
            Err(e) => {
                log::error!("Failed to spawn sing-box process: {}", e);
                let mut state_guard = self.state.lock().await;
                *state_guard = ConnectionState::Error(format!("Failed to start process: {}", e));
                self.performance_metrics.record_failed_connection();
                return Err(e);
            }
        };

        let pid = process.id().unwrap_or(0);

        // Дополнительная проверка через 1 секунду после запуска
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

        if !process.is_running().await {
            log::error!("Process stopped immediately after startup");
            let mut state_guard = self.state.lock().await;
            *state_guard = ConnectionState::Error("Process failed to stay running".to_string());
            self.performance_metrics.record_failed_connection();
            return Err(VisheraError::ProcessError(
                "Process failed to stay running".to_string(),
            ));
        }

        {
            let mut state_guard = self.state.lock().await;
            *state_guard = ConnectionState::Connected {
                pid,
                interface: TUN_INTERFACE.to_string(),
            };
        }

        *guard = Some(process);

        log::info!("Vishera started successfully with PID: {:?}", pid);

        let state_guard = self.state.lock().await;
        Ok(state_guard.clone().into())
    }

    pub async fn stop(&self) -> Result<VisheraStatus, VisheraError> {
        {
            let mut state_guard = self.state.lock().await;
            if let ConnectionState::Connected { .. } = *state_guard {
                *state_guard = ConnectionState::Disconnecting;
            } else {
                return Ok(state_guard.clone().into());
            }
        }

        let mut guard = self.process.lock().await;

        match guard.take() {
            Some(mut process) => {
                log::info!("Stopping sing-box process...");

                if let Err(e) = process.safe_shutdown().await {
                    log::warn!("Safe shutdown failed, forcing kill: {}", e);
                    process.kill().await?;
                }

                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

                {
                    let mut state_guard = self.state.lock().await;
                    *state_guard = ConnectionState::Disconnected;
                }

                Ok(ConnectionState::Disconnected.into())
            }
            None => {
                log::warn!("No running process found to stop");
                let mut state_guard = self.state.lock().await;
                *state_guard = ConnectionState::Disconnected;
                Err(VisheraError::NotRunning)
            }
        }
    }

    pub async fn status(&self) -> VisheraStatus {
        let state_clone = {
            let state_guard = self.state.lock().await;
            state_guard.clone()
        };

        match &state_clone {
            ConnectionState::Connected {
                pid: _,
                interface: _,
            } => {
                let guard = self.process.lock().await;

                let running = if let Some(process) = guard.as_ref() {
                    process.is_running().await
                } else {
                    false
                };

                if !running {
                    let mut state_guard = self.state.lock().await;
                    *state_guard = ConnectionState::Error("Process not running".to_string());
                    return state_guard.clone().into();
                }

                state_clone.into()
            }
            _ => state_clone.into(),
        }
    }

    pub async fn get_state(&self) -> ConnectionState {
        let state_guard = self.state.lock().await;
        state_guard.clone()
    }

    pub async fn get_performance_stats(&self) -> ConnectionStats {
        self.performance_metrics.get_stats()
    }

    pub async fn force_cleanup(&self) -> Result<(), VisheraError> {
        log::info!("Performing force cleanup...");

        let mut guard = self.process.lock().await;
        if let Some(mut process) = guard.take() {
            log::warn!("Force killing process...");
            process.kill().await?;
        }

        let mut state_guard = self.state.lock().await;
        *state_guard = ConnectionState::Disconnected;

        log::info!("Force cleanup completed");
        Ok(())
    }
}
