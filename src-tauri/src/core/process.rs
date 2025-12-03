// src/core/process.rs

use crate::error::VisheraError;
use crate::utils::constants::{HEALTH_CHECK_PORT, TUN_INTERFACE}; // Добавили TUN_INTERFACE
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::{Child, Command};
use tokio::sync::{Mutex, Notify};

#[derive(Debug)]
pub struct SingBoxProcess {
    child: Arc<Mutex<Option<Child>>>,
    pub pid: u32,
    stop_notify: Arc<Notify>,
}

impl SingBoxProcess {
    pub async fn spawn(config_json: &str, singbox_path: &PathBuf) -> Result<Self, VisheraError> {
        // 1. Проверки и запись конфига
        if !singbox_path.exists() {
            return Err(VisheraError::SingBoxNotFound);
        }
        let config_path = crate::get_app_data_file("singbox_config.json")?;
        std::fs::write(&config_path, config_json).map_err(VisheraError::IoError)?;

        // 2. Подготовка команды
        let mut cmd;

        #[cfg(windows)]
        {
            let mut std_cmd = std::process::Command::new(singbox_path);
            std_cmd
                .arg("run")
                .arg("-c")
                .arg(&config_path)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());

            std_cmd.env("GODEBUG", "asyncpreemptoff=1");
            std_cmd.env("ENABLE_DEPRECATED_TUN_ADDRESS_X", "true");
            std_cmd.env("ENABLE_DEPRECATED_DNS_FORMAT", "true");
            std_cmd.env("ENABLE_DEPRECATED_SPECIAL_OUTBOUNDS", "true");

            if !cfg!(debug_assertions) {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x08000000;
                std_cmd.creation_flags(CREATE_NO_WINDOW);
            }
            cmd = Command::from(std_cmd);
        }

        #[cfg(not(windows))]
        {
            cmd = Command::new(singbox_path);
            cmd.arg("run")
                .arg("-c")
                .arg(&config_path)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            cmd.env("GODEBUG", "asyncpreemptoff=1");
        }

        cmd.kill_on_drop(true);

        // 3. Запуск процесса
        let mut child = cmd
            .spawn()
            .map_err(|e| VisheraError::ProcessError(e.to_string()))?;
        let pid = child.id().unwrap_or(0);

        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| VisheraError::ProcessError("No stderr".into()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| VisheraError::ProcessError("No stdout".into()))?;

        let stop_notify = Arc::new(Notify::new());

        // 4. Мониторинг логов (Async Logging)
        let reader_err = BufReader::new(stderr);
        let reader_out = BufReader::new(stdout);

        let stop_n = stop_notify.clone();
        tokio::spawn(async move {
            let mut lines = reader_err.lines();
            loop {
                tokio::select! {
                    _ = stop_n.notified() => break,
                    res = lines.next_line() => {
                        if let Ok(Some(line)) = res {
                            if line.to_lowercase().contains("fatal") || line.to_lowercase().contains("panic") {
                                log::error!("[SB FATAL]: {}", line);
                            }
                        } else { break; }
                    }
                }
            }
        });

        let stop_n2 = stop_notify.clone();
        tokio::spawn(async move {
            let mut lines = reader_out.lines();
            loop {
                tokio::select! {
                    _ = stop_n2.notified() => break,
                    res = lines.next_line() => {
                        if let Ok(Some(_line)) = res {
                            // log::debug!("[SB OUT]: {}", _line);
                        } else { break; }
                    }
                }
            }
        });

        // 5. STAGE 1: ПРОВЕРКА TCP ПОРТА (Ядро запустилось)
        log::info!("⏳ Stage 1: Waiting for core readiness (PID: {})...", pid);

        let start_time = std::time::Instant::now();
        let mut core_ready = false;
        let check_addr = format!("127.0.0.1:{}", HEALTH_CHECK_PORT);

        while start_time.elapsed() < Duration::from_secs(10) {
            match child.try_wait() {
                Ok(Some(status)) => {
                    return Err(VisheraError::ProcessError(format!(
                        "Process died early: {:?}",
                        status
                    )));
                }
                Ok(None) => {
                    if TcpStream::connect(&check_addr).await.is_ok() {
                        core_ready = true;
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
                Err(e) => return Err(VisheraError::ProcessError(e.to_string())),
            }
        }

        if !core_ready {
            let _ = child.start_kill();
            return Err(VisheraError::ProcessError(
                "Startup Timeout: Core did not respond".into(),
            ));
        }

        // 6. STAGE 2: ПРОВЕРКА НАЛИЧИЯ ИНТЕРФЕЙСА (Драйвер загрузился)
        // Это критически важно для Windows, чтобы избежать ложного успеха при конфликте имен
        #[cfg(target_os = "windows")]
        {
            log::info!("⏳ Stage 2: Verifying TUN interface existence...");
            let mut tun_ready = false;
            let tun_timeout = std::time::Instant::now();

            // Даем еще 5 секунд на появление интерфейса в ipconfig
            while tun_timeout.elapsed() < Duration::from_secs(5) {
                // Используем ipconfig для проверки, так как это быстро и надежно
                let output = Command::new("ipconfig")
                    .creation_flags(0x08000000) // CREATE_NO_WINDOW
                    .output()
                    .await;

                if let Ok(out) = output {
                    let stdout_str = String::from_utf8_lossy(&out.stdout);
                    // Проверяем наличие имени интерфейса в выводе
                    if stdout_str.contains(TUN_INTERFACE) {
                        tun_ready = true;
                        break;
                    }
                }

                // Проверяем, не умер ли процесс во время ожидания адаптера
                if let Ok(Some(_)) = child.try_wait() {
                    return Err(VisheraError::ProcessError(
                        "Process died while creating TUN".into(),
                    ));
                }

                tokio::time::sleep(Duration::from_millis(250)).await;
            }

            if !tun_ready {
                log::warn!(
                    "❌ TUN interface '{}' did not appear! Possible zombie conflict.",
                    TUN_INTERFACE
                );
                let _ = child.start_kill();
                // Возвращаем ошибку, чтобы Manager запустил Retry Loop
                return Err(VisheraError::ProcessError(
                    "TUN Interface creation failed (Race Condition)".into(),
                ));
            }
        }

        log::info!(
            "✅ Connected successfully! (Time taken: {:?})",
            start_time.elapsed()
        );

        Ok(SingBoxProcess {
            child: Arc::new(Mutex::new(Some(child))),
            pid,
            stop_notify,
        })
    }

    pub async fn stop(&self) {
        self.stop_notify.notify_waiters();

        let mut child_guard = self.child.lock().await;
        if let Some(mut child) = child_guard.take() {
            let pid = self.pid;
            log::info!("🛑 Terminating process PID: {}", pid);

            #[cfg(windows)]
            {
                if let Err(e) = child.start_kill() {
                    log::warn!("Child kill command failed: {}", e);
                }
                let _ = tokio::time::timeout(Duration::from_secs(1), child.wait()).await;
            }

            #[cfg(not(windows))]
            {
                if let Err(e) = child.kill().await {
                    log::warn!("Graceful kill failed: {}", e);
                }
                let _ = tokio::time::timeout(Duration::from_millis(1000), child.wait()).await;
            }
        }
    }

    pub async fn is_alive(&self) -> bool {
        let mut guard = self.child.lock().await;
        if let Some(child) = guard.as_mut() {
            match child.try_wait() {
                Ok(None) => true,
                _ => false,
            }
        } else {
            false
        }
    }
}
