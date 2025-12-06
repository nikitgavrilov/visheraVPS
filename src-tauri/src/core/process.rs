// src/core/process.rs

use crate::error::VisheraError;
use crate::services::singbox_api::SingBoxClient;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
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
        if !singbox_path.exists() {
            return Err(VisheraError::SingBoxNotFound);
        }

        // 1. Запись конфига
        let config_path = crate::get_app_data_file("singbox_config.json")?;
        if let Err(e) = std::fs::write(&config_path, config_json) {
            return Err(VisheraError::IoError(e));
        }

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

            // Оптимизация для Windows (убираем мигание консоли и тюним GC)
            std_cmd.env("GODEBUG", "asyncpreemptoff=1");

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
        }

        cmd.kill_on_drop(true);

        // 3. Старт процесса
        let mut child = cmd
            .spawn()
            .map_err(|e| VisheraError::ProcessError(e.to_string()))?;
        let pid = child.id().unwrap_or(0);

        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| VisheraError::ProcessError("No stdout".into()))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| VisheraError::ProcessError("No stderr".into()))?;

        // Флаг фатальной ошибки при старте
        let has_startup_error = Arc::new(AtomicBool::new(false));
        let startup_err_msg = Arc::new(Mutex::new(String::new()));

        let stop_notify = Arc::new(Notify::new());

        // 4. Умный мониторинг логов (без блокировки)
        let reader_out = BufReader::new(stdout);
        let reader_err = BufReader::new(stderr);

        // STDOUT Watcher
        let sn_out = stop_notify.clone();
        tokio::spawn(async move {
            let mut lines = reader_out.lines();
            loop {
                tokio::select! {
                    _ = sn_out.notified() => break,
                    res = lines.next_line() => {
                        match res {
                            Ok(Some(_line)) => {
                                // Можно раскомментировать для отладки
                                // log::debug!("[SB]: {}", _line);
                            },
                            _ => break,
                        }
                    }
                }
            }
        });

        // STDERR Watcher (Ловим панику или фатальные ошибки ядра)
        let sn_err = stop_notify.clone();
        let has_err_clone = has_startup_error.clone();
        let msg_clone = startup_err_msg.clone();

        tokio::spawn(async move {
            let mut lines = reader_err.lines();
            loop {
                tokio::select! {
                    _ = sn_err.notified() => break,
                    res = lines.next_line() => {
                        match res {
                            Ok(Some(line)) => {
                                let lower = line.to_lowercase();
                                if lower.contains("fatal") || lower.contains("panic") || lower.contains("error") {
                                    log::error!("[SB ERROR]: {}", line);
                                    // Сохраняем ошибку, чтобы вернуть её пользователю
                                    has_err_clone.store(true, Ordering::SeqCst);
                                    let mut guard = msg_clone.lock().await;
                                    *guard = line;
                                }
                            },
                            _ => break,
                        }
                    }
                }
            }
        });

        // 5. STAGE 1 (API Based Check): Ждем ответа от API или смерти процесса

        log::info!("⏳ Connecting to core API (PID: {})...", pid);
        let start_time = std::time::Instant::now();
        let api_client = SingBoxClient::new();
        let mut success = false;

        // Ждем до 5 секунд
        for _ in 0..50 {
            // А. Проверка жизни процесса
            match child.try_wait() {
                Ok(Some(status)) => {
                    // Процесс умер сам
                    return Err(VisheraError::ProcessError(format!(
                        "Core exited early: {:?}",
                        status
                    )));
                }
                Ok(None) => {
                    // Б. Проверка на фатальные логи
                    if has_startup_error.load(Ordering::SeqCst) {
                        let _ = child.start_kill();
                        let msg = startup_err_msg.lock().await;
                        return Err(VisheraError::ProcessError(format!("Core failed: {}", msg)));
                    }

                    // В. Проверка API (Главный критерий успеха)
                    if api_client.health_check().await {
                        success = true;
                        break;
                    }
                }
                Err(e) => return Err(VisheraError::ProcessError(e.to_string())),
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }

        if !success {
            let _ = child.start_kill();
            return Err(VisheraError::ProcessError(
                "Connection timeout: Core API did not respond".into(),
            ));
        }

        log::info!("✅ Core API Ready in {:?}!", start_time.elapsed());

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
            log::info!("🛑 Stopping core PID: {}", self.pid);

            #[cfg(windows)]
            {
                // На Windows важно делать kill, чтобы драйвер TUN гарантированно отпустило
                let _ = child.start_kill();
            }
            #[cfg(not(windows))]
            {
                let _ = child.kill().await;
            }

            // Ждем завершения, чтобы не плодить зомби
            let _ = tokio::time::timeout(Duration::from_secs(2), child.wait()).await;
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
