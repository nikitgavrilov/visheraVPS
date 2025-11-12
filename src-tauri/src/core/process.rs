// src-tauri/src/core/process.rs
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
    ready_signal: Arc<Mutex<Option<tokio::sync::oneshot::Sender<()>>>>,
    cancellation_token: Arc<Mutex<bool>>, // Простая замена CancellationToken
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
            ready_signal: Arc::clone(&self.ready_signal),
            cancellation_token: Arc::clone(&self.cancellation_token),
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
        let (ready_tx, ready_rx) = tokio::sync::oneshot::channel();
        let ready_signal = Arc::new(Mutex::new(Some(ready_tx)));
        let cancellation_token = Arc::new(Mutex::new(false));

        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| VisheraError::ProcessError("Failed to capture stderr".to_string()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| VisheraError::ProcessError("Failed to capture stdout".to_string()))?;

        let child_arc = Arc::new(Mutex::new(Some(child)));

        // Обработка stderr с отслеживанием состояния и поддержкой отмены
        let stderr_data_clone = Arc::clone(&stderr_data);
        let state_clone = Arc::clone(&state);
        let ready_signal_clone = Arc::clone(&ready_signal);
        let stderr_cancellation = Arc::clone(&cancellation_token);

        tokio::spawn(async move {
            let mut reader = BufReader::new(stderr);
            let mut line = String::new();
            let mut network_error_count = 0;

            loop {
                // Проверяем отмену перед каждой операцией чтения
                {
                    let cancelled = stderr_cancellation.lock().await;
                    if *cancelled {
                        log::debug!("Stderr processing cancelled");
                        break;
                    }
                }

                let read_result = reader.read_line(&mut line).await;

                match read_result {
                    Ok(0) => break, // EOF
                    Ok(_n) => {
                        let trimmed_line = line.trim().to_lowercase();

                        // Отслеживаем ключевые события sing-box
                        if trimmed_line.contains("tun interface created")
                            || trimmed_line.contains("tun started")
                        {
                            log::info!("✅ TUN interface created successfully");

                            // Сигнализируем о готовности, когда создан TUN интерфейс
                            let mut ready_guard = ready_signal_clone.lock().await;
                            if let Some(tx) = ready_guard.take() {
                                let _ = tx.send(());
                            }

                            let mut state_guard = state_clone.lock().await;
                            *state_guard = ProcessState::Running;
                        } else if trimmed_line.contains("dns server started")
                            || trimmed_line.contains("dns listening")
                        {
                            log::info!("✅ DNS server started");
                        } else if trimmed_line.contains("router started")
                            || trimmed_line.contains("all endpoints started")
                        {
                            log::info!("✅ All components started");
                        } else if trimmed_line.contains("error") {
                            if trimmed_line.contains("forcibly closed by the remote host") {
                                network_error_count += 1;
                                log::warn!(
                                    "🌐 Network error (remote host closed): {}",
                                    line.trim()
                                );
                            } else if trimmed_line.contains("i/o timeout") {
                                network_error_count += 1;
                                log::warn!("⏱️ Network timeout: {}", line.trim());
                            } else if trimmed_line.contains("connection refused") {
                                network_error_count += 1;
                                log::warn!("🚫 Connection refused: {}", line.trim());
                            } else {
                                log::error!("Sing-box error: {}", line.trim());
                            }

                            // Если много сетевых ошибок подряд - это может быть проблемой сервера
                            if network_error_count > 3 {
                                log::warn!(
                                    "🔴 Multiple network errors detected - server might be unstable"
                                );
                            }
                        } else if trimmed_line.contains("started") || trimmed_line.contains("ready")
                        {
                            log::info!("✅ Sing-box: {}", line.trim());
                            network_error_count = 0; // сбрасываем счетчик при успешных сообщениях
                        } else {
                            log::debug!("Sing-box stderr: {}", line.trim());
                        }

                        let mut data = stderr_data_clone.lock().await;
                        data.push_str(&line);
                        line.clear();
                    }
                    Err(e) => {
                        log::warn!("Error reading stderr: {}", e);
                        break;
                    }
                }
            }
            log::warn!("Sing-box stderr stream closed");
        });

        // Захватываем stdout для логирования с поддержкой отмены
        let stdout_data_clone = Arc::clone(&stdout_data);
        let state_clone_stdout = Arc::clone(&state);
        let ready_signal_stdout = Arc::clone(&ready_signal);
        let stdout_cancellation = Arc::clone(&cancellation_token);

        tokio::spawn(async move {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();

            loop {
                {
                    let cancelled = stdout_cancellation.lock().await;
                    if *cancelled {
                        log::debug!("Stdout processing cancelled");
                        break;
                    }
                }

                let read_result = reader.read_line(&mut line).await;

                match read_result {
                    Ok(0) => break,
                    Ok(_n) => {
                        let trimmed_line = line.trim().to_lowercase();

                        // Отслеживаем ключевые события в stdout
                        if trimmed_line.contains("tun interface created")
                            || trimmed_line.contains("tun started")
                        {
                            log::info!("✅ TUN interface created successfully (stdout)");

                            // Сигнализируем о готовности
                            let mut ready_guard = ready_signal_stdout.lock().await;
                            if let Some(tx) = ready_guard.take() {
                                let _ = tx.send(());
                            }

                            let mut state_guard = state_clone_stdout.lock().await;
                            *state_guard = ProcessState::Running;
                        } else if trimmed_line.contains("started") || trimmed_line.contains("ready")
                        {
                            log::info!("✅ Sing-box: {}", line.trim());
                        } else {
                            log::debug!("Sing-box stdout: {}", line.trim());
                        }

                        let mut data = stdout_data_clone.lock().await;
                        data.push_str(&line);
                        line.clear();
                    }
                    Err(e) => {
                        log::warn!("Error reading stdout: {}", e);
                        break;
                    }
                }
            }
            log::warn!("Sing-box stdout stream closed");
        });

        // Ждем сигнала готовности или таймаута с поддержкой отмены
        log::info!("⏳ Waiting for sing-box to initialize TUN interface...");

        tokio::select! {
            _ = ready_rx => {
                log::info!("✅ Sing-box process initialized successfully");
            }
            _ = tokio::time::sleep(tokio::time::Duration::from_secs(10)) => {
                log::warn!("⚠️ Sing-box ready signal timeout, but continuing...");
                // Проверяем, работает ли процесс
                let process_exists = tokio::task::spawn_blocking({
                    let pid = pid;
                    move || {
                        let sys = System::new_all();
                        sys.process(Pid::from(pid as usize)).is_some()
                    }
                })
                .await
                .map_err(|e| VisheraError::ProcessError(format!("Task failed: {}", e)))?;

                if process_exists {
                    log::info!("✅ Process is running despite timeout");
                    let mut state_guard = state.lock().await;
                    *state_guard = ProcessState::Running;
                } else {
                    log::error!("❌ Process failed to start");
                    let mut state_guard = state.lock().await;
                    *state_guard = ProcessState::Error("Process failed to start within timeout".to_string());
                    return Err(VisheraError::ProcessError("Process failed to start within timeout".to_string()));
                }
            }
            _ = async {
                let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(100));
                loop {
                    interval.tick().await;
                    let cancelled = cancellation_token.lock().await;
                    if *cancelled {
                        break;
                    }
                }
            } => {
                log::info!("⏹️ Process startup cancelled");
                return Err(VisheraError::ProcessError("Process startup cancelled".to_string()));
            }
        }

        // Проверяем окончательное состояние
        {
            let state_guard = state.lock().await;
            if *state_guard != ProcessState::Running {
                let error_msg =
                    format!("Process in invalid state after startup: {:?}", *state_guard);
                log::error!("{}", error_msg);
                return Err(VisheraError::ProcessError(error_msg));
            }
        }

        log::info!("✅ Sing-box process is running successfully (PID: {})", pid);

        Ok(SingBoxProcess {
            child: child_arc,
            pid,
            stderr_data,
            stdout_data,
            running,
            state,
            ready_signal,
            cancellation_token,
        })
    }

    pub async fn kill(&mut self) -> Result<(), VisheraError> {
        // Отменяем все связанные задачи
        {
            let mut cancelled = self.cancellation_token.lock().await;
            *cancelled = true;
        }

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
        // Отменяем все связанные задачи
        {
            let mut cancelled = self.cancellation_token.lock().await;
            *cancelled = true;
        }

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

    // Новая функция для ожидания готовности
    pub async fn wait_until_ready(&self) -> Result<(), VisheraError> {
        let (tx, rx) = tokio::sync::oneshot::channel();
        {
            let mut ready_guard = self.ready_signal.lock().await;
            *ready_guard = Some(tx);
        }

        // Проверяем, может быть процесс уже готов
        let current_state = self.get_state().await;
        if current_state == ProcessState::Running {
            return Ok(());
        }

        // Ждем сигнала готовности с поддержкой отмены
        tokio::select! {
            _ = rx => {
                log::info!("✅ Sing-box process is ready");
                Ok(())
            }
            _ = tokio::time::sleep(tokio::time::Duration::from_secs(15)) => {
                log::warn!("⚠️ Timeout waiting for sing-box ready signal");
                // Проверяем состояние процесса
                if self.is_running().await {
                    log::info!("Process is running despite timeout");
                    Ok(())
                } else {
                    Err(VisheraError::ProcessError("Process failed to become ready".to_string()))
                }
            }
            _ = async {
                let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(100));
                loop {
                    interval.tick().await;
                    let cancelled = self.cancellation_token.lock().await;
                    if *cancelled {
                        break;
                    }
                }
            } => {
                log::info!("⏹️ Wait for ready cancelled");
                Err(VisheraError::ProcessError("Wait for ready cancelled".to_string()))
            }
        }
    }

    // Новая функция для принудительной отмены всех операций
    pub async fn cancel_operations(&self) {
        log::info!("⏹️ Cancelling all sing-box operations");
        let mut cancelled = self.cancellation_token.lock().await;
        *cancelled = true;
    }
}

impl Drop for SingBoxProcess {
    fn drop(&mut self) {
        log::debug!("SingBoxProcess dropped, PID: {}", self.pid);
        // Не можем использовать async в Drop, поэтому просто отмечаем как отмененный
        let token = self.cancellation_token.clone();
        tokio::spawn(async move {
            let mut cancelled = token.lock().await;
            *cancelled = true;
        });
    }
}
