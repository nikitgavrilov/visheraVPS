// src/core/net_utils.rs
use std::time::{Instant, Duration};
use tokio::net::TcpStream;
use tokio::time::timeout;
use url::Url;

/// Измеряет задержку до сервера через TCP подключение
pub async fn measure_latency(host: &str, port: u16) -> Option<u64> {
    let addr = format!("{}:{}", host, port);
    let start = Instant::now();
    
    match timeout(Duration::from_secs(5), TcpStream::connect(&addr)).await {
        Ok(Ok(_stream)) => {
            let duration = start.elapsed();
            let latency_ms = duration.as_millis() as u64;
            log::debug!("Ping to {}:{} - {}ms", host, port, latency_ms);
            Some(latency_ms)
        }
        Ok(Err(e)) => {
            log::warn!("Failed to connect to {}:{} - {}", host, port, e);
            None
        }
        Err(_) => {
            log::warn!("Connection timeout to {}:{}", host, port);
            None
        }
    }
}

/// Извлекает хост и порт из VLESS URI
pub fn extract_host_port(vless_uri: &str) -> Option<(String, u16)> {
    let url = match Url::parse(vless_uri) {
        Ok(url) => url,
        Err(e) => {
            log::warn!("Failed to parse VLESS URI: {} - {}", vless_uri, e);
            return None;
        }
    };
    
    let host = url.host_str()?.to_string();
    let port = url.port().unwrap_or(443); // По умолчанию 443 для VLESS
    
    Some((host, port))
}

/// Измеряет задержку для VLESS URI
pub async fn measure_vless_latency(vless_uri: &str) -> Option<u64> {
    let (host, port) = extract_host_port(vless_uri)?;
    measure_latency(&host, port).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_host_port() {
        let uri = "vless://uuid@example.com:443?security=reality&pbk=key&sni=cloudflare.com";
        let (host, port) = extract_host_port(uri).unwrap();
        assert_eq!(host, "example.com");
        assert_eq!(port, 443);
    }

    #[test]
    fn test_extract_host_port_no_port() {
        let uri = "vless://uuid@example.com?security=reality";
        let (host, port) = extract_host_port(uri).unwrap();
        assert_eq!(host, "example.com");
        assert_eq!(port, 443);
    }
}