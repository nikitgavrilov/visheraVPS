use crate::error::VisheraError;
use lru::LruCache;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::net::IpAddr;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::UdpSocket;
use tokio::sync::{Mutex, Semaphore};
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
                "udp://1.1.1.1".to_string(),
                "udp://1.0.0.1".to_string(),
                "tls://1.1.1.1".to_string(),
                "tls://1.0.0.1".to_string(),
                "https://dns.cloudflare.com/dns-query".to_string(),
                "udp://8.8.8.8".to_string(),
                "udp://8.8.4.4".to_string(),
                "tls://8.8.8.8".to_string(),
                "tls://8.8.4.4".to_string(),
                "https://dns.google/dns-query".to_string(),
                "udp://9.9.9.9".to_string(),
                "tls://9.9.9.9".to_string(),
                "https://dns.quad9.net/dns-query".to_string(),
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
    performance_metrics: Arc<PerformanceMetrics>,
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

#[derive(Debug, Clone)]
pub struct DnsRecord {
    pub ips: Vec<IpAddr>,
    pub timestamp: Instant,
    pub ttl: Duration,
}

#[derive(Debug)]
pub struct DnsResolutionCache {
    records: Mutex<LruCache<String, DnsRecord>>,
    default_ttl: Duration,
}

impl DnsResolutionCache {
    pub fn new(max_size: usize, default_ttl: Duration) -> Self {
        let cap = NonZeroUsize::new(max_size.max(1)).unwrap_or(NonZeroUsize::new(1000).unwrap());
        Self {
            records: Mutex::new(LruCache::new(cap)),
            default_ttl,
        }
    }

    pub async fn get(&self, domain: &str) -> Option<Vec<IpAddr>> {
        let mut cache = self.records.lock().await;
        if let Some(record) = cache.get(domain) {
            if record.timestamp.elapsed() < record.ttl {
                Some(record.ips.clone())
            } else {
                cache.pop(domain);
                None
            }
        } else {
            None
        }
    }

    pub async fn set(&self, domain: &str, ips: Vec<IpAddr>, ttl: Option<Duration>) {
        let record = DnsRecord {
            ips,
            timestamp: Instant::now(),
            ttl: ttl.unwrap_or(self.default_ttl),
        };

        let mut cache = self.records.lock().await;
        cache.put(domain.to_string(), record);
    }

    pub async fn clear(&self) {
        let mut cache = self.records.lock().await;
        cache.clear();
    }

    pub async fn remove(&self, domain: &str) -> bool {
        let mut cache = self.records.lock().await;
        cache.pop(domain).is_some()
    }

    pub async fn size(&self) -> usize {
        let cache = self.records.lock().await;
        cache.len()
    }

    pub async fn cleanup_expired(&self) -> usize {
        let mut cache = self.records.lock().await;
        let before_size = cache.len();
        let now = Instant::now();

        // Собираем ключи для удаления в отдельном блоке чтобы освободить borrow
        let keys_to_remove: Vec<String> = {
            cache
                .iter()
                .filter_map(|(key, record)| {
                    if now.duration_since(record.timestamp) >= record.ttl {
                        Some(key.clone())
                    } else {
                        None
                    }
                })
                .collect()
        };

        // Удаляем просроченные записи
        for key in keys_to_remove {
            cache.pop(&key);
        }

        before_size - cache.len()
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

#[derive(Debug)]
struct PerformanceMetrics {
    dns_queries: std::sync::atomic::AtomicU64,
}

impl PerformanceMetrics {
    fn new() -> Self {
        Self {
            dns_queries: std::sync::atomic::AtomicU64::new(0),
        }
    }

    fn record_dns_query(&self) {
        self.dns_queries
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    fn get_dns_queries(&self) -> u64 {
        self.dns_queries.load(std::sync::atomic::Ordering::Relaxed)
    }
}

impl DnsTester {
    pub fn new() -> Self {
        let cache_file = crate::get_app_data_file("dns_scan_cache.json")
            .unwrap_or_else(|_| PathBuf::from("dns_scan_cache.json"));
        Self {
            config: DnsConfig::default(),
            cache: Arc::new(Mutex::new(DnsCache::new(100, Duration::from_secs(300)))),
            resolution_cache: Arc::new(Mutex::new(DnsResolutionCache::new(
                1000,
                Duration::from_secs(3600),
            ))),
            cache_file,
            performance_metrics: Arc::new(PerformanceMetrics::new()),
        }
    }

    pub fn with_config(config: DnsConfig) -> Self {
        let cache_file = crate::get_app_data_file("dns_scan_cache.json")
            .unwrap_or_else(|_| PathBuf::from("dns_scan_cache.json"));
        Self {
            config,
            cache: Arc::new(Mutex::new(DnsCache::new(100, Duration::from_secs(300)))),
            resolution_cache: Arc::new(Mutex::new(DnsResolutionCache::new(
                1000,
                Duration::from_secs(3600),
            ))),
            cache_file,
            performance_metrics: Arc::new(PerformanceMetrics::new()),
        }
    }

    pub fn start_cleanup_tasks(&self) {
        let resolution_cache = Arc::clone(&self.resolution_cache);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(300));
            loop {
                interval.tick().await;
                let cache = resolution_cache.lock().await;
                let cleaned = cache.cleanup_expired().await;
                if cleaned > 0 {
                    log::debug!("Cleaned up {} expired DNS resolutions", cleaned);
                }
            }
        });
    }

