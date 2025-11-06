// src/core/dns.rs
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};
use tokio::net::UdpSocket;
use tokio::sync::Mutex;
use tokio::time::timeout;
use crate::core::VisheraError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsConfig {
    pub ttl: u32,
    pub enable_rule: bool,
    pub test_domain: String,
    pub enable_client_subnet: bool,
    pub enable_inbound_domain_resolve: bool,
    pub enable_static_ip: bool,
    pub proxy_resolve_mode: String,
    pub resolver_addresses: Vec<String>,
    pub outbound_addresses: Vec<String>,
    pub direct_addresses: Vec<String>,
    pub proxy_addresses: Vec<String>,
    pub client_subnet: String,
    pub client_subnet_latest_update: String,
    pub static_ips: HashMap<String, String>,
    pub list: Vec<String>,
}

impl Default for DnsConfig {
    fn default() -> Self {
        Self {
            ttl: 43200,
            enable_rule: true,
            test_domain: "google.com".to_string(),
            enable_client_subnet: true,
            enable_inbound_domain_resolve: true,
            enable_static_ip: false,
            proxy_resolve_mode: "fakeip".to_string(),
            resolver_addresses: vec![
                // Global DNS servers
                "udp://1.1.1.1".to_string(),
                "udp://1.0.0.1".to_string(),
                "udp://8.8.8.8".to_string(),
                "udp://8.8.4.4".to_string(),
                "udp://9.9.9.9".to_string(),
                "udp://149.112.112.112".to_string(),
                "udp://208.67.222.222".to_string(),
                "udp://208.67.220.220".to_string(),
                "udp://76.76.2.0".to_string(),
                "udp://76.76.10.0".to_string(),
                
                // Regional DNS servers
                "udp://223.5.5.5".to_string(),
                "udp://223.6.6.6".to_string(),
                "udp://119.29.29.29".to_string(),
                "udp://182.254.116.116".to_string(),
                "udp://114.114.114.114".to_string(),
                "udp://114.114.115.115".to_string(),
                "udp://180.76.76.76".to_string(),
                "udp://101.226.4.6".to_string(),
                
                // TLS DNS servers
                "tls://1.1.1.1".to_string(),
                "tls://1.0.0.1".to_string(),
                "tls://8.8.8.8".to_string(),
                "tls://8.8.4.4".to_string(),
                "tls://9.9.9.9".to_string(),
                "tls://149.112.112.112".to_string(),
                "tls://dns.quad9.net".to_string(),
                "tls://dns11.quad9.net".to_string(),
                
                // HTTPS DNS servers
                "https://dns.cloudflare.com/dns-query".to_string(),
                "https://1.1.1.1/dns-query".to_string(),
                "https://1.0.0.1/dns-query".to_string(),
                "https://dns.google/dns-query".to_string(),
                "https://8.8.8.8/dns-query".to_string(),
                "https://8.8.4.4/dns-query".to_string(),
                "https://dns.quad9.net/dns-query".to_string(),
                "https://dns11.quad9.net/dns-query".to_string(),
                "https://dns.opendns.com/dns-query".to_string(),
                "https://doh.libredns.gr/dns-query".to_string(),
                "https://doh.libredns.gr/ads".to_string(),
                "https://doh.pub/dns-query".to_string(),
                "https://dns.alidns.com/dns-query".to_string(),
            ],
            outbound_addresses: vec![],
            direct_addresses: vec![],
            proxy_addresses: vec![],
            client_subnet: "".to_string(),
            client_subnet_latest_update: "".to_string(),
            static_ips: HashMap::new(),
            list: vec![],
        }
    }
}

#[derive(Debug)]
pub struct DnsTester {
    config: DnsConfig,
    cache: Arc<Mutex<DnsCache>>,
}

#[derive(Debug, Clone)]
struct DnsCache {
    entries: HashMap<String, CacheEntry>,
    max_entries: usize,
    default_ttl: Duration,
}

#[derive(Debug, Clone)]
struct CacheEntry {
    response_time: Duration,
    timestamp: Instant,
    ttl: Duration,
}

