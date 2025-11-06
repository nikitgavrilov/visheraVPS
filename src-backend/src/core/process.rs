use std::sync::Arc;
use tokio::sync::Mutex;
use std::path::PathBuf;
use std::process::Stdio;
use tokio::process::Command;
use tokio::io::{AsyncBufReadExt, BufReader};
use crate::core::VisheraError;

#[derive(Debug)]
pub struct SingBoxProcess {
    child: Arc<Mutex<Option<tokio::process::Child>>>,
    pid: u32,
    stderr_data: Arc<Mutex<String>>,
    stdout_data: Arc<Mutex<String>>,
    running: Arc<Mutex<bool>>,
}

impl SingBoxProcess {
    pub async fn spawn(config_json: &str, singbox_path: &PathBuf) -> Result<Self, VisheraError> {
        log::info!("Starting sing-box process from: {:?}", singbox_path);
        
        // Проверяем существование файла sing-box
        if !singbox_path.exists() {
            log::error!("Sing-box executable not found at: {:?}", singbox_path);
            return Err(VisheraError::SingBoxNotFound);
        }
        
        let config_path = PathBuf::from("singbox_config.json");
        std::fs::write(&config_path, config_json)
            .map_err(|e| {
                log::error!("Failed to write config: {}", e);
                VisheraError::IoError(e)
            })?;

        log::debug!("Config written to: {:?}", config_path);

        let mut cmd = Command::new(singbox_path);
        cmd.arg("run")
            .arg("-c")
            .arg(&config_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);

        cmd.env("ENABLE_DEPRECATED_TUN_ADDRESS_X", "true");
        cmd.env("ENABLE_DEPRECATED_DNS_FORMAT", "true");
        cmd.env("ENABLE_DEPRECATED_SPECIAL_OUTBOUNDS", "true");
        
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
        
        let stderr = child.stderr.take().ok_or_else(|| {
            VisheraError::ProcessError("Failed to capture stderr".to_string())
        })?;
        let stdout = child.stdout.take().ok_or_else(|| {
            VisheraError::ProcessError("Failed to capture stdout".to_string())
        })?;

        let child_arc = Arc::new(Mutex::new(Some(child)));

        // Захватываем Arc для использования в асинхронных задачах
        let stderr_data_clone = Arc::clone(&stderr_data);
        let stdout_data_clone = Arc::clone(&stdout_data);
        let running_clone = Arc::clone(&running);

        // Обработка stderr
        tokio::spawn(async move {
            let mut reader = BufReader::new(stderr);
            let mut line = String::new();
            
            while let Ok(n) = reader.read_line(&mut line).await {
                if n == 0 {
                    break;
                }
                log::debug!("Sing-box stderr: {}", line.trim());
                
                let mut data = stderr_data_clone.lock().await;
                data.push_str(&line);
                line.clear();
            }
            
            let mut running_guard = running_clone.lock().await;
            *running_guard = false;
            log::warn!("Sing-box stderr stream closed");
        });

        // Обработка stdout
        let stdout_running = Arc::clone(&running);
        tokio::spawn(async move {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            
            while let Ok(n) = reader.read_line(&mut line).await {
                if n == 0 {
                    break;
                }
                log::debug!("Sing-box stdout: {}", line.trim());
                
                let mut data = stdout_data_clone.lock().await;
                data.push_str(&line);
                line.clear();
            }
            
            let mut running_guard = stdout_running.lock().await;
            *running_guard = false;
            log::warn!("Sing-box stdout stream closed");
        });

        // Проверяем, что процесс запустился
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

        // Вместо try_wait, просто проверяем флаг running и наличие PID
        let process_running = {
            let running_guard = running.lock().await;
            *running_guard
        };

        if !process_running {
            let stderr_content = stderr_data.lock().await.clone();
            let stdout_content = stdout_data.lock().await.clone();
            
            let error_msg = format!(
                "Sing-box process failed to start or exited immediately\nStdout: {}\nStderr: {}",
                stdout_content, stderr_content
            );
            
            log::error!("{}", error_msg);
            return Err(VisheraError::ProcessError(error_msg));
        }

        // Дополнительная проверка: убедимся, что процесс все еще существует
        #[cfg(windows)]
        {
            use windows::Win32::System::Threading::OpenProcess;
            use windows::Win32::System::Threading::PROCESS_QUERY_INFORMATION;
            use windows::Win32::Foundation::CloseHandle;
            
            unsafe {
                let process_handle = OpenProcess(PROCESS_QUERY_INFORMATION, false, pid);
                if process_handle.is_err() {
                    let error_msg = format!("Process with PID {} does not exist", pid);
                    log::error!("{}", error_msg);
                    return Err(VisheraError::ProcessError(error_msg));
                }
                let _ = CloseHandle(process_handle.unwrap());
            }
        }

        #[cfg(unix)]
        {
            use nix::sys::signal::kill;
            use nix::sys::signal::Signal;
            use nix::unistd::Pid;
            
            if let Err(_) = kill(Pid::from_raw(pid as i32), None) {
                let error_msg = format!("Process with PID {} does not exist", pid);
                log::error!("{}", error_msg);
                return Err(VisheraError::ProcessError(error_msg));
            }
        }

        log::info!("Sing-box process is running successfully (PID: {})", pid);

        Ok(SingBoxProcess {
            child: child_arc,
            pid,
            stderr_data,
            stdout_data,
            running,
        })
    }