    pub async fn auto_configure_dns(&self) -> Result<DnsScanResult, VisheraError> {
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

        let semaphore = Arc::new(Semaphore::new(5));
        let mut tasks = Vec::new();

        for server in self.config.resolver_addresses.iter() {
            let permit = semaphore.clone().acquire_owned().await.ok();
            let server_clone = server.clone();
            let cache = Arc::clone(&self.cache);

            tasks.push(tokio::spawn(async move {
                let _permit = permit;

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

        // ИСПРАВЛЕНО: Приводим результат деления к u64 для from_nanos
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

    pub async fn resolve_domain_with_cache(
        &self,
        domain: &str,
    ) -> Result<Vec<IpAddr>, VisheraError> {
        self.performance_metrics.record_dns_query();

        let domain = domain.to_lowercase();

        {
            let cache_guard = self.resolution_cache.lock().await;
            if let Some(ips) = cache_guard.get(&domain).await {
                log::debug!("📦 DNS cache hit for: {}", domain);
                return Ok(ips);
            }
        }

        log::debug!("🔍 Resolving domain: {}", domain);

        let resolver =
            TokioAsyncResolver::tokio(ResolverConfig::default(), ResolverOpts::default());

        let lookup = resolver.lookup_ip(domain.as_str()).await.map_err(|e| {
            VisheraError::DnsError(format!("DNS resolution failed for {}: {}", domain, e))
        })?;

        let ips: Vec<IpAddr> = lookup.iter().collect();

        if !ips.is_empty() {
            let cache_guard = self.resolution_cache.lock().await;
            cache_guard.set(&domain, ips.clone(), None).await;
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
        let chunk_size = 10;
        let mut results = HashMap::new();

        for chunk in domains.chunks(chunk_size) {
            let futures: Vec<_> = chunk
                .iter()
                .map(|domain| self.resolve_domain_with_cache(domain))
                .collect();

            let chunk_results = futures::future::join_all(futures).await;

            for (domain, result) in chunk.iter().zip(chunk_results) {
                if let Ok(ips) = result {
                    results.insert(domain.clone(), ips);
                }
            }

            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        Ok(results)
    }

    pub async fn get_resolution_cache_stats(&self) -> ResolutionCacheStats {
        let cache_guard = self.resolution_cache.lock().await;
        ResolutionCacheStats {
            total_entries: cache_guard.size().await,
            max_entries: 1000,
        }
    }

    pub async fn clear_resolution_cache(&self) {
        let cache_guard = self.resolution_cache.lock().await;
        cache_guard.clear().await;
        log::info!("🧹 DNS resolution cache cleared");
    }

    pub async fn cleanup_expired_resolutions(&self) -> usize {
        let cache_guard = self.resolution_cache.lock().await;
        let removed = cache_guard.cleanup_expired().await;

        if removed > 0 {
            log::info!("🧹 Cleaned up {} expired DNS resolutions", removed);
        }

        removed
    }

    pub fn get_performance_metrics(&self) -> u64 {
        self.performance_metrics.get_dns_queries()
    }
}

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
        .use_rustls_tls()
        .danger_accept_invalid_certs(true)
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|e| VisheraError::DnsError(format!("Failed to create HTTP client: {}", e)))?;

    let url = format!("https://{}:853", server);

    let response = client
        .get(&url)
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
        .use_rustls_tls()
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
        .get(&url)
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
