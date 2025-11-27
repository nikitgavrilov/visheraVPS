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
        // Канал возвращает Result для четкого определения ошибки
        let (ready_tx, ready_rx) = tokio::sync::oneshot::channel::<Result<(), String>>();
        let ready_tx_mutex = Arc::new(Mutex::new(Some(ready_tx)));

        // 4. Мониторинг логов
        let reader_err = BufReader::new(stderr);
        let reader_out = BufReader::new(stdout);

        let stop_n = stop_notify.clone();
        let r_tx_1 = ready_tx_mutex.clone();

        // LOG READER STDERR
        tokio::spawn(async move {
            let mut lines = reader_err.lines();
            loop {
                tokio::select! {
                    _ = stop_n.notified() => break,
                    res = lines.next_line() => {
                        if let Ok(Some(line)) = res {
                            let l = line.to_lowercase();
                            // Success Markers
                            if l.contains("started at visheratun") ||
                               (l.contains("tun") && l.contains("started")) ||
                               (l.contains("outbound/vless") && l.contains("tag"))
                            {
                                if let Some(tx) = r_tx_1.lock().await.take() {
                                    let _ = tx.send(Ok(()));
                                }
                            }
                            // Fatal Failure Markers - Мгновенная ошибка
                            if l.contains("fatal") || l.contains("panic") || l.contains("cannot create a file when that file already exists") {
                                log::error!("[SB FATAL]: {}", line);
                                if let Some(tx) = r_tx_1.lock().await.take() {
                                    let _ = tx.send(Err(format!("Startup Fatal: {}", line)));
                                }
                            }
                        } else { break; }
                    }
                }
            }
        });

        let stop_n2 = stop_notify.clone();
        let r_tx_2 = ready_tx_mutex.clone();

        // LOG READER STDOUT
        tokio::spawn(async move {
            let mut lines = reader_out.lines();
            loop {
                tokio::select! {
                    _ = stop_n2.notified() => break,
                    res = lines.next_line() => {
                        if let Ok(Some(line)) = res {
                            let l = line.to_lowercase();
                            if l.contains("started at visheratun") || (l.contains("tun") && l.contains("started")) {
                                if let Some(tx) = r_tx_2.lock().await.take() { let _ = tx.send(Ok(())); }
                            }
                            if l.contains("fatal") || l.contains("panic") {
                                log::error!("[SB FATAL OUT]: {}", line);
                                if let Some(tx) = r_tx_2.lock().await.take() {
                                    let _ = tx.send(Err(format!("Startup Fatal: {}", line)));
                                }
                            }
                        } else { break; }
                    }
                }
            }
        });

        // 5. СТРОГАЯ ПРОВЕРКА ЗАПУСКА
        // Убрали "Assume success". Если логи не пришли за 6 секунд - это ошибка.
        log::info!("⏳ Waiting for process readiness (PID: {})...", pid);
        tokio::select! {
            res = ready_rx => {
                match res {
                    Ok(Ok(_)) => {
                        log::info!("✅ Sing-box TUN interface ready signal received");
                    }
                    Ok(Err(e)) => {
                         log::error!("❌ Startup aborted by FATAL log: {}", e);
                         let _ = child.start_kill();
                         return Err(VisheraError::ProcessError(e));
                    }
                    Err(_) => {
                         log::warn!("⚠️ Internal log channel error");
                         let _ = child.start_kill();
                         return Err(VisheraError::ProcessError("Internal Error".into()));
                    }
                }
            }
            // Увеличили чуть-чуть таймаут (6 сек), чтобы дать шанс на медленных ПК
            _ = tokio::time::sleep(Duration::from_secs(6)) => {
                log::warn!("⚠️ Log Timeout (6s). Checking process state...");

                // Проверяем, жив ли процесс.
                let is_alive = match child.try_wait() {
                    Ok(None) => true,
                    _ => false,
                };

                if is_alive {
                    // ВАЖНОЕ ИЗМЕНЕНИЕ:
                    // Если процесс жив, но молчит - скорее всего он завис в ожидании драйвера (race condition).
                    // Мы ДОЛЖНЫ его убить и вернуть ошибку, чтобы Manager запустил Retry.
                    // Если мы вернем OK - мы получим "Ложно-положительный" коннект.
                    log::warn!("❌ Process is alive but hung/silent. Killing to trigger Retry.");
                    let _ = child.start_kill();
                    return Err(VisheraError::ProcessError("Startup Stalled (Race Condition)".into()));
                } else {
                    log::error!("❌ Process died without fatal log.");
                    return Err(VisheraError::ProcessError("Startup Failed (Process died)".into()));
                }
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
