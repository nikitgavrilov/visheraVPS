// src/core/dns.rs
use crate::core::VisheraError;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::UdpSocket;
use tokio::sync::Mutex;
use tokio::time::timeout;
use trust_dns_resolver::config::{ResolverConfig, ResolverOpts};
use trust_dns_resolver::TokioAsyncResolver;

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
                // ==================== ГЛОБАЛЬНЫЕ DNS ====================
                // Cloudflare (США)
                "udp://1.1.1.1".to_string(),
                "udp://1.0.0.1".to_string(),
                "tls://1.1.1.1".to_string(),
                "tls://1.0.0.1".to_string(),
                "https://dns.cloudflare.com/dns-query".to_string(),
                "https://1.1.1.1/dns-query".to_string(),
                "https://1.0.0.1/dns-query".to_string(),
                // Google (США)
                "udp://8.8.8.8".to_string(),
                "udp://8.8.4.4".to_string(),
                "tls://8.8.8.8".to_string(),
                "tls://8.8.4.4".to_string(),
                "https://dns.google/dns-query".to_string(),
                "https://8.8.8.8/dns-query".to_string(),
                "https://8.8.4.4/dns-query".to_string(),
                // Quad9 (Швейцария/США)
                "udp://9.9.9.9".to_string(),
                "udp://149.112.112.112".to_string(),
                "tls://9.9.9.9".to_string(),
                "tls://149.112.112.112".to_string(),
                "https://dns.quad9.net/dns-query".to_string(),
                "https://dns11.quad9.net/dns-query".to_string(),
                // OpenDNS (США)
                "udp://208.67.222.222".to_string(),
                "udp://208.67.220.220".to_string(),
                "https://dns.opendns.com/dns-query".to_string(),
                // ==================== ЕВРОПА ====================
                // Германия
                "udp://89.233.43.71".to_string(), // UncensoredDNS
                "tls://89.233.43.71".to_string(), // UncensoredDNS TLS
                "https://dns.digitale-gesellschaft.ch/dns-query".to_string(), // Швейцария
                // Франция
                "udp://80.67.169.40".to_string(), // FDN
                "udp://80.67.169.12".to_string(), // FDN
                "https://dns.freedns.controld.com/p2".to_string(), // Франция
                // Великобритания
                "udp://94.130.110.185".to_string(), // OpenNIC
                "tls://94.130.110.185".to_string(), // OpenNIC TLS
                // Нидерланды
                "udp://185.121.177.177".to_string(), // OpenNIC
                "udp://169.239.202.202".to_string(), // OpenNIC
                "tls://185.121.177.177".to_string(), // OpenNIC TLS
                // Швеция
                "udp://91.239.100.100".to_string(), // censurfridns
                "tls://91.239.100.100".to_string(), // censurfridns TLS
                // Дания
                "udp://94.247.43.254".to_string(), // OpenNIC
                "tls://94.247.43.254".to_string(), // OpenNIC TLS
                // ==================== СНГ ====================
                // Россия - Яндекс DNS
                "udp://77.88.8.8".to_string(),  // Базовый
                "udp://77.88.8.1".to_string(),  // Базовый
                "udp://77.88.8.88".to_string(), // Безопасный
                "udp://77.88.8.2".to_string(),  // Безопасный
                "udp://77.88.8.7".to_string(),  // Семейный
                "udp://77.88.8.3".to_string(),  // Семейный
                "tls://77.88.8.8".to_string(),  // TLS
                "tls://77.88.8.1".to_string(),  // TLS
                "https://dns.yandex.ru/dns-query".to_string(), // DoH
                "https://dns.yandex.net/dns-query".to_string(), // DoH
                // Россия - Mail.ru
                "udp://95.85.95.85".to_string(),
                "udp://95.85.96.96".to_string(),
                "tls://95.85.95.85".to_string(),
                "https://dns.mail.ru/dns-query".to_string(),
                // Россия - Ростелеком
                "udp://212.48.85.66".to_string(),
                "udp://212.48.85.67".to_string(),
                // Россия - Beeline
                "udp://217.148.72.66".to_string(),
                "udp://217.148.72.67".to_string(),
                // Россия - MTS
                "udp://217.66.152.66".to_string(),
                "udp://217.66.152.67".to_string(),
                // Россия - Megafon
                "udp://95.172.128.66".to_string(),
                "udp://95.172.128.67".to_string(),
                // Казахстан - KazTelecom
                "udp://81.26.176.66".to_string(),
                "udp://81.26.177.66".to_string(),
                // Казахстан - Beeline KZ
                "udp://217.18.25.254".to_string(),
                "udp://217.18.25.255".to_string(),
                // Узбекистан - Uzmobile
                "udp://195.158.12.12".to_string(),
                "udp://195.158.24.24".to_string(),
                // Украина - Kyivstar
                "udp://195.47.253.2".to_string(),
                "udp://195.47.253.3".to_string(),
                // Украина - Ukrtelecom
                "udp://195.78.82.6".to_string(),
                "udp://195.78.82.7".to_string(),
                // Беларусь - ByFly
                "udp://178.172.160.8".to_string(),
                "udp://178.172.160.9".to_string(),
                // ==================== АЗИЯ ====================
                // Китай - AliDNS
                "udp://223.5.5.5".to_string(),
                "udp://223.6.6.6".to_string(),
                "tls://223.5.5.5".to_string(),
                "tls://223.6.6.6".to_string(),
                "https://dns.alidns.com/dns-query".to_string(),
                // Китай - DNSPod
                "udp://119.29.29.29".to_string(),
                "udp://182.254.116.116".to_string(),
                "https://doh.pub/dns-query".to_string(),
                // Китай - 114DNS
                "udp://114.114.114.114".to_string(),
                "udp://114.114.115.115".to_string(),
                // Китай - Baidu
                "udp://180.76.76.76".to_string(),
                // Сингапур
                "udp://101.226.4.6".to_string(),
                // ==================== СПЕЦИАЛИЗИРОВАННЫЕ ====================
                // LibreDNS (Германия) - приватность
                "udp://116.202.176.26".to_string(),
                "tls://116.202.176.26".to_string(),
                "https://doh.libredns.gr/dns-query".to_string(),
                "https://doh.libredns.gr/ads".to_string(),
                // AdGuard DNS (разные регионы)
                "udp://94.140.14.14".to_string(), // Стандартный
                "udp://94.140.15.15".to_string(), // Стандартный
                "tls://94.140.14.14".to_string(), // TLS
                "tls://94.140.15.15".to_string(), // TLS
                "https://dns.adguard-dns.com/dns-query".to_string(), // DoH
                // NextDNS (глобальная сеть)
                "https://dns.nextdns.io/dns-query".to_string(),
                // CleanBrowsing (безопасность)
                "udp://185.228.168.9".to_string(), // Безопасный
                "udp://185.228.169.9".to_string(), // Безопасный
                "https://doh.cleanbrowsing.org/doh/security-filter/".to_string(),
                // Mullvad DNS (Швеция) - приватность
                "udp://194.242.2.2".to_string(),
                "udp://194.242.2.3".to_string(),
                "tls://194.242.2.2".to_string(),
                "tls://194.242.2.3".to_string(),
                "https://doh.mullvad.net/dns-query".to_string(),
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
    resolution_cache: Arc<Mutex<DnsResolutionCache>>,
    cache_file: PathBuf,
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

