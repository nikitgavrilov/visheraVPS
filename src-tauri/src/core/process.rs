use crate::core::VisheraError;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use sysinfo::{Pid, System};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::Mutex;

#[derive(Debug)]
pub struct SingBoxProcess {
    child: Arc<Mutex<Option<tokio::process::Child>>>,
    pub pid: u32,
    #[allow(dead_code)]
    stderr_data: Arc<Mutex<String>>,
    #[allow(dead_code)]
    stdout_data: Arc<Mutex<String>>,
    running: Arc<Mutex<bool>>,
    state: Arc<Mutex<ProcessState>>,
}

// Добавляем реализацию Clone для SingBoxProcess
impl Clone for SingBoxProcess {
    fn clone(&self) -> Self {
        Self {
            child: Arc::clone(&self.child),
            pid: self.pid,
            stderr_data: Arc::clone(&self.stderr_data),
            stdout_data: Arc::clone(&self.stdout_data),
            running: Arc::clone(&self.running),
            state: Arc::clone(&self.state),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProcessState {
    Starting,
    Running,
    Stopping,
    Stopped,
    Error(String),
}

impl SingBoxProcess {
    pub async fn spawn(config_json: &str, singbox_path: &PathBuf) -> Result<Self, VisheraError> {
        log::info!("Starting sing-box process from: {:?}", singbox_path);

        if !singbox_path.exists() {
            log::error!("Sing-box executable not found at: {:?}", singbox_path);
            return Err(VisheraError::SingBoxNotFound);
        }

        let config_path = crate::get_app_data_file("singbox_config.json").map_err(|e| {
            log::error!("Failed to get config path: {}", e);
            VisheraError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e))
        })?;

        std::fs::write(&config_path, config_json).map_err(|e| {
            log::error!("Failed to write config: {}", e);
            VisheraError::IoError(e)
        })?;

        log::debug!("Config written to: {:?}", config_path);

        let mut cmd;

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;

            let mut std_cmd = std::process::Command::new(singbox_path);
            std_cmd
                .arg("run")
                .arg("-c")
                .arg(&config_path)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());

            if !cfg!(debug_assertions) {
                std_cmd.creation_flags(CREATE_NO_WINDOW);
                log::debug!("✅ Window hidden for sing-box process (release mode)");
            } else {
                log::debug!("🔧 Debug mode - sing-box window visible");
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

        // ДОБАВИМ параметры для стабильности сети
        cmd.env("ENABLE_DEPRECATED_TUN_ADDRESS_X", "true");
        cmd.env("ENABLE_DEPRECATED_DNS_FORMAT", "true");
        cmd.env("ENABLE_DEPRECATED_SPECIAL_OUTBOUNDS", "true");
        cmd.env("GODEBUG", "asyncpreemptoff=1"); // Уменьшаем прерывания для сетевых операций

        log::debug!("Command: {:?}", cmd);

        let mut child = cmd.spawn().map_err(|e| {
            log::error!("Failed to spawn sing-box: {}", e);
            if e.kind() == std::io::ErrorKind::NotFound {
                VisheraError::SingBoxNotFound
            } else {
                VisheraError::ProcessError(format!("Failed to spawn: {}", e))
            }
        })?;

        let pid = child.id().unwrap_or(0);
        log::info!("Sing-box started with PID: {}", pid);

        let stderr_data = Arc::new(Mutex::new(String::new()));
        let stdout_data = Arc::new(Mutex::new(String::new()));
        let running = Arc::new(Mutex::new(true));
        let state = Arc::new(Mutex::new(ProcessState::Starting));

        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| VisheraError::ProcessError("Failed to capture stderr".to_string()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| VisheraError::ProcessError("Failed to capture stdout".to_string()))?;

        let child_arc = Arc::new(Mutex::new(Some(child)));

        // УЛУЧШИМ обработку stderr - различаем типы ошибок
        let stderr_data_clone = Arc::clone(&stderr_data);
        tokio::spawn(async move {
            let mut reader = BufReader::new(stderr);
            let mut line = String::new();
            let mut network_error_count = 0;

            while let Ok(n) = reader.read_line(&mut line).await {
                if n == 0 {
                    break;
                }
                let trimmed_line = line.trim();

                // КЛАССИФИЦИРУЕМ ошибки
                if trimmed_line.to_lowercase().contains("error") {
                    if trimmed_line.contains("forcibly closed by the remote host") {
                        network_error_count += 1;
                        log::warn!("🌐 Network error (remote host closed): {}", trimmed_line);
                    } else if trimmed_line.contains("i/o timeout") {
                        network_error_count += 1;
                        log::warn!("⏱️ Network timeout: {}", trimmed_line);
                    } else if trimmed_line.contains("connection refused") {
                        network_error_count += 1;
                        log::warn!("🚫 Connection refused: {}", trimmed_line);
                    } else {
                        log::error!("Sing-box error: {}", trimmed_line);
                    }

                    // Если много сетевых ошибок подряд - это может быть проблемой сервера
                    if network_error_count > 3 {
                        log::warn!(
                            "🔴 Multiple network errors detected - server might be unstable"
                        );
                    }
                } else if trimmed_line.contains("started") || trimmed_line.contains("ready") {
                    log::info!("✅ Sing-box: {}", trimmed_line);
                    network_error_count = 0; // сбрасываем счетчик при успешных сообщениях
                } else {
                    log::debug!("Sing-box stderr: {}", trimmed_line);
                }

                let mut data = stderr_data_clone.lock().await;
                data.push_str(&line);
                line.clear();
            }
            log::warn!("Sing-box stderr stream closed");
        });

        // Захватываем stdout для логирования
        let stdout_data_clone = Arc::clone(&stdout_data);
        tokio::spawn(async move {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();

            while let Ok(n) = reader.read_line(&mut line).await {
                if n == 0 {
                    break;
                }
                let trimmed_line = line.trim();

                // Логируем важные сообщения
                if trimmed_line.contains("started") || trimmed_line.contains("ready") {
                    log::info!("✅ Sing-box: {}", trimmed_line);
                } else {
                    log::debug!("Sing-box stdout: {}", trimmed_line);
                }

                let mut data = stdout_data_clone.lock().await;
                data.push_str(&line);
                line.clear();
            }
            log::warn!("Sing-box stdout stream closed");
        });

        // УВЕЛИЧИМ время ожидания инициализации до 8 секунд для стабильности
        log::info!("⏳ Waiting for sing-box process to initialize (8 seconds)...");
        tokio::time::sleep(tokio::time::Duration::from_secs(8)).await;

        // Обновляем состояние после запуска
        {
            let mut state_guard = state.lock().await;

            // Проверяем, работает ли процесс через системные инструменты
            let process_exists = tokio::task::spawn_blocking({
                let pid = pid;
                move || {
                    let sys = System::new_all();
                    sys.process(Pid::from(pid as usize)).is_some()
                }
            })
            .await
            .map_err(|e| VisheraError::ProcessError(format!("Task failed: {}", e)))?;

            if !process_exists {
                *state_guard = ProcessState::Error(
                    "Process failed to start or exited immediately".to_string(),
                );
                let error_msg = format!("Process with PID {} does not exist after startup", pid);
                log::error!("{}", error_msg);
                return Err(VisheraError::ProcessError(error_msg));
            } else {
                *state_guard = ProcessState::Running;
                log::info!("✅ Sing-box process is running successfully (PID: {})", pid);
            }
        }

        Ok(SingBoxProcess {
            child: child_arc,
            pid,
            stderr_data,
            stdout_data,
            running,
            state,
        })
    }

    pub async fn kill(&mut self) -> Result<(), VisheraError> {
        let (child, should_kill) = {
            let mut state_guard = self.state.lock().await;
            let running_guard = self.running.lock().await;

            if !*running_guard
                || *state_guard == ProcessState::Stopping
                || *state_guard == ProcessState::Stopped
            {
                return Ok(());
            }

            *state_guard = ProcessState::Stopping;

            let mut child_guard = self.child.lock().await;
            (child_guard.take(), true)
        };

        if should_kill {
            log::info!("Stopping sing-box process PID: {}", self.pid);

            if self.pid == 0 {
                log::warn!("No valid PID to kill");
                return Ok(());
            }

            if let Some(mut child) = child {
                log::debug!("Attempting to kill process via child.kill()...");

                if let Err(e) = child.kill().await {
                    log::warn!("Failed to kill process via child.kill(): {}", e);
                    self.kill_with_system_tools().await;
                } else {
                    match tokio::time::timeout(tokio::time::Duration::from_secs(5), child.wait())
                        .await
                    {
                        Ok(Ok(status)) => {
                            log::info!("Process exited with status: {}", status);
                        }
                        Ok(Err(e)) => {
                            log::warn!("Error waiting for process: {}", e);
                        }
                        Err(_) => {
                            log::warn!("Timeout waiting for process to exit");
                            self.kill_with_system_tools().await;
                        }
                    }
                }
            } else {
                log::warn!("No child process found to kill");
                self.kill_with_system_tools().await;
            }

            {
                let mut running_guard = self.running.lock().await;
                let mut state_guard = self.state.lock().await;
                *running_guard = false;
                *state_guard = ProcessState::Stopped;
            }
        }

        Ok(())
    }

    pub async fn safe_shutdown(&mut self) -> Result<(), VisheraError> {
        let (child, should_shutdown) = {
            let mut state_guard = self.state.lock().await;
            let running_guard = self.running.lock().await;

            if !*running_guard
                || *state_guard == ProcessState::Stopping
                || *state_guard == ProcessState::Stopped
            {
                return Ok(());
            }

            *state_guard = ProcessState::Stopping;

            let mut child_guard = self.child.lock().await;
            (child_guard.take(), true)
        };

        if should_shutdown {
            log::info!("Safe shutdown of sing-box process PID: {}", self.pid);

            if let Some(mut child) = child {
                // Попробуем мягкое завершение сначала
                log::debug!("Attempting graceful shutdown...");

                #[cfg(unix)]
                {
                    use nix::sys::signal::{kill, Signal};
                    use nix::unistd::Pid;

                    if let Ok(_) = kill(Pid::from(self.pid as i32), Signal::SIGTERM) {
                        match tokio::time::timeout(
                            tokio::time::Duration::from_secs(3),
                            child.wait(),
                        )
                        .await
                        {
                            Ok(Ok(status)) => {
                                log::info!("Process exited gracefully with status: {}", status);

                                let mut running_guard = self.running.lock().await;
                                let mut state_guard = self.state.lock().await;
                                *running_guard = false;
                                *state_guard = ProcessState::Stopped;

                                return Ok(());
                            }
                            _ => {
                                log::warn!("Graceful shutdown failed, forcing kill");
                            }
                        }
                    }
                }

                // Принудительное завершение
                if let Err(e) = child.kill().await {
                    log::warn!("Failed to kill process via child.kill(): {}", e);
                    self.kill_with_system_tools().await;
                } else {
                    match tokio::time::timeout(tokio::time::Duration::from_secs(5), child.wait())
                        .await
                    {
                        Ok(Ok(status)) => {
                            log::info!("Process killed successfully, status: {}", status);
                        }
                        Ok(Err(e)) => {
                            log::warn!("Error waiting for process: {}", e);
                        }
                        Err(_) => {
                            log::warn!("Timeout waiting for process to exit");
                            self.kill_with_system_tools().await;
                        }
                    }
                }
            }

            {
                let mut running_guard = self.running.lock().await;
                let mut state_guard = self.state.lock().await;
                *running_guard = false;
                *state_guard = ProcessState::Stopped;
            }
        }

        Ok(())
    }

    async fn kill_with_system_tools(&self) {
        let pid = self.pid;

        // Выносим тяжелые системные операции в blocking task
        let sys_kill_result = tokio::task::spawn_blocking(move || {
            let sys = System::new_all();
            if let Some(process) = sys.process(Pid::from(pid as usize)) {
                process.kill();
                // Убиваем дочерние процессы
                for (_child_pid, child_process) in sys.processes() {
                    if child_process.parent() == Some(Pid::from(pid as usize)) {
                        child_process.kill();
                    }
                }
                true
            } else {
                false
            }
        })
        .await;

        if let Ok(true) = sys_kill_result {
            log::info!("Process killed via system tools");
        }

        #[cfg(windows)]
        {
            let pid_str = pid.to_string();
            let output = tokio::process::Command::new("taskkill")
                .arg("/PID")
                .arg(&pid_str)
                .arg("/T")
                .arg("/F")
                .output()
                .await;

            if let Ok(output) = output {
                if output.status.success() {
                    log::info!("Process killed via taskkill");
                } else {
                    log::warn!(
                        "taskkill failed: {}",
                        String::from_utf8_lossy(&output.stderr)
                    );
                }
            }
        }

        #[cfg(not(windows))]
        {
            let pid_str = pid.to_string();

            // Сначала убиваем дочерние процессы
            let _ = tokio::process::Command::new("pkill")
                .arg("-P")
                .arg(&pid_str)
                .output()
                .await;

            // Затем родительский процесс
            let output = tokio::process::Command::new("kill")
                .arg("-9")
                .arg(&pid_str)
                .output()
                .await;

            if let Ok(output) = output {
                if output.status.success() {
                    log::info!("Process killed via kill -9");
                } else {
                    log::warn!("kill failed: {}", String::from_utf8_lossy(&output.stderr));
                }
            }
        }
    }

    pub fn id(&self) -> Option<u32> {
        if self.pid == 0 {
            None
        } else {
            Some(self.pid)
        }
    }

    pub async fn is_running(&self) -> bool {
        let state_guard = self.state.lock().await;
        match *state_guard {
            ProcessState::Running => {
                // Двойная проверка через системные инструменты
                let pid = self.pid;
                if pid == 0 {
                    return false;
                }

                let system_check = tokio::task::spawn_blocking(move || {
                    let sys = System::new_all();
                    sys.process(Pid::from(pid as usize)).is_some()
                })
                .await;

                system_check.unwrap_or(false)
            }
            _ => false,
        }
    }

    pub async fn get_state(&self) -> ProcessState {
        let state_guard = self.state.lock().await;
        state_guard.clone()
    }
}

impl Drop for SingBoxProcess {
    fn drop(&mut self) {
        log::debug!("SingBoxProcess dropped, PID: {}", self.pid);
    }
}