impl DnsCache {
    fn new(max_entries: usize, default_ttl: Duration) -> Self {
        Self {
            entries: HashMap::with_capacity(max_entries),
            max_entries,
            default_ttl,
        }
    }

    fn get(&self, server: &str) -> Option<Duration> {
        self.entries.get(server).and_then(|entry| {
            if entry.timestamp.elapsed() < entry.ttl {
                Some(entry.response_time)
            } else {
                None
            }
        })
    }

    fn set(&mut self, server: String, response_time: Duration) {
        if self.entries.len() >= self.max_entries {
            if let Some(oldest_key) = self.entries
                .iter()
                .min_by_key(|(_, entry)| entry.timestamp)
                .map(|(k, _)| k.clone())
            {
                self.entries.remove(&oldest_key);
            }
        }
        
        self.entries.insert(server, CacheEntry {
            response_time,
            timestamp: Instant::now(),
            ttl: self.default_ttl,
        });
    }

    fn clear(&mut self) {
        self.entries.clear();
    }
}

impl DnsTester {
    pub fn new() -> Self {
        Self {
            config: DnsConfig::default(),
            cache: Arc::new(Mutex::new(DnsCache::new(100, Duration::from_secs(300)))),
        }
    }

    pub fn with_config(config: DnsConfig) -> Self {
        Self {
            config,
            cache: Arc::new(Mutex::new(DnsCache::new(100, Duration::from_secs(300)))),
        }
    }

    pub async fn auto_configure_dns(&self) -> Result<DnsScanResult, VisheraError> {
        log::info!("🚀 Starting automatic DNS configuration scan...");
        
        {
            let mut cache = self.cache.lock().await;
            cache.clear();
        }
        
        let scan_results = self.scan_all_dns_servers_parallel().await?;
        let optimized_config = self.analyze_and_select_servers(&scan_results).await?;
        
        log::info!("✅ DNS auto-configuration completed successfully");
        Ok(optimized_config)
    }

    async fn scan_all_dns_servers_parallel(&self) -> Result<Vec<DnsServerResult>, VisheraError> {
        let total_servers = self.config.resolver_addresses.len();
        log::info!("🔍 Scanning {} DNS servers in parallel...", total_servers);

        let mut tasks = Vec::new();
        
        for server in self.config.resolver_addresses.iter() {
            let server_clone = server.clone();
            let cache = Arc::clone(&self.cache);
            
            tasks.push(tokio::spawn(async move {
                {
                    let cache_guard = cache.lock().await;
                    if let Some(cached_time) = cache_guard.get(&server_clone) {
                        log::debug!("📦 Using cached result for {}: {:.2}ms", server_clone, cached_time.as_secs_f64() * 1000.0);
                        return DnsServerResult {
                            server: server_clone.clone(),
                            response_time: cached_time,
                            success: true,
                            protocol: detect_protocol(&server_clone),
                        };
                    }
                }

                match test_single_dns_with_timeout(&server_clone).await {
                    Ok(response_time) => {
                        let mut cache_guard = cache.lock().await;
                        cache_guard.set(server_clone.clone(), response_time);
                        
                        DnsServerResult {
                            server: server_clone.clone(),
                            response_time,
                            success: true,
                            protocol: detect_protocol(&server_clone),
                        }
                    }
                    Err(_) => {
                        DnsServerResult {
                            server: server_clone.clone(),
                            response_time: Duration::from_secs(10),
                            success: false,
                            protocol: detect_protocol(&server_clone),
                        }
                    }
                }
            }));
        }

        let timeout_duration = Duration::from_secs(30);
        let results = match timeout(timeout_duration, futures::future::join_all(tasks)).await {
            Ok(completed_tasks) => {
                let mut results = Vec::new();
                for task in completed_tasks {
                    match task {
                        Ok(result) => results.push(result),
                        Err(e) => {
                            log::warn!("DNS test task failed: {}", e);
                        }
                    }
                }
                results
            }
            Err(_) => {
                log::warn!("DNS scanning timeout after {:?}", timeout_duration);
                return Err(VisheraError::DnsError("DNS scanning timeout".to_string()));
            }
        };

        let successful_count = results.iter().filter(|r| r.success).count();
        log::info!("📊 DNS scan completed: {}/{} servers successful", successful_count, total_servers);
        
        Ok(results)
    }