// Новые структуры для DNS-кеширования
#[derive(Debug, Clone)]
pub struct DnsRecord {
    pub ips: Vec<IpAddr>,
    pub timestamp: Instant,
    pub ttl: Duration,
}

#[derive(Debug)]
pub struct DnsResolutionCache {
    records: HashMap<String, DnsRecord>,
    max_size: usize,
    default_ttl: Duration,
}

impl DnsResolutionCache {
    pub fn new(max_size: usize, default_ttl: Duration) -> Self {
        Self {
            records: HashMap::with_capacity(max_size),
            max_size,
            default_ttl,
        }
    }

    pub fn get(&self, domain: &str) -> Option<Vec<IpAddr>> {
        self.records.get(domain).and_then(|record| {
            if record.timestamp.elapsed() < record.ttl {
                Some(record.ips.clone())
            } else {
                None
            }
        })
    }

    pub fn set(&mut self, domain: &str, ips: Vec<IpAddr>, ttl: Option<Duration>) {
        if self.records.len() >= self.max_size {
            if let Some(oldest_key) = self.find_oldest_key() {
                self.records.remove(&oldest_key);
            }
        }

        let record = DnsRecord {
            ips,
            timestamp: Instant::now(),
            ttl: ttl.unwrap_or(self.default_ttl),
        };

        self.records.insert(domain.to_string(), record);
    }

    pub fn clear(&mut self) {
        self.records.clear();
    }

