use serde::Serialize;
use std::path::PathBuf;
use std::sync::Arc;
use sysinfo::{Pid, System};
use tokio::sync::Mutex;

use crate::core::RoutingMode;
use crate::core::SingBoxProcess;
use crate::core::VisheraConfig;
use crate::core::VisheraError;
use crate::core::TUN_INTERFACE;

#[derive(Debug, Clone, Serialize)]
pub struct VisheraStatus {
    pub running: bool,
    pub pid: Option<u32>,
    pub connected: bool,
    pub interface: Option<String>,
    pub diagnostics: Option<String>,
}

#[derive(Debug)]
pub struct VisheraManager {
    process: Arc<Mutex<Option<SingBoxProcess>>>,
    singbox_path: PathBuf,
}

impl VisheraManager {
    pub fn new(singbox_path: PathBuf) -> Self {
        Self {
            process: Arc::new(Mutex::new(None)),
            singbox_path,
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
        let mut guard = self.process.lock().await;

        // Защита от множественных подключений
        if let Some(process) = guard.as_ref() {
            if process.is_running().await {
                log::warn!("Process is already running, returning current status");
                return Ok(VisheraStatus {
                    running: true,
                    pid: process.id(),
                    connected: true,
                    interface: Some(TUN_INTERFACE.to_string()),
                    diagnostics: Some("Already running".to_string()),
                });
            } else {
                // Очищаем мертвый процесс
                *guard = None;
            }
        }

        log::info!("Starting Vishera with routing mode: {:?}", mode);
        config.set_routing_mode(mode);

        let config_json = config.to_singbox_config().await?;

        // ИСПРАВЛЕНО: Безопасный путь для debug конфига
        std::fs::write(crate::get_app_data_file("debug_config.json")?, &config_json)?;
        log::info!("Configuration saved to debug_config.json");

        log::debug!("Spawning sing-box process from: {:?}", self.singbox_path);

        // Проверяем существование файла sing-box
        if !self.singbox_path.exists() {
            log::error!("Sing-box executable not found at: {:?}", self.singbox_path);
            return Err(VisheraError::SingBoxNotFound);
        }

        let process = match SingBoxProcess::spawn(&config_json, &self.singbox_path).await {
            Ok(process) => process,
            Err(e) => {
                log::error!("Failed to spawn sing-box process: {}", e);
                return Err(e);
            }
        };
        let pid = process.id();

        // Даем процессу время на запуск
        log::debug!("Waiting for process to initialize...");
        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;

        // Проверяем, запустился ли процесс
        if !process.is_running().await {
            let error_msg = "Process failed to start or exited immediately".to_string();
            log::error!("{}", error_msg);
            return Err(VisheraError::ProcessError(error_msg));
        }

        *guard = Some(process);

        log::info!("Vishera started successfully with PID: {:?}", pid);

        Ok(VisheraStatus {
            running: true,
            pid,
            connected: true,
            interface: Some(TUN_INTERFACE.to_string()),
            diagnostics: None,
        })
    }

    pub async fn stop(&self) -> Result<VisheraStatus, VisheraError> {
        let mut guard = self.process.lock().await;

        match guard.take() {
            Some(mut process) => {
                log::info!("Stopping sing-box process...");

                // Используем безопасное завершение
                if let Err(e) = process.safe_shutdown().await {
                    log::warn!("Safe shutdown failed, forcing kill: {}", e);
                    process.kill().await?;
                }

                // Даем время системе освободить ресурсы
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

                // ИСПРАВЛЕНО: Безопасный путь для PID файла
                let pid_path = crate::get_app_data_file("vishera.pid")?;
                if pid_path.exists() {
                    let _ = std::fs::remove_file(pid_path);
                }

                Ok(VisheraStatus {
                    running: false,
                    pid: None,
                    connected: false,
                    interface: None,
                    diagnostics: None,
                })
            }
            None => {
                log::warn!("No running process found to stop");
                Err(VisheraError::NotRunning)
            }
        }
    }

    pub async fn status(&self) -> VisheraStatus {
        let guard = self.process.lock().await;

        match guard.as_ref() {
            Some(process) => {
                let running = process.is_running().await;
                let pid = process.id();

                // Дополнительная проверка через системные утилиты
                let detailed_running = if running {
                    true
                } else {
                    // Проверяем через системные инструменты
                    let sys = System::new_all();
                    pid.map(|p| sys.process(Pid::from(p as usize)).is_some())
                        .unwrap_or(false)
                };

                VisheraStatus {
                    running: detailed_running,
                    pid,
                    connected: detailed_running,
                    interface: if detailed_running {
                        Some(TUN_INTERFACE.to_string())
                    } else {
                        None
                    },
                    diagnostics: if !detailed_running && running {
                        Some("Process marked as running but not found in system".to_string())
                    } else {
                        None
                    },
                }
            }
            None => VisheraStatus {
                running: false,
                pid: None,
                connected: false,
                interface: None,
                diagnostics: Some("No process managed".to_string()),
            },
        }
    }
}