    async fn analyze_and_select_servers(&self, results: &[DnsServerResult]) -> Result<DnsScanResult, VisheraError> {
        let mut successful_servers: Vec<&DnsServerResult> = results
            .iter()
            .filter(|r| r.success)
            .collect();

        successful_servers.sort_by(|a, b| a.response_time.cmp(&b.response_time));

        // Для proxy трафика выбираем только TLS/HTTPS серверы
        let best_secure: Vec<String> = successful_servers
            .iter()
            .filter(|r| matches!(r.protocol, DnsProtocol::Tls | DnsProtocol::Https))
            .take(6)
            .map(|r| r.server.clone())
            .collect();

        // Для direct трафика выбираем лучшие серверы любого протокола (UDP, TLS, HTTPS)
        // Исключаем те, которые уже выбраны для proxy, чтобы избежать конфликтов
        let mut best_direct: Vec<String> = successful_servers
            .iter()
            .filter(|r| !best_secure.contains(&r.server)) // Исключаем proxy серверы
            .take(6)
            .map(|r| r.server.clone())
            .collect();

        // Резервные списки для заполнения, если не хватает серверов
        let backup_secure = vec![
            "tls://1.1.1.1".to_string(),
            "tls://1.0.0.1".to_string(),
            "https://dns.cloudflare.com/dns-query".to_string(),
            "tls://8.8.8.8".to_string(),
            "tls://8.8.4.4".to_string(),
            "https://dns.google/dns-query".to_string(),
        ];

        let backup_direct = vec![
            "udp://223.5.5.5".to_string(),
            "udp://223.6.6.6".to_string(),
            "udp://1.1.1.1".to_string(),
            "udp://1.0.0.1".to_string(),
            "udp://8.8.8.8".to_string(),
            "udp://8.8.4.4".to_string(),
            "tls://9.9.9.9".to_string(), // TLS для direct
            "https://dns.quad9.net/dns-query".to_string(), // HTTPS для direct
        ];

        // Дополняем proxy серверы до 6 (только TLS/HTTPS)
        let mut final_secure = best_secure.clone();
        if final_secure.len() < 6 {
            for server in backup_secure {
                if !final_secure.contains(&server) && final_secure.len() < 6 {
                    final_secure.push(server);
                }
            }
        }

        // Дополняем direct серверы до 6 (любые протоколы, исключая proxy серверы)
        if best_direct.len() < 6 {
            for server in backup_direct {
                if !final_secure.contains(&server) && !best_direct.contains(&server) && best_direct.len() < 6 {
                    best_direct.push(server);
                }
            }
        }

        // Общий список для обратной совместимости
        let best_overall: Vec<String> = successful_servers
            .iter()
            .take(8)
            .map(|r| r.server.clone())
            .collect();

        log::info!("📊 DNS Scan Results:");
        log::info!("   Overall best: {:?}", best_overall);
        log::info!("   Secure for proxy (TLS/HTTPS only): {:?}", final_secure);
        log::info!("   Direct (any protocol, excluding proxy): {:?}", best_direct);

        Ok(DnsScanResult {
            best_overall,
            best_secure: final_secure,
            best_udp: best_direct, // Переименуем для ясности - это direct серверы
            total_servers_scanned: results.len(),
            successful_servers: results.iter().filter(|r| r.success).count(),
            average_response_time: self.calculate_average_response_time(results),
            scan_timestamp: chrono::Utc::now(),
        })
    }

    fn calculate_average_response_time(&self, results: &[DnsServerResult]) -> Duration {
        let successful_results: Vec<&DnsServerResult> = results
            .iter()
            .filter(|r| r.success)
            .collect();

        if successful_results.is_empty() {
            return Duration::from_secs(0);
        }

        let total_nanos: u128 = successful_results
            .iter()
            .map(|r| r.response_time.as_nanos())
            .sum();

        Duration::from_nanos((total_nanos / successful_results.len() as u128) as u64)
    }

