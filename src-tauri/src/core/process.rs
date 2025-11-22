// src/core/process.rs
use crate::error::VisheraError;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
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
        let (ready_tx, ready_rx) = tokio::sync::oneshot::channel();
        let ready_tx_mutex = Arc::new(Mutex::new(Some(ready_tx)));

        // 4. Мониторинг логов (Запускаем напрямую, убрано unused closure spawn_monitor)
        let reader_err = BufReader::new(stderr);
        let reader_out = BufReader::new(stdout);

        let stop_n = stop_notify.clone();
        let r_tx_1 = ready_tx_mutex.clone();

        tokio::spawn(async move {
            let mut lines = reader_err.lines();
            loop {
                tokio::select! {
                    _ = stop_n.notified() => break,
                    res = lines.next_line() => {
                        if let Ok(Some(line)) = res {
                            let l = line.to_lowercase();
                            if l.contains("started at visheratun") || (l.contains("tun") && l.contains("started")) {
                                if let Some(tx) = r_tx_1.lock().await.take() { let _ = tx.send(()); }
                            }
                            if l.contains("fatal") || l.contains("panic") { log::error!("[SB ERROR]: {}", line); }
                        } else { break; }
                    }
                }
            }
        });

        let stop_n2 = stop_notify.clone();
        let r_tx_2 = ready_tx_mutex.clone();

        tokio::spawn(async move {
            let mut lines = reader_out.lines();
            loop {
                tokio::select! {
                    _ = stop_n2.notified() => break,
                    res = lines.next_line() => {
                        if let Ok(Some(line)) = res {
                            let l = line.to_lowercase();
                            if l.contains("started at visheratun") || (l.contains("tun") && l.contains("started")) {
                                if let Some(tx) = r_tx_2.lock().await.take() { let _ = tx.send(()); }
                            }
                        } else { break; }
                    }
                }
            }
        });

        // 5. Ожидание готовности (8 сек максимум)
        log::info!("⏳ Waiting for process readiness...");
        tokio::select! {
            _ = ready_rx => {
                log::info!("✅ Sing-box TUN interface ready (PID: {})", pid);
            }
            _ = tokio::time::sleep(Duration::from_secs(8)) => {
                log::error!("❌ Timeout waiting for TUN initialization");
                let _ = child.start_kill();
                return Err(VisheraError::ProcessError("TUN init timeout".into()));
            }
        }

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

            if let Err(e) = child.kill().await {
                log::warn!("Graceful kill failed: {}, attempting cleanup", e);
            }

            // Ожидание освобождения ресурсов ядра (важно для Wintun)
            match tokio::time::timeout(Duration::from_millis(2000), child.wait()).await {
                Ok(_) => log::debug!("Process exited cleanly"),
                Err(_) => {
                    log::warn!("Timeout waiting for exit, force killing system-wide");
                    self.force_kill_system(pid);
                }
            }
        }
    }

    fn force_kill_system(&self, pid: u32) {
        if pid == 0 {
            return;
        }
        #[cfg(windows)]
        {
            let _ = std::process::Command::new("taskkill")
                .arg("/PID")
                .arg(pid.to_string())
                .arg("/F")
                .arg("/T")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
        }
        #[cfg(not(windows))]
        {
            let _ = std::process::Command::new("kill")
                .arg("-9")
                .arg(pid.to_string())
                .spawn();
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