    pub fn remove(&mut self, domain: &str) -> bool {
        self.records.remove(domain).is_some()
    }

    pub fn size(&self) -> usize {
        self.records.len()
    }

    pub fn cleanup_expired(&mut self) -> usize {
        let before_size = self.records.len();
        let now = Instant::now();
        self.records
            .retain(|_, record| now.duration_since(record.timestamp) < record.ttl);
        before_size - self.records.len()
    }

    fn find_oldest_key(&self) -> Option<String> {
        self.records
            .iter()
            .min_by_key(|(_, record)| record.timestamp)
            .map(|(key, _)| key.clone())
    }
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
            if let Some(oldest_key) = self
                .entries
                .iter()
                .min_by_key(|(_, entry)| entry.timestamp)
                .map(|(k, _)| k.clone())
            {
                self.entries.remove(&oldest_key);
            }
        }

        self.entries.insert(
            server,
            CacheEntry {
                response_time,
                timestamp: Instant::now(),
                ttl: self.default_ttl,
            },
        );
    }

    fn clear(&mut self) {
        self.entries.clear();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsScanResult {
    pub best_overall: Vec<String>,
    pub best_secure: Vec<String>,
    pub best_udp: Vec<String>,
    pub total_servers_scanned: usize,
    pub successful_servers: usize,
    pub average_response_time: Duration,
    pub scan_timestamp: chrono::DateTime<chrono::Utc>,
    pub cache_until: chrono::DateTime<chrono::Utc>,
}

impl DnsScanResult {
    pub fn is_cache_valid(&self) -> bool {
        let now = chrono::Utc::now();
        now < self.cache_until
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CacheInfo {
    pub scan_timestamp: chrono::DateTime<chrono::Utc>,
    pub cache_until: chrono::DateTime<chrono::Utc>,
    pub is_valid: bool,
    pub expires_in: Option<chrono::Duration>,
    pub best_servers_count: usize,
    pub successful_servers: usize,
}

impl DnsTester {
    pub fn new() -> Self {
        let cache_file = PathBuf::from("dns_scan_cache.json");
        Self {
            config: DnsConfig::default(),
            cache: Arc::new(Mutex::new(DnsCache::new(100, Duration::from_secs(300)))),
            resolution_cache: Arc::new(Mutex::new(DnsResolutionCache::new(
                1000,
                Duration::from_secs(3600),
            ))),
            cache_file,
        }
    }

    pub fn with_config(config: DnsConfig) -> Self {
        let cache_file = PathBuf::from("dns_scan_cache.json");
        Self {
            config,
            cache: Arc::new(Mutex::new(DnsCache::new(100, Duration::from_secs(300)))),
            resolution_cache: Arc::new(Mutex::new(DnsResolutionCache::new(
                1000,
                Duration::from_secs(3600),
            ))),
            cache_file,
        }
    }

    pub async fn auto_configure_dns(&self) -> Result<DnsScanResult, VisheraError> {
        // Сначала пытаемся загрузить из кеша
        if let Some(cached_result) = self.load_cached_scan().await? {
            if cached_result.is_cache_valid() {
                log::info!(
                    "📦 Using cached DNS scan results (valid until {})",
                    cached_result.cache_until.format("%H:%M:%S")
                );
                return Ok(cached_result);
            } else {
                log::info!("🧹 DNS cache expired, renewing scan...");
            }
        }

        log::info!("🚀 Starting automatic DNS configuration scan...");

        {
            let mut cache = self.cache.lock().await;
            cache.clear();
        }

        let scan_results = self.scan_all_dns_servers_parallel().await?;
        let optimized_config = self.analyze_and_select_servers(&scan_results).await?;

        // Сохраняем в кеш
        self.save_scan_to_cache(&optimized_config).await?;

        log::info!("✅ DNS auto-configuration completed successfully");
        Ok(optimized_config)
    }

    async fn load_cached_scan(&self) -> Result<Option<DnsScanResult>, VisheraError> {
        if !self.cache_file.exists() {
            return Ok(None);
        }

        let content = fs::read_to_string(&self.cache_file).map_err(|e| {
            log::warn!("Failed to read DNS cache file: {}", e);
            VisheraError::IoError(e)
        })?;

        let cached_result: DnsScanResult = serde_json::from_str(&content).map_err(|e| {
            log::warn!("Failed to parse DNS cache: {}", e);
            VisheraError::JsonError(e)
        })?;

        log::debug!(
            "📦 Loaded DNS cache from file (scanned at {})",
            cached_result.scan_timestamp.format("%H:%M:%S")
        );
        Ok(Some(cached_result))
    }

    async fn save_scan_to_cache(&self, scan_result: &DnsScanResult) -> Result<(), VisheraError> {
        // Создаем копию с обновленным временем кеширования
        let mut cached_result = scan_result.clone();
        cached_result.cache_until = chrono::Utc::now() + chrono::Duration::hours(1);

        let content =
            serde_json::to_string_pretty(&cached_result).map_err(|e| VisheraError::JsonError(e))?;

        fs::write(&self.cache_file, content).map_err(|e| VisheraError::IoError(e))?;

        log::debug!(
            "💾 DNS scan results cached to {:?} (valid for 1 hour)",
            self.cache_file
        );
        Ok(())
    }

    pub async fn clear_scan_cache(&self) -> Result<(), VisheraError> {
        if self.cache_file.exists() {
            fs::remove_file(&self.cache_file).map_err(|e| VisheraError::IoError(e))?;
            log::info!("🧹 DNS scan cache cleared");
        }
        Ok(())
    }

    pub async fn get_cache_info(&self) -> Result<Option<CacheInfo>, VisheraError> {
        if let Some(cached_result) = self.load_cached_scan().await? {
            let now = chrono::Utc::now();
            let is_valid = cached_result.is_cache_valid();
            let expires_in = if is_valid {
                Some(cached_result.cache_until - now)
            } else {
                None
            };

            Ok(Some(CacheInfo {
                scan_timestamp: cached_result.scan_timestamp,
                cache_until: cached_result.cache_until,
                is_valid,
                expires_in,
                best_servers_count: cached_result.best_overall.len(),
                successful_servers: cached_result.successful_servers,
            }))
        } else {
            Ok(None)
        }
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
                        log::debug!(
                            "📦 Using cached result for {}: {:.2}ms",
                            server_clone,
                            cached_time.as_secs_f64() * 1000.0
                        );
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
                    Err(_) => DnsServerResult {
                        server: server_clone.clone(),
                        response_time: Duration::from_secs(10),
                        success: false,
                        protocol: detect_protocol(&server_clone),
                    },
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
        log::info!(
            "📊 DNS scan completed: {}/{} servers successful",
            successful_count,
            total_servers
        );

        Ok(results)
    }

    async fn analyze_and_select_servers(
        &self,
        results: &[DnsServerResult],
    ) -> Result<DnsScanResult, VisheraError> {
        let mut successful_servers: Vec<&DnsServerResult> =
            results.iter().filter(|r| r.success).collect();

        successful_servers.sort_by(|a, b| a.response_time.cmp(&b.response_time));

        let best_secure: Vec<String> = successful_servers
            .iter()
            .filter(|r| matches!(r.protocol, DnsProtocol::Tls | DnsProtocol::Https))
            .take(6)
            .map(|r| r.server.clone())
            .collect();

        let mut best_direct: Vec<String> = successful_servers
            .iter()
            .filter(|r| !best_secure.contains(&r.server))
            .take(6)
            .map(|r| r.server.clone())
            .collect();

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
            "tls://9.9.9.9".to_string(),
            "https://dns.quad9.net/dns-query".to_string(),
        ];

        let mut final_secure = best_secure.clone();
        if final_secure.len() < 6 {
            for server in backup_secure {
                if !final_secure.contains(&server) && final_secure.len() < 6 {
                    final_secure.push(server);
                }
            }
        }

        if best_direct.len() < 6 {
            for server in backup_direct {
                if !final_secure.contains(&server)
                    && !best_direct.contains(&server)
                    && best_direct.len() < 6
                {
                    best_direct.push(server);
                }
            }
        }

        let best_overall: Vec<String> = successful_servers
            .iter()
            .take(8)
            .map(|r| r.server.clone())
            .collect();

        log::info!("📊 DNS Scan Results:");
        log::info!("   Overall best: {:?}", best_overall);
        log::info!("   Secure for proxy (TLS/HTTPS only): {:?}", final_secure);
        log::info!(
            "   Direct (any protocol, excluding proxy): {:?}",
            best_direct
        );

        Ok(DnsScanResult {
            best_overall,
            best_secure: final_secure,
            best_udp: best_direct,
            total_servers_scanned: results.len(),
            successful_servers: results.iter().filter(|r| r.success).count(),
            average_response_time: self.calculate_average_response_time(results),
            scan_timestamp: chrono::Utc::now(),
            cache_until: chrono::Utc::now() + chrono::Duration::hours(1),
        })
    }

    fn calculate_average_response_time(&self, results: &[DnsServerResult]) -> Duration {
        let successful_results: Vec<&DnsServerResult> =
            results.iter().filter(|r| r.success).collect();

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
        optimized_config.outbound_addresses =
            scan_result.best_overall.iter().take(6).cloned().collect();
        optimized_config.direct_addresses = scan_result.best_udp.clone();
        optimized_config.proxy_addresses = scan_result.best_secure.clone();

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

    // Новые методы для DNS-кеширования
    pub async fn resolve_domain_with_cache(
        &self,
        domain: &str,
    ) -> Result<Vec<IpAddr>, VisheraError> {
        let domain = domain.to_lowercase();

        {
            let cache_guard = self.resolution_cache.lock().await;
            if let Some(ips) = cache_guard.get(&domain) {
                log::debug!("📦 DNS cache hit for: {}", domain);
                return Ok(ips);
            }
        }

        log::debug!("🔍 Resolving domain: {}", domain);

        // Исправление: TokioAsyncResolver::tokio возвращает Resolver напрямую, не Result
        let resolver =
            TokioAsyncResolver::tokio(ResolverConfig::default(), ResolverOpts::default());

        let lookup = resolver.lookup_ip(domain.as_str()).await.map_err(|e| {
            VisheraError::DnsError(format!("DNS resolution failed for {}: {}", domain, e))
        })?;

        let ips: Vec<IpAddr> = lookup.iter().collect();

        if !ips.is_empty() {
            let mut cache_guard = self.resolution_cache.lock().await;
            cache_guard.set(&domain, ips.clone(), None);
            log::debug!("✅ Resolved {} to {} IPs, cached", domain, ips.len());
        } else {
            log::warn!("⚠️ No IP addresses found for domain: {}", domain);
        }

        Ok(ips)
    }

    pub async fn resolve_domains_batch(
        &self,
        domains: &[String],
    ) -> Result<HashMap<String, Vec<IpAddr>>, VisheraError> {
        let mut results = HashMap::new();
        let mut domains_to_resolve = Vec::new();

        {
            let cache_guard = self.resolution_cache.lock().await;
            for domain in domains {
                if let Some(ips) = cache_guard.get(domain) {
                    results.insert(domain.clone(), ips);
                } else {
                    domains_to_resolve.push(domain.clone());
                }
            }
        }

        if !domains_to_resolve.is_empty() {
            log::info!("🔍 Batch resolving {} domains", domains_to_resolve.len());

            for domain in domains_to_resolve {
                match self.resolve_domain_with_cache(&domain).await {
                    Ok(ips) => {
                        results.insert(domain, ips);
                    }
                    Err(e) => {
                        log::warn!("Failed to resolve {}: {}", domain, e);
                    }
                }

                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }

        Ok(results)
    }

    pub async fn get_resolution_cache_stats(&self) -> ResolutionCacheStats {
        let cache_guard = self.resolution_cache.lock().await;
        ResolutionCacheStats {
            total_entries: cache_guard.size(),
            max_entries: cache_guard.max_size,
        }
    }

    pub async fn clear_resolution_cache(&self) {
        let mut cache_guard = self.resolution_cache.lock().await;
        cache_guard.clear();
        log::info!("🧹 DNS resolution cache cleared");
    }

    pub async fn cleanup_expired_resolutions(&self) -> usize {
        let mut cache_guard = self.resolution_cache.lock().await;
        let removed = cache_guard.cleanup_expired();

        if removed > 0 {
            log::info!("🧹 Cleaned up {} expired DNS resolutions", removed);
        }

        removed
    }

    // Старые методы для обратной совместимости
    pub async fn test_dns_servers(&self) -> Result<DnsTestResults, VisheraError> {
        log::info!("Testing DNS servers (legacy method)...");
        let scan_result = self.auto_configure_dns().await?;

        let mut results = DnsTestResults::new();

        for server in &scan_result.best_overall {
            if let Ok(response_time) = test_single_dns_with_timeout(server).await {
                results.add_server(server.clone(), response_time);
            }
        }

        results.analyze_results();
        Ok(results)
    }

    pub fn get_optimized_dns_config(&self, results: &DnsTestResults) -> serde_json::Value {
        let scan_result = DnsScanResult {
            best_overall: results.get_best_servers(8),
            best_secure: results
                .get_fastest_proxy()
                .into_iter()
                .chain(vec![
                    "tls://1.1.1.1".to_string(),
                    "https://dns.cloudflare.com/dns-query".to_string(),
                    "tls://8.8.8.8".to_string(),
                    "tls://1.0.0.1".to_string(),
                    "https://dns.google/dns-query".to_string(),
                    "tls://9.9.9.9".to_string(),
                ])
                .take(6)
                .collect(),
            best_udp: results
                .get_fastest_direct()
                .into_iter()
                .chain(vec![
                    "udp://223.5.5.5".to_string(),
                    "udp://223.6.6.6".to_string(),
                    "udp://1.1.1.1".to_string(),
                    "udp://1.0.0.1".to_string(),
                    "udp://8.8.8.8".to_string(),
                    "udp://8.8.4.4".to_string(),
                    "tls://dns.quad9.net".to_string(),
                    "https://doh.pub/dns-query".to_string(),
                ])
                .take(6)
                .collect(),
            total_servers_scanned: 0,
            successful_servers: 0,
            average_response_time: Duration::from_secs(0),
            scan_timestamp: chrono::Utc::now(),
            cache_until: chrono::Utc::now() + chrono::Duration::hours(1),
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
    let socket = UdpSocket::bind("0.0.0.0:0")
        .await
        .map_err(|e| VisheraError::DnsError(format!("Failed to bind UDP socket: {}", e)))?;

    let domain = "google.com";
    let query = build_dns_query(domain);

    let server_addr = format!("{}:53", server);

    socket
        .send_to(&query, &server_addr)
        .await
        .map_err(|e| VisheraError::DnsError(format!("Failed to send DNS query: {}", e)))?;

    let mut buf = [0u8; 512];

    match socket.recv_from(&mut buf).await {
        Ok((_len, _src)) => Ok(()),
        Err(e) => Err(VisheraError::DnsError(format!(
            "Failed to receive DNS response: {}",
            e
        ))),
    }
}

async fn test_tls_dns(server: &str) -> Result<(), VisheraError> {
    let client = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|e| VisheraError::DnsError(format!("Failed to create HTTP client: {}", e)))?;

    let url = format!("tcp://{}:853", server);

    let response = client
        .head(&url)
        .send()
        .await
        .map_err(|e| VisheraError::DnsError(format!("TLS DNS request failed: {}", e)))?;

    if response.status().is_success() {
        Ok(())
    } else {
        Err(VisheraError::DnsError(format!(
            "TLS DNS server returned error: {}",
            response.status()
        )))
    }
}

async fn test_https_dns(server: &str) -> Result<(), VisheraError> {
    let client = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|e| VisheraError::DnsError(format!("Failed to create HTTP client: {}", e)))?;

    let url = if server.starts_with("https://") {
        server.to_string()
    } else {
        format!("https://{}/dns-query", server)
    };

    let response = client
        .head(&url)
        .send()
        .await
        .map_err(|e| VisheraError::DnsError(format!("HTTPS DNS request failed: {}", e)))?;

    if response.status().is_success() {
        Ok(())
    } else {
        Err(VisheraError::DnsError(format!(
            "HTTPS DNS server returned error: {}",
            response.status()
        )))
    }
}

fn build_dns_query(domain: &str) -> Vec<u8> {
    let mut query = Vec::new();

    query.extend_from_slice(&[0x00, 0x00]);
    query.extend_from_slice(&[0x01, 0x00]);
    query.extend_from_slice(&[0x00, 0x01]);
    query.extend_from_slice(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);

    for part in domain.split('.') {
        query.push(part.len() as u8);
        query.extend_from_slice(part.as_bytes());
    }
    query.push(0x00);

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
pub struct CacheStats {
    pub total_entries: usize,
    pub max_entries: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResolutionCacheStats {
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
        let mut servers_with_times: Vec<(String, f64)> = self
            .servers
            .iter()
            .filter_map(|(server, time_str)| {
                time_str
                    .strip_suffix(" ms")
                    .and_then(|s| s.parse::<f64>().ok())
                    .map(|time| (server.clone(), time))
            })
            .collect();

        servers_with_times
            .sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

        self.best_servers = servers_with_times.iter().map(|(s, _)| s.clone()).collect();

        self.fastest_direct = servers_with_times
            .iter()
            .map(|(s, _)| s.clone())
            .take(6)
            .collect();

        self.fastest_proxy = servers_with_times
            .iter()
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