    pub fn create_optimized_config(&self, scan_result: &DnsScanResult) -> DnsConfig {
        let mut optimized_config = self.config.clone();
        
        optimized_config.resolver_addresses = scan_result.best_overall.clone();
        optimized_config.outbound_addresses = scan_result.best_overall.iter().take(6).cloned().collect();
        optimized_config.direct_addresses = scan_result.best_udp.clone();  // Direct серверы
        optimized_config.proxy_addresses = scan_result.best_secure.clone(); // Proxy серверы
        
        optimized_config
    }

    pub fn generate_singbox_dns_config(&self, scan_result: &DnsScanResult) -> serde_json::Value {
        let optimized_config = self.create_optimized_config(scan_result);

        serde_json::json!({
            "ttl": optimized_config.ttl,
            "enable_rule": optimized_config.enable_rule,
            "test_domain": optimized_config.test_domain,
            "enable_client_subnet": optimized_config.enable_client_subnet,
            "enable_inbound_domain_resolve": optimized_config.enable_inbound_domain_resolve,
            "enable_static_ip": optimized_config.enable_static_ip,
            "proxy_resolve_mode": optimized_config.proxy_resolve_mode,
            "resolver_addresses": optimized_config.resolver_addresses,
            "outbound_addresses": optimized_config.outbound_addresses,
            "direct_addresses": optimized_config.direct_addresses,
            "proxy_addresses": optimized_config.proxy_addresses,
            "client_subnet": optimized_config.client_subnet,
            "client_subnet_latest_update": optimized_config.client_subnet_latest_update,
            "static_ips": optimized_config.static_ips,
            "list": optimized_config.list
        })
    }

    pub async fn clear_cache(&self) {
        let mut cache = self.cache.lock().await;
        cache.clear();
        log::info!("🧹 DNS cache cleared");
    }

    pub async fn get_cache_stats(&self) -> CacheStats {
        let cache = self.cache.lock().await;
        CacheStats {
            total_entries: cache.entries.len(),
            max_entries: cache.max_entries,
        }
    }

    // Сохраняем обратную совместимость со старыми методами
    pub async fn test_dns_servers(&self) -> Result<DnsTestResults, VisheraError> {
        log::info!("Testing DNS servers (legacy method)...");
        let scan_result = self.auto_configure_dns().await?;
        
        let mut results = DnsTestResults::new();
        
        // Конвертируем новые результаты в старый формат
        for server in &scan_result.best_overall {
            if let Ok(response_time) = test_single_dns_with_timeout(server).await {
                results.add_server(server.clone(), response_time);
            }
        }
        
        results.analyze_results();
        Ok(results)
    }

    pub fn get_optimized_dns_config(&self, results: &DnsTestResults) -> serde_json::Value {
        // Создаем временный DnsScanResult из старых результатов
        let scan_result = DnsScanResult {
            best_overall: results.get_best_servers(8),
            best_secure: results.get_fastest_proxy()
                .into_iter()
                .chain(vec![
                    "tls://1.1.1.1".to_string(),
                    "https://dns.cloudflare.com/dns-query".to_string(),
                    "tls://8.8.8.8".to_string(),
                    "tls://1.0.0.1".to_string(),
                    "https://dns.google/dns-query".to_string(),
                    "tls://9.9.9.9".to_string()
                ])
                .take(6)
                .collect(),
            best_udp: results.get_fastest_direct()
                .into_iter()
                .chain(vec![
                    "udp://223.5.5.5".to_string(),
                    "udp://223.6.6.6".to_string(),
                    "udp://1.1.1.1".to_string(),
                    "udp://1.0.0.1".to_string(),
                    "udp://8.8.8.8".to_string(),
                    "udp://8.8.4.4".to_string(),
                    "tls://dns.quad9.net".to_string(),
                    "https://doh.pub/dns-query".to_string()
                ])
                .take(6)
                .collect(),
            total_servers_scanned: 0,
            successful_servers: 0,
            average_response_time: Duration::from_secs(0),
            scan_timestamp: chrono::Utc::now(),
        };
        
        self.generate_singbox_dns_config(&scan_result)
    }
}

