// src/core/process.rs

use crate::error::VisheraError;
use crate::utils::constants::HEALTH_CHECK_PORT;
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

        // Забираем пайпы логов
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| VisheraError::ProcessError("No stderr".into()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| VisheraError::ProcessError("No stdout".into()))?;

        // Механизм остановки для лог-ридеров
        let stop_notify = Arc::new(Notify::new());

        // 4. Мониторинг логов (Async Logging)
        // Логи больше НЕ отвечают за статус успеха. Они просто пишутся в консоль для отладки.
        let reader_err = BufReader::new(stderr);
        let reader_out = BufReader::new(stdout);

        let stop_n = stop_notify.clone();
        // LOG READER STDERR
        tokio::spawn(async move {
            let mut lines = reader_err.lines();
            loop {
                tokio::select! {
                    _ = stop_n.notified() => break,
                    res = lines.next_line() => {
                        if let Ok(Some(line)) = res {
                            // Просто логируем, не анализируем на успех
                            if line.to_lowercase().contains("fatal") || line.to_lowercase().contains("panic") {
                                log::error!("[SB FATAL]: {}", line);
                            }
                        } else { break; }
                    }
                }
            }
        });

        let stop_n2 = stop_notify.clone();
        // LOG READER STDOUT
        tokio::spawn(async move {
            let mut lines = reader_out.lines();
            loop {
                tokio::select! {
                    _ = stop_n2.notified() => break,
                    res = lines.next_line() => {
                        if let Ok(Some(_line)) = res {
                            // Можно включить debug логгирование если нужно
                            // log::debug!("[SB OUT]: {}", _line);
                        } else { break; }
                    }
                }
            }
        });

        // 5. НОВЫЙ МЕТОД ПРОВЕРКИ СТАРТА: TCP CONNECT
        // Вместо ожидания логов, стучимся в порт. Это мгновенно и надежно.
        log::info!(
            "⏳ Waiting for process readiness (PID: {}) via Port Check...",
            pid
        );

        let start_time = std::time::Instant::now();
        let mut is_ready = false;
        let check_addr = format!("127.0.0.1:{}", HEALTH_CHECK_PORT);

        // Даем 15 секунд на старт (для медленных Win10 это важно, хотя обычно порт открывается за <1с)
        while start_time.elapsed() < Duration::from_secs(15) {
            // 5.1 Проверяем, не умер ли процесс
            match child.try_wait() {
                Ok(Some(status)) => {
                    log::error!("❌ Process exited early with code: {:?}", status);
                    return Err(VisheraError::ProcessError(format!(
                        "Process died unexpectedly: {:?}",
                        status
                    )));
                }
                Ok(None) => {
                    // Процесс жив, пробуем подключиться к порту
                    match TcpStream::connect(&check_addr).await {
                        Ok(_) => {
                            log::info!(
                                "⚡ Sing-box port {} is open via TCP. Core is ready!",
                                HEALTH_CHECK_PORT
                            );
                            is_ready = true;
                            break;
                        }
                        Err(_) => {
                            // Порт еще закрыт, ждем
                            tokio::time::sleep(Duration::from_millis(100)).await;
                        }
                    }
                }
                Err(e) => {
                    log::error!("Error checking process status: {}", e);
                    return Err(VisheraError::ProcessError(e.to_string()));
                }
            }
        }

        if !is_ready {
            log::error!(
                "❌ Startup Timeout. Port {} did not open in time.",
                HEALTH_CHECK_PORT
            );
            let _ = child.start_kill();
            return Err(VisheraError::ProcessError(
                "Startup Timeout (Port Check Failed)".into(),
            ));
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
