// src/core/net_utils.rs
use std::time::{Instant, Duration};
use tokio::net::TcpStream;
use tokio::time::timeout;
use url::Url;
use once_cell::sync::Lazy;
use std::sync::Arc;
use tokio::sync::Mutex;
use crate::core::DnsTester;

// Глобальный экземпляр DNS тестера для кеширования
static DNS_TESTER: Lazy<Arc<Mutex<DnsTester>>> = Lazy::new(|| {
    Arc::new(Mutex::new(DnsTester::new()))
});

/// Измеряет задержку до сервера через TCP подключение с DNS-кешированием
pub async fn measure_latency(host: &str, port: u16) -> Option<u64> {
    let resolved_host = if is_ip_address(host) {
        host.to_string()
    } else {
        match resolve_host_with_cache(host).await {
            Some(ip) => {
                log::debug!("Resolved {} to {} for latency measurement", host, ip);
                ip
            }
            None => {
                log::warn!("Failed to resolve {}, using original host", host);
                host.to_string()
            }
        }
    };

    let addr = format!("{}:{}", resolved_host, port);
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
    let port = url.port().unwrap_or(443);
    
    Some((host, port))
}

/// Измеряет задержку для VLESS URI
pub async fn measure_vless_latency(vless_uri: &str) -> Option<u64> {
    let (host, port) = extract_host_port(vless_uri)?;
    measure_latency(&host, port).await
}

/// Вспомогательная функция для разрешения хоста с использованием кеша
async fn resolve_host_with_cache(host: &str) -> Option<String> {
    let dns_tester = DNS_TESTER.lock().await;
    match dns_tester.resolve_domain_with_cache(host).await {
        Ok(ips) => {
            if !ips.is_empty() {
                Some(ips[0].to_string())
            } else {
                None
            }
        }
        Err(e) => {
            log::warn!("DNS resolution failed for {}: {}", host, e);
            None
        }
    }
}

/// Проверяет, является ли строка IP адресом
fn is_ip_address(host: &str) -> bool {
    host.parse::<std::net::IpAddr>().is_ok()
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

    #[test]
    fn test_is_ip_address() {
        assert!(is_ip_address("192.168.1.1"));
        assert!(is_ip_address("::1"));
        assert!(is_ip_address("2001:db8::1"));
        assert!(!is_ip_address("example.com"));
        assert!(!is_ip_address("localhost"));
    }
}