// Вспомогательная функция для тестирования DNS с таймаутом
async fn test_single_dns_with_timeout(dns_server: &str) -> Result<Duration, VisheraError> {
    let start = std::time::Instant::now();
    
    let result = match detect_protocol(dns_server) {
        DnsProtocol::Udp => {
            let server = dns_server.strip_prefix("udp://").unwrap_or(dns_server);
            timeout(Duration::from_secs(4), test_udp_dns(server)).await
        }
        DnsProtocol::Tls => {
            let server = dns_server.strip_prefix("tls://").unwrap_or(dns_server);
            timeout(Duration::from_secs(6), test_tls_dns(server)).await
        }
        DnsProtocol::Https => {
            let server = dns_server.strip_prefix("https://").unwrap_or(dns_server);
            timeout(Duration::from_secs(8), test_https_dns(server)).await
        }
    };

    match result {
        Ok(Ok(_)) => Ok(start.elapsed()),
        Ok(Err(e)) => Err(e),
        Err(_) => Err(VisheraError::DnsError("DNS query timeout".to_string())),
    }
}

fn detect_protocol(server: &str) -> DnsProtocol {
    if server.starts_with("tls://") {
        DnsProtocol::Tls
    } else if server.starts_with("https://") {
        DnsProtocol::Https
    } else if server.starts_with("udp://") {
        DnsProtocol::Udp
    } else {
        DnsProtocol::Udp
    }
}

async fn test_udp_dns(server: &str) -> Result<(), VisheraError> {
    let socket = UdpSocket::bind("0.0.0.0:0").await
        .map_err(|e| VisheraError::DnsError(format!("Failed to bind UDP socket: {}", e)))?;
    
    let domain = "google.com";
    let query = build_dns_query(domain);
    
    let server_addr = format!("{}:53", server);
    
    socket.send_to(&query, &server_addr).await
        .map_err(|e| VisheraError::DnsError(format!("Failed to send DNS query: {}", e)))?;

    let mut buf = [0u8; 512];
    
    match socket.recv_from(&mut buf).await {
        Ok((_len, _src)) => Ok(()),
        Err(e) => Err(VisheraError::DnsError(format!("Failed to receive DNS response: {}", e))),
    }
}

async fn test_tls_dns(server: &str) -> Result<(), VisheraError> {
    // Используем reqwest для TLS DNS-over-TLS
    let client = reqwest::Client::builder()
        .danger_accept_invalid_certs(true) // Для тестирования
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|e| VisheraError::DnsError(format!("Failed to create HTTP client: {}", e)))?;

    // Для DoT используем TCP соединение на порт 853
    let url = format!("tcp://{}:853", server);
    
    // В реальной реализации здесь будет установка TLS соединения и отправка DNS запроса
    // Для простоты используем HTTP запрос как заглушку
    let response = client.head(&url).send().await
        .map_err(|e| VisheraError::DnsError(format!("TLS DNS request failed: {}", e)))?;

    if response.status().is_success() {
        Ok(())
    } else {
        Err(VisheraError::DnsError(format!("TLS DNS server returned error: {}", response.status())))
    }
}

async fn test_https_dns(server: &str) -> Result<(), VisheraError> {
    let client = reqwest::Client::builder()
        .danger_accept_invalid_certs(true) // Для тестирования
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|e| VisheraError::DnsError(format!("Failed to create HTTP client: {}", e)))?;

    // Для DoH используем HTTPS запрос
    let url = if server.starts_with("https://") {
        server.to_string()
    } else {
        format!("https://{}/dns-query", server)
    };

    let response = client.head(&url).send().await
        .map_err(|e| VisheraError::DnsError(format!("HTTPS DNS request failed: {}", e)))?;

    if response.status().is_success() {
        Ok(())
    } else {
        Err(VisheraError::DnsError(format!("HTTPS DNS server returned error: {}", response.status())))
    }
}

