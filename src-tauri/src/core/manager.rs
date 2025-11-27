use serde::Serialize;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use sysinfo::System;
use tokio::sync::{Mutex, RwLock};

use crate::core::config::RoutingMode;
use crate::core::config::VisheraConfig;
use crate::core::process::SingBoxProcess;
use crate::error::VisheraError;
use crate::utils::constants::TUN_INTERFACE;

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
        let (connected, running, pid, interface, diagnostics) = match &state {
            ConnectionState::Connected { pid, interface } => {
                (true, true, Some(*pid), Some(interface.clone()), None)
            }
            ConnectionState::Connecting => {
                (false, false, None, None, Some("Connecting...".to_string()))
            }
            ConnectionState::Disconnecting => (
                false,
                false,
                None,
                None,
                Some("Disconnecting...".to_string()),
            ),
            ConnectionState::Error(msg) => (false, false, None, None, Some(msg.clone())),
            ConnectionState::Disconnected => (false, false, None, None, None),
        };

        VisheraStatus {
            running,
            pid,
            connected,
            interface,
            diagnostics,
            state,
        }
    }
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

pub struct VisheraManager {
    active_process: Arc<Mutex<Option<SingBoxProcess>>>,
    singbox_path: PathBuf,
    state: Arc<RwLock<ConnectionState>>,
    performance_metrics: Arc<PerformanceMetrics>,
}

impl VisheraManager {
    pub fn new(singbox_path: PathBuf) -> Self {
        Self {
            active_process: Arc::new(Mutex::new(None)),
            singbox_path,
            state: Arc::new(RwLock::new(ConnectionState::Disconnected)),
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

        // 1. Cleanup before start
        self.stop_internal().await;
        // Pause to let Wintun release interface (500ms is a safe bet for modern OS)
        tokio::time::sleep(Duration::from_millis(500)).await;
        self.nuke_zombies().await;

        // 2. State update
        {
            let mut w = self.state.write().await;
            *w = ConnectionState::Connecting;
        }

        // 3. Validation
        if !self.singbox_path.exists() {
            self.set_error("Binary not found").await;
            self.performance_metrics.record_failed_connection();
            return Err(VisheraError::SingBoxNotFound);
        }

        log::info!("🚀 Starting mode: {:?}", mode);

        // 4. DNS Pre-Resolve
        if let Err(e) = config.resolve_server_ip().await {
            log::warn!("⚠️ DNS Pre-resolve failed: {}, fallback to native", e);
        }

        config.set_routing_mode(mode);

        let json_config = match config.to_singbox_config().await {
            Ok(j) => j,
            Err(e) => {
                self.set_error(&e.to_string()).await;
                self.performance_metrics.record_failed_connection();
                return Err(e);
            }
        };

        // 5. RETRY LOOP
        // Attempt logic handles 'Stalled' processes now
        let max_retries = 3;
        let mut last_error = VisheraError::Other("Unknown start error".into());

        for attempt in 1..=max_retries {
            log::info!("🔄 Connection attempt {}/{}", attempt, max_retries);

            match SingBoxProcess::spawn(&json_config, &self.singbox_path).await {
                Ok(process) => {
                    let pid = process.pid;
                    log::info!("✅ Connected successfully! PID: {}", pid);
                    self.performance_metrics.record_successful_connection();

                    let mut proc_guard = self.active_process.lock().await;
                    *proc_guard = Some(process);

                    let new_state = ConnectionState::Connected {
                        pid,
                        interface: TUN_INTERFACE.to_string(),
                    };

                    let mut w = self.state.write().await;
                    *w = new_state.clone();

                    return Ok(new_state.into());
                }
                Err(e) => {
                    log::warn!(
                        "⚠️ Attempt {} failed: {}. Retrying logic triggered...",
                        attempt,
                        e
                    );
                    last_error = e;

                    self.nuke_zombies().await;

                    if attempt < max_retries {
                        // Increase backoff slightly more to ensure clearance
                        // Attempt 1 fails -> wait 1.5s -> Attempt 2
                        // Attempt 2 fails -> wait 3.0s -> Attempt 3
                        let backoff = attempt * 1500;
                        tokio::time::sleep(Duration::from_millis(backoff as u64)).await;
                    }
                }
            }
        }

        log::error!("❌ All connection attempts exhausted.");
        self.performance_metrics.record_failed_connection();
        self.set_error(&last_error.to_string()).await;
        Err(last_error)
    }

    pub async fn stop(&self) -> Result<VisheraStatus, VisheraError> {
        self.stop_internal().await;
        self.nuke_zombies().await;
        Ok(self.status().await)
    }

    async fn stop_internal(&self) {
        {
            let mut w = self.state.write().await;
            if let ConnectionState::Disconnected = *w {
            } else {
                *w = ConnectionState::Disconnecting;
            }
        }

        let mut proc_guard = self.active_process.lock().await;
        if let Some(proc) = proc_guard.take() {
            proc.stop().await;
        }

        let mut w = self.state.write().await;
        *w = ConnectionState::Disconnected;
    }

    async fn nuke_zombies(&self) {
        let binary_name = if cfg!(windows) {
            "sing-box.exe"
        } else {
            "sing-box"
        };

        let zombies_exist = tokio::task::spawn_blocking(move || {
            let mut sys = System::new_all();
            sys.refresh_processes();
            let mut count = 0;
            for (pid, process) in sys.processes() {
                if process.name().to_lowercase() == binary_name {
                    log::warn!("🧟 Found zombie PID {}. Terminating.", pid);
                    process.kill();
                    count += 1;
                }
            }
            if count > 0 && cfg!(windows) {
                let _ = std::process::Command::new("taskkill")
                    .arg("/F")
                    .arg("/IM")
                    .arg(binary_name)
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status();
            }
            count > 0
        })
        .await
        .unwrap_or(false);

        if zombies_exist {
            log::info!("⏳ Zombies cleared, waiting for OS cleanup...");
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }

    async fn set_error(&self, msg: &str) {
        let mut w = self.state.write().await;
        *w = ConnectionState::Error(msg.to_string());
    }

    pub async fn status(&self) -> VisheraStatus {
        let alive = {
            let proc_guard = self.active_process.lock().await;
            if let Some(p) = proc_guard.as_ref() {
                p.is_alive().await
            } else {
                false
            }
        };

        let state = self.state.read().await.clone();

        if let ConnectionState::Connected { .. } = state {
            if !alive {
                log::warn!("⚠️ Process died unexpectedly");
                let err_st = ConnectionState::Error("Process crashed".into());
                {
                    let mut w = self.state.write().await;
                    *w = err_st.clone();
                }
                return err_st.into();
            }
        }

        state.into()
    }

    pub async fn get_state(&self) -> ConnectionState {
        self.state.read().await.clone()
    }
    pub async fn get_performance_stats(&self) -> ConnectionStats {
        self.performance_metrics.get_stats()
    }
    pub async fn force_cleanup(&self) -> Result<(), VisheraError> {
        self.stop_internal().await;
        self.nuke_zombies().await;
        Ok(())
    }
}
