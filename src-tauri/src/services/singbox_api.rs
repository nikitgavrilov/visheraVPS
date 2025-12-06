// src/services/singbox_api.rs

use crate::error::VisheraError;
use crate::utils::constants::{API_SECRET, CONTROLLER_HOST, CONTROLLER_PORT};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct SingBoxClient {
    client: Client,
    base_url: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VersionData {
    pub version: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SelectorUpdate {
    pub name: String,
}

impl SingBoxClient {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_millis(500))
            .build()
            .expect("Failed to build API client");

        Self {
            client,
            base_url: format!("http://{}:{}", CONTROLLER_HOST, CONTROLLER_PORT),
        }
    }

    pub async fn health_check(&self) -> bool {
        let url = format!("{}/version", self.base_url);
        match self
            .client
            .get(&url)
            .header("Authorization", format!("Bearer {}", API_SECRET))
            .send()
            .await
        {
            Ok(resp) => resp.status().is_success(),
            Err(_) => false,
        }
    }

    pub async fn select_outbound(
        &self,
        selector_tag: &str,
        node_tag: &str,
    ) -> Result<(), VisheraError> {
        let url = format!("{}/proxies/{}", self.base_url, selector_tag);
        let body = SelectorUpdate {
            name: node_tag.to_string(),
        };

        let resp = self
            .client
            .put(&url)
            .header("Authorization", format!("Bearer {}", API_SECRET))
            .json(&body)
            .send()
            .await
            .map_err(|e| VisheraError::NetworkError(format!("Failed to switch selector: {}", e)))?;

        if !resp.status().is_success() {
            return Err(VisheraError::Other(format!("API Error: {}", resp.status())));
        }
        Ok(())
    }

    pub async fn close_all_connections(&self) -> Result<(), VisheraError> {
        let url = format!("{}/connections", self.base_url);

        // ВАЖНО: Увеличиваем таймаут для этого запроса, так как закрытие может занять время
        let client = Client::builder()
            .timeout(Duration::from_secs(2))
            .build()
            .unwrap();

        let resp = client
            .delete(&url)
            .header("Authorization", format!("Bearer {}", API_SECRET))
            .send()
            .await
            .map_err(|e| {
                VisheraError::NetworkError(format!("Failed to close connections: {}", e))
            })?;

        if !resp.status().is_success() && resp.status().as_u16() != 204 {
            return Err(VisheraError::Other(format!(
                "API Error closing connections: {}",
                resp.status()
            )));
        }
        Ok(())
    }

    // NEW: Очистка DNS кэша (FakeIP)
    pub async fn clear_dns_cache(&self) -> Result<(), VisheraError> {
        // Sing-box (Clash API) endpoint для очистки DNS
        let url = format!("{}/cache/fakeip/flush", self.base_url);

        // Этот эндпоинт может не существовать в некоторых версиях, поэтому игнорируем 404
        let resp = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", API_SECRET))
            .send()
            .await;

        match resp {
            Ok(_) => Ok(()),
            Err(e) => {
                // Логируем, но не фейлим, так как это опционально
                log::debug!("DNS Flush warning (non-fatal): {}", e);
                Ok(())
            }
        }
    }
}