fn build_dns_query(domain: &str) -> Vec<u8> {
    let mut query = Vec::new();
    
    // Transaction ID
    query.extend_from_slice(&[0x00, 0x00]);
    
    // Flags: Standard query
    query.extend_from_slice(&[0x01, 0x00]);
    
    // Questions: 1
    query.extend_from_slice(&[0x00, 0x01]);
    
    // Answer RRs: 0, Authority RRs: 0, Additional RRs: 0
    query.extend_from_slice(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
    
    // Domain name
    for part in domain.split('.') {
        query.push(part.len() as u8);
        query.extend_from_slice(part.as_bytes());
    }
    query.push(0x00); // End of name
    
    // Type: A, Class: IN
    query.extend_from_slice(&[0x00, 0x01, 0x00, 0x01]);
    
    query
}

#[derive(Debug, Clone, Serialize)]
pub struct DnsServerResult {
    pub server: String,
    pub response_time: Duration,
    pub success: bool,
    pub protocol: DnsProtocol,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum DnsProtocol {
    Udp,
    Tls,
    Https,
}

#[derive(Debug, Clone, Serialize)]
pub struct DnsScanResult {
    pub best_overall: Vec<String>,
    pub best_secure: Vec<String>,
    pub best_udp: Vec<String>,
    pub total_servers_scanned: usize,
    pub successful_servers: usize,
    pub average_response_time: Duration,
    pub scan_timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CacheStats {
    pub total_entries: usize,
    pub max_entries: usize,
}

// Старая структура для обратной совместимости
#[derive(Debug, Clone, Serialize)]
pub struct DnsTestResults {
    servers: HashMap<String, String>,
    best_servers: Vec<String>,
    fastest_direct: Vec<String>,
    fastest_proxy: Vec<String>,
}

impl DnsTestResults {
    pub fn new() -> Self {
        Self {
            servers: HashMap::new(),
            best_servers: Vec::new(),
            fastest_direct: Vec::new(),
            fastest_proxy: Vec::new(),
        }
    }

    pub fn add_server(&mut self, server: String, response_time: Duration) {
        let ms = response_time.as_secs_f64() * 1000.0;
        let formatted_ms = format!("{:.2} ms", ms);
        self.servers.insert(server, formatted_ms);
    }

    pub fn analyze_results(&mut self) {
        let mut servers_with_times: Vec<(String, f64)> = self.servers
            .iter()
            .filter_map(|(server, time_str)| {
                time_str.strip_suffix(" ms")
                    .and_then(|s| s.parse::<f64>().ok())
                    .map(|time| (server.clone(), time))
            })
            .collect();

        servers_with_times.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

        self.best_servers = servers_with_times.iter().map(|(s, _)| s.clone()).collect();

        self.fastest_direct = servers_with_times.iter()
            .map(|(s, _)| s.clone())
            .take(6)
            .collect();

        self.fastest_proxy = servers_with_times.iter()
            .filter(|(s, _)| s.starts_with("tls://") || s.starts_with("https://"))
            .map(|(s, _)| s.clone())
            .take(6)
            .collect();

        if self.fastest_direct.is_empty() {
            self.fastest_direct = vec![
                "udp://223.5.5.5".to_string(),
                "udp://223.6.6.6".to_string(),
                "udp://1.1.1.1".to_string(),
                "udp://1.0.0.1".to_string(),
                "udp://8.8.8.8".to_string(),
                "udp://8.8.4.4".to_string(),
            ];
        }

        if self.fastest_proxy.is_empty() {
            self.fastest_proxy = vec![
                "tls://1.1.1.1".to_string(),
                "https://dns.cloudflare.com/dns-query".to_string(),
                "tls://8.8.8.8".to_string(),
                "tls://1.0.0.1".to_string(),
                "https://dns.google/dns-query".to_string(),
                "tls://9.9.9.9".to_string(),
            ];
        }
    }

    pub fn get_best_servers(&self, count: usize) -> Vec<String> {
        self.best_servers.iter().take(count).cloned().collect()
    }

    pub fn get_fastest_direct(&self) -> Vec<String> {
        self.fastest_direct.clone()
    }

    pub fn get_fastest_proxy(&self) -> Vec<String> {
        self.fastest_proxy.clone()
    }
}