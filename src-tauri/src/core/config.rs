// src/core/config.rs

use crate::core::auth::UserSession;
use crate::error::VisheraError;
use crate::services::dns::{DnsScanResult, DnsTester};
use crate::utils::constants::{
    API_SECRET, CONTROLLER_HOST, CONTROLLER_PORT, INET4_ADDRESS, TUN_INTERFACE, TUN_MTU,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use url::Url;

static FALLBACK_DIRECT_SERVERS: &[&str] = &[
    "udp://223.5.5.5",
    "udp://223.6.6.6",
    "udp://1.1.1.1",
    "udp://1.0.0.1",
    "udp://8.8.8.8",
    "udp://8.8.4.4",
];

static FALLBACK_PROXY_SERVERS: &[&str] = &[
    "tls://1.1.1.1",
    "tls://1.0.0.1",
    "https://dns.cloudflare.com/dns-query",
    "tls://8.8.8.8",
    "tls://8.8.4.4",
    "https://dns.google/dns-query",
];

pub const ALLOWED_RULE_FILES: &[&str] = &["custom_routing_ru.json", "custom_routing.json"];

#[derive(Clone, Copy, PartialEq, Debug, Deserialize, Serialize)]
pub enum RoutingMode {
    Global,
    CustomRu,
    Custom,
}

impl std::str::FromStr for RoutingMode {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "global" => Ok(RoutingMode::Global),
            "custom ru" => Ok(RoutingMode::CustomRu),
            "custom" => Ok(RoutingMode::Custom),
            _ => Err(format!("Unknown routing mode: {}", s)),
        }
    }
}

impl std::fmt::Display for RoutingMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RoutingMode::Global => write!(f, "global"),
            RoutingMode::CustomRu => write!(f, "custom ru"),
            RoutingMode::Custom => write!(f, "custom"),
        }
    }
}

pub fn validate_rule_filename(filename: &str) -> Result<String, VisheraError> {
    if std::path::Path::new(filename)
        .file_name()
        .and_then(|s| s.to_str())
        != Some(filename)
    {
        return Err(VisheraError::InvalidConfig(
            "Path traversal detected or invalid filename".to_string(),
        ));
    }
    if !ALLOWED_RULE_FILES.contains(&filename) {
        return Err(VisheraError::InvalidConfig(format!(
            "Rule file '{}' not allowed",
            filename
        )));
    }
    Ok(filename.to_string())
}

struct DnsRouteData {
    proxy_domains: Vec<String>,
    proxy_suffixes: Vec<String>,
    proxy_keywords: Vec<String>,
    direct_domains: Vec<String>,
    direct_suffixes: Vec<String>,
    direct_keywords: Vec<String>,
}

impl DnsRouteData {
    fn new() -> Self {
        Self {
            proxy_domains: Vec::new(),
            proxy_suffixes: Vec::new(),
            proxy_keywords: Vec::new(),
            direct_domains: Vec::new(),
            direct_suffixes: Vec::new(),
            direct_keywords: Vec::new(),
        }
    }
}

fn extract_domains_from_rules(rules: &[serde_json::Value]) -> DnsRouteData {
    let mut data = DnsRouteData::new();
    for rule in rules {
        let outbound = rule.get("outbound").and_then(|v| v.as_str()).unwrap_or("");

        let action = rule.get("action").and_then(|v| v.as_str()).unwrap_or("");

        let (domains_target, suffixes_target, keywords_target) = if outbound == "proxy" {
            (
                &mut data.proxy_domains,
                &mut data.proxy_suffixes,
                &mut data.proxy_keywords,
            )
        } else if outbound == "direct" || outbound == "block" || action == "reject" {
            (
                &mut data.direct_domains,
                &mut data.direct_suffixes,
                &mut data.direct_keywords,
            )
        } else {
            continue;
        };

        if let Some(arr) = rule.get("domain").and_then(|v| v.as_array()) {
            for d in arr {
                if let Some(s) = d.as_str() {
                    domains_target.push(s.to_string());
                }
            }
        }
        if let Some(arr) = rule.get("domain_suffix").and_then(|v| v.as_array()) {
            for d in arr {
                if let Some(s) = d.as_str() {
                    suffixes_target.push(s.to_string());
                }
            }
        }
        if let Some(arr) = rule.get("domain_keyword").and_then(|v| v.as_array()) {
            for d in arr {
                if let Some(s) = d.as_str() {
                    keywords_target.push(s.to_string());
                }
            }
        }
    }
    data
}

