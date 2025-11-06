// src/core/vishera.rs
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;
use serde::Serialize;

use crate::core::VisheraError;
use crate::core::VisheraConfig;
use crate::core::RoutingMode;
use crate::core::SingBoxProcess;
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

    pub async fn start(&self, mut config: VisheraConfig, mode: RoutingMode) -> Result<VisheraStatus, VisheraError> {
        let mut guard = self.process.lock().await;
        
        // Проверяем, не запущен ли уже процесс
        if let Some(process) = guard.as_ref() {
            if process.is_running().await {
                log::warn!("Process is already running, stopping it first");
                // Останавливаем предыдущий процесс перед запуском нового
                drop(guard); // Освобождаем блокировку перед остановкой
                self.stop().await?;
                // Снова получаем блокировку для запуска нового процесса
                guard = self.process.lock().await;
            } else {
                // Очищаем мертвый процесс
                *guard = None;
            }
        }

        log::info!("Starting Vishera with routing mode: {:?}", mode);
        config.set_routing_mode(mode);
        
        let config_json = config.to_singbox_config().await?;
        
        std::fs::write("debug_config.json", &config_json)?;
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
            let diagnostics = process.get_diagnostics().await;
            log::error!("Process failed to start. Diagnostics: {}", diagnostics);
            return Err(VisheraError::ProcessError(format!("Process failed to start: {}", diagnostics)));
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
                process.kill().await?;
                
                if std::path::Path::new("vishera.pid").exists() {
                    let _ = std::fs::remove_file("vishera.pid");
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
                let diagnostics = if !running {
                    Some(process.get_diagnostics().await)
                } else {
                    None
                };
                
                VisheraStatus {
                    running,
                    pid: process.id(),
                    connected: running,
                    interface: if running { Some(TUN_INTERFACE.to_string()) } else { None },
                    diagnostics,
                }
            }
            None => {
                VisheraStatus {
                    running: false,
                    pid: None,
                    connected: false,
                    interface: None,
                    diagnostics: Some("No process managed".to_string()),
                }
            }
        }
    }
}