use crate::core::DnsTester;
use ipnet::IpNet;
use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tokio::time::timeout;

static DNS_TESTER: Lazy<Arc<Mutex<DnsTester>>> =
    Lazy::new(|| Arc::new(Mutex::new(DnsTester::new())));

// Кэш для хранения исторических данных о задержках
static LATENCY_CACHE: Lazy<Mutex<HashMap<String, (u64, Instant)>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

pub async fn measure_latency(host: &str, port: u16) -> Option<u64> {
    let timeout_duration = calculate_adaptive_timeout(host).await;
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

    match timeout(timeout_duration, TcpStream::connect(&addr)).await {
        Ok(Ok(_stream)) => {
            let duration = start.elapsed();
            let latency_ms = duration.as_millis() as u64;
            log::debug!("Ping to {}:{} - {}ms", host, port, latency_ms);

            // Обновляем статистику
            update_latency_stats(host, latency_ms).await;
            Some(latency_ms)
        }
        Ok(Err(e)) => {
            log::warn!("Failed to connect to {}:{} - {}", host, port, e);
            update_latency_stats(host, u64::MAX).await;
            None
        }
        Err(_) => {
            log::warn!(
                "Connection timeout to {}:{} after {:?}",
                host,
                port,
                timeout_duration
            );
            update_latency_stats(host, u64::MAX).await;
            None
        }
    }
}

async fn calculate_adaptive_timeout(host: &str) -> Duration {
    let cache_guard = LATENCY_CACHE.lock().await;

    if let Some((avg_latency, timestamp)) = cache_guard.get(host) {
        // Если данные свежие (менее 5 минут), используем их
        if timestamp.elapsed() < Duration::from_secs(300) {
            // Таймаут = 3 * средняя задержка + 1 секунда, но не менее 2 и не более 10 секунд
            // Используем saturating_mul для избежания переполнения
            let calculated_timeout = avg_latency.saturating_mul(3).max(2000).min(10000);
            return Duration::from_millis(calculated_timeout);
        }
    }

    // Базовый таймаут по умолчанию
    Duration::from_secs(3)
}

async fn update_latency_stats(host: &str, latency: u64) {
    let mut cache_guard = LATENCY_CACHE.lock().await;

    // Простое скользящее среднее с защитой от переполнения
    if let Some((old_avg, _)) = cache_guard.get(host) {
        // Используем saturating_add для избежания переполнения
        let new_avg = old_avg.saturating_add(latency) / 2;
        cache_guard.insert(host.to_string(), (new_avg, Instant::now()));
    } else {
        cache_guard.insert(host.to_string(), (latency, Instant::now()));
    }

    // Очистка старых записей (старше 1 часа)
    let now = Instant::now();
    cache_guard
        .retain(|_, (_, timestamp)| now.duration_since(*timestamp) < Duration::from_secs(3600));
}

async fn resolve_host_with_cache(host: &str) -> Option<String> {
    let dns_tester = DNS_TESTER.lock().await;
    match dns_tester.resolve_domain_with_cache(host).await {
        Ok(ips) => {
            if !ips.is_empty() {
                // Предпочитаем IPv4 адреса для измерения задержки
                let ipv4 = ips.iter().find(|ip| matches!(ip, std::net::IpAddr::V4(_)));
                if let Some(ip) = ipv4 {
                    return Some(ip.to_string());
                }
                // Если IPv4 нет, берем первый доступный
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

fn is_ip_address(host: &str) -> bool {
    if host.parse::<std::net::IpAddr>().is_ok() {
        return true;
    }

    // Проверяем только IPv4 CIDR
    if let Ok(ip_net) = host.parse::<IpNet>() {
        matches!(ip_net, IpNet::V4(_))
    } else {
        false
    }
}

// Новые функции для batch ping
pub async fn measure_latency_batch(hosts: &[(&str, u16)]) -> HashMap<String, Option<u64>> {
    let semaphore = Arc::new(tokio::sync::Semaphore::new(10)); // Ограничиваем параллелизм
    let mut tasks = Vec::new();

    for &(host, port) in hosts {
        let permit = semaphore.clone().acquire_owned().await.ok();
        let host_str = host.to_string();

        tasks.push(tokio::spawn(async move {
            let _permit = permit;
            (host_str.clone(), measure_latency(&host_str, port).await)
        }));
    }

    let results = futures::future::join_all(tasks).await;
    let mut latency_map = HashMap::new();

    for result in results {
        if let Ok((host, latency)) = result {
            latency_map.insert(host, latency);
        }
    }

    latency_map
}

// Функция для получения статистики задержек
pub async fn get_latency_stats(host: &str) -> Option<u64> {
    let cache_guard = LATENCY_CACHE.lock().await;
    cache_guard.get(host).map(|(avg, _)| *avg)
}

// Очистка кэша задержек
pub async fn clear_latency_cache() {
    let mut cache_guard = LATENCY_CACHE.lock().await;
    cache_guard.clear();
    log::info!("Latency cache cleared");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_ip_address() {
        assert!(is_ip_address("192.168.1.1"));
        assert!(is_ip_address("192.168.1.0/24"));
        assert!(!is_ip_address("::1"));
        assert!(!is_ip_address("2001:db8::1"));
        assert!(!is_ip_address("2001:db8::/32"));
        assert!(!is_ip_address("example.com"));
        assert!(!is_ip_address("localhost"));
    }

    #[tokio::test]
    async fn test_latency_stats() {
        let host = "test.example.com";

        // Тест обновления статистики
        update_latency_stats(host, 100).await;
        assert_eq!(get_latency_stats(host).await, Some(100));

        // Тест очистки кэша
        clear_latency_cache().await;
        assert_eq!(get_latency_stats(host).await, None);
    }
}
