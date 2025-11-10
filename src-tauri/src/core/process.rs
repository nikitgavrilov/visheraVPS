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
    pid: u32,
    #[allow(dead_code)]
    stderr_data: Arc<Mutex<String>>,
    #[allow(dead_code)]
    stdout_data: Arc<Mutex<String>>,
    running: Arc<Mutex<bool>>,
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

        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| VisheraError::ProcessError("Failed to capture stderr".to_string()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| VisheraError::ProcessError("Failed to capture stdout".to_string()))?;

        let child_arc = Arc::new(Mutex::new(Some(child)));

        let stderr_data_clone = Arc::clone(&stderr_data);
        let stdout_data_clone = Arc::clone(&stdout_data);
        let running_clone = Arc::clone(&running);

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

        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

        let process_running = {
            let running_guard = running.lock().await;
            *running_guard
        };

        if !process_running {
            let error_msg = "Process failed to start or exited immediately".to_string();
            log::error!("{}", error_msg);
            return Err(VisheraError::ProcessError(error_msg));
        }

        let sys = System::new_all();
        if sys.process(Pid::from(pid as usize)).is_none() {
            let error_msg = format!("Process with PID {} does not exist", pid);
            log::error!("{}", error_msg);
            return Err(VisheraError::ProcessError(error_msg));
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

        {
            let mut running_guard = self.running.lock().await;
            *running_guard = false;
        }

        let child_option = {
            let mut child_guard = self.child.lock().await;
            child_guard.take()
        };

        if let Some(mut child) = child_option {
            log::debug!("Attempting to kill process via child.kill()...");

            if let Err(e) = child.kill().await {
                log::warn!("Failed to kill process via child.kill(): {}", e);
                self.kill_with_system_tools().await;
            } else {
                match tokio::time::timeout(tokio::time::Duration::from_secs(5), child.wait()).await {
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
        }

        Ok(())
    }

    // Новый метод для безопасного завершения
    pub async fn safe_shutdown(&mut self) -> Result<(), VisheraError> {
        log::info!("Safe shutdown of sing-box process PID: {}", self.pid);
        
        {
            let mut running_guard = self.running.lock().await;
            *running_guard = false;
        }

        let child_option = {
            let mut child_guard = self.child.lock().await;
            child_guard.take()
        };

        if let Some(mut child) = child_option {
            // Попробуем мягкое завершение сначала
            log::debug!("Attempting graceful shutdown...");
            
            #[cfg(unix)]
            {
                use nix::sys::signal::{kill, Signal};
                use nix::unistd::Pid;
                
                if let Ok(_) = kill(Pid::from(self.pid as i32), Signal::SIGTERM) {
                    match tokio::time::timeout(tokio::time::Duration::from_secs(3), child.wait()).await {
                        Ok(Ok(status)) => {
                            log::info!("Process exited gracefully with status: {}", status);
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
                match tokio::time::timeout(tokio::time::Duration::from_secs(5), child.wait()).await {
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

        Ok(())
    }

    async fn kill_with_system_tools(&self) {
        let sys = System::new_all();
        if let Some(process) = sys.process(Pid::from(self.pid as usize)) {
            process.kill();
            // Убиваем дочерние процессы
            for (_child_pid, child_process) in sys.processes() {
                if child_process.parent() == Some(Pid::from(self.pid as usize)) {
                    child_process.kill();
                }
            }
        }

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
                    log::warn!(
                        "taskkill failed: {}",
                        String::from_utf8_lossy(&output.stderr)
                    );
                }
            }
        }
        #[cfg(not(windows))]
        {
            let output = std::process::Command::new("pkill")
                .arg("-P")
                .arg(self.pid.to_string())
                .output();

            if let Ok(output) = output {
                if output.status.success() {
                    log::info!("Child processes killed via pkill");
                }
            }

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
    }

    pub fn id(&self) -> Option<u32> {
        if self.pid == 0 {
            None
        } else {
            Some(self.pid)
        }
    }

    pub async fn is_running(&self) -> bool {
        let sys = System::new_all();
        sys.process(Pid::from(self.pid as usize)).is_some()
    }
}

impl Drop for SingBoxProcess {
    fn drop(&mut self) {
        // Не убиваем процесс автоматически при Drop - это должно делаться явно
        log::debug!("SingBoxProcess dropped, PID: {}", self.pid);
    }
}