    pub async fn kill(&mut self) -> Result<(), VisheraError> {
        log::info!("Stopping sing-box process PID: {}", self.pid);
        
        if self.pid == 0 {
            log::warn!("No valid PID to kill");
            return Ok(());
        }

        // Устанавливаем флаг running в false перед убийством
        {
            let mut running_guard = self.running.lock().await;
            *running_guard = false;
        }

        // Извлекаем Child из Option, чтобы работать с ним без удержания мьютекса
        let child_option = {
            let mut child_guard = self.child.lock().await;
            child_guard.take()
        };

        if let Some(mut child) = child_option {
            log::debug!("Attempting to kill process via child.kill()...");
            
            if let Err(e) = child.kill().await {
                log::warn!("Failed to kill process via child.kill(): {}", e);
                
                #[cfg(windows)]
                {
                    use std::process::Command as StdCommand;
                    log::debug!("Attempting to kill process via taskkill...");
                    
                    let output = StdCommand::new("taskkill")
                        .arg("/PID")
                        .arg(self.pid.to_string())
                        .arg("/T")
                        .arg("/F")
                        .output();
                        
                    if let Ok(output) = output {
                        if output.status.success() {
                            log::info!("Process killed via taskkill");
                        } else {
                            log::warn!("taskkill failed: {}", String::from_utf8_lossy(&output.stderr));
                        }
                    }
                }
                #[cfg(not(windows))]
                {
                    let output = std::process::Command::new("kill")
                        .arg("-9")
                        .arg(self.pid.to_string())
                        .output();
                        
                    if let Ok(output) = output {
                        if output.status.success() {
                            log::info!("Process killed via kill -9");
                        } else {
                            log::warn!("kill failed: {}", String::from_utf8_lossy(&output.stderr));
                        }
                    }
                }
            } else {
                log::info!("Process killed successfully");
            }

            // Ждем завершения процесса без удержания мьютекса
            match tokio::time::timeout(
                tokio::time::Duration::from_secs(5),
                child.wait()
            ).await {
                Ok(Ok(status)) => {
                    log::info!("Process exited with status: {}", status);
                }
                Ok(Err(e)) => {
                    log::warn!("Error waiting for process: {}", e);
                }
                Err(_) => {
                    log::warn!("Timeout waiting for process to exit");
                }
            }
        } else {
            log::warn!("No child process found to kill");
        }

        Ok(())
    }

    pub fn id(&self) -> Option<u32> {
        if self.pid == 0 {
            None
        } else {
            Some(self.pid)
        }
    }

    pub async fn is_running(&self) -> bool {
        *self.running.lock().await
    }

    pub async fn get_stderr(&self) -> String {
        self.stderr_data.lock().await.clone()
    }

    pub async fn get_stdout(&self) -> String {
        self.stdout_data.lock().await.clone()
    }

    pub async fn get_diagnostics(&self) -> String {
        format!(
            "PID: {}\nRunning: {}\nStdout: {}\nStderr: {}",
            self.pid,
            self.is_running().await,
            self.get_stdout().await,
            self.get_stderr().await
        )
    }
}

impl Drop for SingBoxProcess {
    fn drop(&mut self) {
        // Используем блокирующий вызов для уничтожения процесса
        if let Ok(running) = std::thread::spawn({
            let running = self.running.clone();
            move || {
                // Пытаемся получить runtime для проверки состояния
                if let Ok(handle) = tokio::runtime::Handle::try_current() {
                    handle.block_on(async {
                        *running.lock().await
                    })
                } else {
                    false
                }
            }
        }).join() {
            if running {
                log::warn!("SingBoxProcess dropped while still running, attempting to kill...");
                
                #[cfg(windows)]
                {
                    use std::process::Command;
                    if let Some(pid) = self.id() {
                        let _ = Command::new("taskkill")
                            .arg("/PID")
                            .arg(pid.to_string())
                            .arg("/T")
                            .arg("/F")
                            .output();
                    }
                }
                #[cfg(not(windows))]
                {
                    if let Some(pid) = self.id() {
                        let _ = std::process::Command::new("kill")
                            .arg("-9")
                            .arg(pid.to_string())
                            .output();
                    }
                }
            }
        }
    }
}