fn transform_legacy_rule(mut rule: serde_json::Value) -> serde_json::Value {
    if let Some(obj) = rule.as_object_mut() {
        if let Some(outbound) = obj
            .get("outbound")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
        {
            if outbound == "block" {
                obj.remove("outbound");
                obj.insert("action".to_string(), "reject".into());
            } else if outbound == "dns-out" {
                obj.remove("outbound");
                obj.insert("action".to_string(), "hijack-dns".into());
            }
        }
    }
    rule
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VisheraConfig {
    pub proxy_outbounds: Vec<serde_json::Value>,
    pub active_tag: String,
    pub routing_mode: RoutingMode,
    pub rule_set_path: Option<String>,
    pub custom_rule_set_path: Option<String>,
    pub dns_config: Option<serde_json::Value>,
    #[serde(skip_serializing, skip_deserializing)]
    pub dns_scan_result: Option<DnsScanResult>,
}

impl VisheraConfig {
    // Getter для active_tag
    pub fn get_active_tag(&self) -> &str {
        &self.active_tag
    }

    pub async fn from_vless_uri(uri: &str) -> Result<Self, VisheraError> {
        let outbound = Self::parse_vless_uri(uri, "proxy-node")?;
        Self::create_base_config(vec![outbound], "proxy-node".to_string()).await
    }

    pub async fn from_user_session(
        session: &UserSession,
        active_location: &str,
    ) -> Result<Self, VisheraError> {
        let mut outbounds = Vec::new();

        for (loc_key, uri) in &session.servers {
            if uri.is_empty() {
                continue;
            }
            match Self::parse_vless_uri(uri, loc_key) {
                Ok(outbound) => outbounds.push(outbound),
                Err(e) => log::warn!("Skipping invalid server {}: {}", loc_key, e),
            }
        }

        if outbounds.is_empty() {
            return Err(VisheraError::InvalidConfig(
                "No valid servers in session".into(),
            ));
        }

        Self::create_base_config(outbounds, active_location.to_string()).await
    }

    async fn create_base_config(
        proxy_outbounds: Vec<serde_json::Value>,
        active_tag: String,
    ) -> Result<Self, VisheraError> {
        let mut loaded_dns_config = None;
        let mut loaded_scan_result = None;
        let dns_tester = DnsTester::new();
        match dns_tester.load_cached_scan().await {
            Ok(Some(scan)) => {
                let status_msg = if scan.is_cache_valid() {
                    format!(
                        "Fresh (Expires in {} min)",
                        (scan.cache_until - chrono::Utc::now()).num_minutes()
                    )
                } else {
                    "Expired".to_string()
                };
                log::info!("⚡ Auto-DNS Config Loaded: {}", status_msg);
                loaded_dns_config = Some(dns_tester.generate_singbox_dns_config(&scan));
                loaded_scan_result = Some(scan);
            }
            Ok(None) => log::info!("ℹ️ No DNS scan results found. Using fallback."),
            Err(e) => log::warn!("⚠️ DNS Cache Read Error: {}", e),
        }

        Ok(VisheraConfig {
            proxy_outbounds,
            active_tag,
            routing_mode: RoutingMode::Global,
            rule_set_path: Some("custom_routing_ru.json".to_string()),
            custom_rule_set_path: Some("custom_routing.json".to_string()),
            dns_config: loaded_dns_config,
            dns_scan_result: loaded_scan_result,
        })
    }

    fn parse_vless_uri(uri: &str, tag: &str) -> Result<serde_json::Value, VisheraError> {
        let url = Url::parse(uri)?;
        if url.scheme() != "vless" {
            return Err(VisheraError::InvalidConfig(format!(
                "Scheme must be 'vless' for {}",
                tag
            )));
        }
        let uuid = url.username();
        let server = url
            .host_str()
            .ok_or_else(|| VisheraError::InvalidConfig("No host".into()))?
            .to_string();
        let port = url.port().unwrap_or(443);
        let q: HashMap<String, String> = url.query_pairs().into_owned().collect();

        let mut outbound = serde_json::Map::new();
        outbound.insert("type".to_string(), "vless".into());
        outbound.insert("tag".to_string(), tag.into());
        outbound.insert("server".to_string(), server.into());
        outbound.insert("server_port".to_string(), port.into());
        outbound.insert("uuid".to_string(), uuid.into());
        if let Some(flow) = q.get("flow") {
            if !flow.is_empty() && flow != "none" {
                outbound.insert("flow".to_string(), flow.as_str().into());
            }
        }
        if q.get("type").map(|s| s.as_str()) == Some("tcp") {
            outbound.insert("packet_encoding".to_string(), "xudp".into());
        }
        let mut tls = serde_json::Map::new();
        tls.insert("enabled".to_string(), true.into());
        tls.insert(
            "server_name".to_string(),
            q.get("sni").unwrap_or(&"".to_string()).as_str().into(),
        );
        tls.insert("insecure".to_string(), false.into());
        tls.insert("alpn".to_string(), serde_json::json!(["h2", "http/1.1"]));
        let mut reality = serde_json::Map::new();
        reality.insert("enabled".to_string(), true.into());
        reality.insert(
            "public_key".to_string(),
            q.get("pbk").unwrap_or(&"".to_string()).as_str().into(),
        );
        if let Some(sid) = q.get("sid") {
            reality.insert("short_id".to_string(), sid.as_str().into());
        }
        tls.insert("reality".to_string(), serde_json::Value::Object(reality));
        let mut utls = serde_json::Map::new();
        utls.insert("enabled".to_string(), true.into());
        utls.insert(
            "fingerprint".to_string(),
            q.get("fp").unwrap_or(&"chrome".to_string()).as_str().into(),
        );
        tls.insert("utls".to_string(), serde_json::Value::Object(utls));
        outbound.insert("tls".to_string(), serde_json::Value::Object(tls));

        Ok(serde_json::Value::Object(outbound))
    }

    pub async fn resolve_server_ip(&mut self) -> Result<(), String> {
        let mut resolved_count = 0;

        for outbound in &mut self.proxy_outbounds {
            if let Some(obj) = outbound.as_object_mut() {
                if let Some(server_val) = obj.get("server").and_then(|v| v.as_str()) {
                    let host = server_val.to_string();
                    if host.parse::<std::net::IpAddr>().is_ok() {
                        continue;
                    }

                    match tokio::net::lookup_host(format!("{}:443", host)).await {
                        Ok(mut addrs) => {
                            if let Some(socket_addr) = addrs.find(|addr| addr.is_ipv4()) {
                                let ip = socket_addr.ip().to_string();
                                obj.insert("server".to_string(), serde_json::Value::String(ip));
                                resolved_count += 1;
                            }
                        }
                        Err(e) => {
                            log::warn!("⚠️ DNS Lookup failed for {}: {}. Connection might fail if switched.", host, e);
                        }
                    }
                }
            }
        }

        if resolved_count > 0 {
            log::info!(
                "✅ Batch resolved {} server IPs to prevent DNS loops.",
                resolved_count
            );
        }
        Ok(())
    }

    fn get_all_server_ips(&self) -> Vec<String> {
        let mut ips = Vec::new();
        for outbound in &self.proxy_outbounds {
            if let Some(server) = outbound.get("server").and_then(|v| v.as_str()) {
                if server.parse::<std::net::Ipv4Addr>().is_ok() {
                    ips.push(format!("{}/32", server));
                }
            }
        }
        ips
    }

    pub async fn to_singbox_config(&self) -> Result<String, VisheraError> {
        self.validate()?;

        let server_ips = self.get_all_server_ips();
        if !server_ips.is_empty() {
            log::info!(
                "🛡️ Whitelisting {} server IPs from VPN tunnel.",
                server_ips.len()
            );
        }

        let (route_rules, final_outbound) = match self.routing_mode {
            RoutingMode::Global => (self.generate_global_rules(server_ips), "proxy".to_string()),
            RoutingMode::CustomRu => {
                self.read_rules_from_config("custom_routing_ru.json", server_ips)
                    .await?
            }
            RoutingMode::Custom => {
                self.read_rules_from_config("custom_routing.json", server_ips)
                    .await?
            }
        };
        let dns_route_data = extract_domains_from_rules(&route_rules);
        let dns_block = self.generate_dynamic_dns_config(&dns_route_data, &final_outbound);

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .subsec_nanos();
        let dynamic_tun_name = format!("{}-{}", TUN_INTERFACE, timestamp % 10000);

        let cache_db_path = crate::get_app_data_file("cache.db")?
            .to_string_lossy()
            .to_string();

        let mut proxy_tags: Vec<String> = self
            .proxy_outbounds
            .iter()
            .filter_map(|o| o.get("tag").and_then(|t| t.as_str()).map(|s| s.to_string()))
            .collect();

        proxy_tags.push("direct".to_string());

        let selector_outbound = serde_json::json!({
            "type": "selector",
            "tag": "proxy",
            "outbounds": proxy_tags,
            "default": self.active_tag,
            "interrupt_exist_connections": true
        });

        let mut final_outbounds = vec![selector_outbound];
        final_outbounds.extend(self.proxy_outbounds.clone());
        final_outbounds.push(serde_json::json!({ "type": "direct", "tag": "direct" }));

        let config = serde_json::json!({
            "log": { "level": "info", "timestamp": true },
            "experimental": {
                "cache_file": { "enabled": true, "path": cache_db_path, "store_fakeip": true },
                "clash_api": {
                    "external_controller": format!("{}:{}", CONTROLLER_HOST, CONTROLLER_PORT),
                    "secret": API_SECRET,
                    "default_mode": "Rule"
                }
            },
            "dns": dns_block,
            "inbounds": [
                {
                    "type": "tun",
                    "tag": "tun-in",
                    "interface_name": dynamic_tun_name,
                    "mtu": TUN_MTU,
                    "address": [INET4_ADDRESS],
                    "auto_route": true,
                    "domain_strategy": "ipv4_only",
                    "stack": "gvisor",
                    "udp_timeout": "5m",
                    "sniff": true,
                    "sniff_override_destination": true,
                    "sniff_timeout": "300ms",
                    "endpoint_independent_nat": true
                }
            ],
            "outbounds": final_outbounds,
            "route": {
                "rules": route_rules,
                "auto_detect_interface": true,
                "final": final_outbound
            }
        });
        Ok(serde_json::to_string_pretty(&config)?)
    }

    async fn read_rules_from_config(
        &self,
        filename: &str,
        server_ips: Vec<String>,
    ) -> Result<(Vec<serde_json::Value>, String), VisheraError> {
        let path = crate::get_configs_dir()?.join(filename);
        if !path.exists() {
            return Err(VisheraError::InvalidConfig(format!(
                "Rule file '{}' not found",
                filename
            )));
        }
        let content = std::fs::read_to_string(&path)
            .map_err(|e| VisheraError::InvalidConfig(format!("Read error: {}", e)))?;
        let json: serde_json::Value = serde_json::from_str(&content)
            .map_err(|e| VisheraError::InvalidConfig(format!("Parse error: {}", e)))?;

        let mut final_rules = Vec::new();

        final_rules.push(serde_json::json!({ "port": CONTROLLER_PORT, "outbound": "direct" }));

        if !server_ips.is_empty() {
            final_rules.push(serde_json::json!({ "ip_cidr": server_ips, "outbound": "direct" }));
        }

        final_rules.push(serde_json::json!({ "protocol": "dns", "action": "hijack-dns" }));
        final_rules.push(serde_json::json!({ "ip_cidr": ["10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16", "127.0.0.0/8", "169.254.0.0/16"], "outbound": "direct" }));

        if let Some(file_rules) = json.get("route_rules").and_then(|r| r.as_array()) {
            for rule in file_rules {
                final_rules.push(transform_legacy_rule(rule.clone()));
            }
        }

        let final_tag = json
            .get("final_outbound")
            .and_then(|v| v.as_str())
            .unwrap_or("direct")
            .to_string();
        Ok((final_rules, final_tag))
    }

    fn generate_global_rules(&self, server_ips: Vec<String>) -> Vec<serde_json::Value> {
        let mut rules = Vec::new();

        rules.push(serde_json::json!({ "port": CONTROLLER_PORT, "outbound": "direct" }));
        if !server_ips.is_empty() {
            rules.push(serde_json::json!({ "ip_cidr": server_ips, "outbound": "direct" }));
        }

        rules.push(serde_json::json!({ "protocol": "dns", "action": "hijack-dns" }));
        rules.push(serde_json::json!({ "outbound": "direct", "ip_cidr": ["10.0.0.0/8", "192.168.0.0/16"] }));

        rules
    }

    fn generate_dynamic_dns_config(
        &self,
        route_data: &DnsRouteData,
        final_outbound_tag: &str,
    ) -> serde_json::Value {
        let (proxy_servers_ips, direct_servers_ips) =
            if let Some(scan_result) = &self.dns_scan_result {
                (
                    scan_result.best_secure.clone(),
                    scan_result.best_udp.clone(),
                )
            } else {
                (
                    FALLBACK_PROXY_SERVERS
                        .iter()
                        .map(|&s| s.to_string())
                        .collect(),
                    FALLBACK_DIRECT_SERVERS
                        .iter()
                        .map(|&s| s.to_string())
                        .collect(),
                )
            };

        let servers: Vec<serde_json::Value> = proxy_servers_ips.iter().enumerate().map(|(i, server)| {
            serde_json::json!({ "tag": format!("proxy-dns-{}", i), "address": server, "detour": "proxy" }) 
        }).chain(direct_servers_ips.iter().enumerate().map(|(i, server)| {
            serde_json::json!({ "tag": format!("direct-dns-{}", i), "address": server, "detour": "direct" })
        })).collect();

        let mut rules = Vec::new();
        if !route_data.proxy_domains.is_empty()
            || !route_data.proxy_suffixes.is_empty()
            || !route_data.proxy_keywords.is_empty()
        {
            let mut rule = serde_json::Map::new();
            rule.insert("server".to_string(), "proxy-dns-0".into());
            if !route_data.proxy_domains.is_empty() {
                rule.insert(
                    "domain".to_string(),
                    serde_json::json!(route_data.proxy_domains),
                );
            }
            if !route_data.proxy_suffixes.is_empty() {
                rule.insert(
                    "domain_suffix".to_string(),
                    serde_json::json!(route_data.proxy_suffixes),
                );
            }
            if !route_data.proxy_keywords.is_empty() {
                rule.insert(
                    "domain_keyword".to_string(),
                    serde_json::json!(route_data.proxy_keywords),
                );
            }
            rules.push(serde_json::Value::Object(rule));
        }

        if !route_data.direct_domains.is_empty()
            || !route_data.direct_suffixes.is_empty()
            || !route_data.direct_keywords.is_empty()
        {
            let mut rule = serde_json::Map::new();
            rule.insert("server".to_string(), "direct-dns-0".into());
            if !route_data.direct_domains.is_empty() {
                rule.insert(
                    "domain".to_string(),
                    serde_json::json!(route_data.direct_domains),
                );
            }
            if !route_data.direct_suffixes.is_empty() {
                rule.insert(
                    "domain_suffix".to_string(),
                    serde_json::json!(route_data.direct_suffixes),
                );
            }
            if !route_data.direct_keywords.is_empty() {
                rule.insert(
                    "domain_keyword".to_string(),
                    serde_json::json!(route_data.direct_keywords),
                );
            }
            rules.push(serde_json::Value::Object(rule));
        }

        let final_dns = if final_outbound_tag == "proxy" {
            "proxy-dns-0"
        } else {
            "direct-dns-0"
        };

        serde_json::json!({
            "servers": servers,
            "rules": rules,
            "final": final_dns,
            "strategy": "ipv4_only",
            "disable_cache": false,
            "disable_expire": false,
            "independent_cache": true
        })
    }

    pub fn set_routing_mode(&mut self, mode: RoutingMode) {
        self.routing_mode = mode;
    }
    pub fn set_custom_rule_set_path(&mut self, path: Option<String>) {
        self.custom_rule_set_path = path;
    }
    pub fn validate(&self) -> Result<(), VisheraError> {
        if self.proxy_outbounds.is_empty() {
            return Err(VisheraError::InvalidConfig("No proxies configured".into()));
        }
        Ok(())
    }
}
