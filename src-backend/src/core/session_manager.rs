// src-backend/src/core/session_manager.rs
use crate::core::VisheraError;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliSession {
    pub user_key: String,
    pub authenticated_at: chrono::DateTime<chrono::Utc>,
    pub last_command: String,
}

#[derive(Debug)]
pub struct SessionManager {
    session_file: PathBuf,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            session_file: PathBuf::from("cli_session.json"),
        }
    }

    pub fn save_session(&self, user_key: &str, command: &str) -> Result<(), VisheraError> {
        let session = CliSession {
            user_key: user_key.to_string(),
            authenticated_at: chrono::Utc::now(),
            last_command: command.to_string(),
        };

        let session_json =
            serde_json::to_string_pretty(&session).map_err(|e| VisheraError::JsonError(e))?;

        fs::write(&self.session_file, session_json).map_err(|e| VisheraError::IoError(e))?;

        log::debug!("CLI session saved for user: {}", user_key);
        Ok(())
    }

    pub fn load_session(&self) -> Result<Option<CliSession>, VisheraError> {
        if !self.session_file.exists() {
            return Ok(None);
        }

        let session_content =
            fs::read_to_string(&self.session_file).map_err(|e| VisheraError::IoError(e))?;

        let session: CliSession =
            serde_json::from_str(&session_content).map_err(|e| VisheraError::JsonError(e))?;

        // Проверяем, не устарела ли сессия (1 час)
        let now = chrono::Utc::now();
        let session_age = now - session.authenticated_at;

        if session_age.num_hours() > 1 {
            self.clear_session()?;
            return Ok(None);
        }

        Ok(Some(session))
    }

    pub fn clear_session(&self) -> Result<(), VisheraError> {
        if self.session_file.exists() {
            fs::remove_file(&self.session_file).map_err(|e| {
                log::warn!("⚠️ Failed to remove session file: {}", e);
                VisheraError::IoError(e)
            })?;
            log::debug!("✅ CLI session file cleared");
        } else {
            log::debug!("ℹ️ No session file to clear");
        }
        Ok(())
    }

    pub fn get_last_user_key(&self) -> Option<String> {
        self.load_session().ok().flatten().map(|s| s.user_key)
    }
}
