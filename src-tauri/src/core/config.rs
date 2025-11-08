use crate::core::dns::{DnsScanResult, DnsTester};
use crate::core::VisheraError;
use crate::core::{INET4_ADDRESS, INET6_ADDRESS, TUN_INTERFACE, TUN_MTU};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use url::Url;

// Разрешённые имена файлов правил (allowlist)
pub const ALLOWED_RULE_FILES: &[&str] = &[
    "rule_set_russia.json",
    "custom_rule_set.json",
    "gaming_rules.json",
    "streaming_rules.json",
];

#[derive(Clone, Copy, PartialEq, Debug, Deserialize, Serialize)]
pub enum RoutingMode {
    Global,
    Rule,
    Custom,
}

impl std::str::FromStr for RoutingMode {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "global" => Ok(RoutingMode::Global),
            "rule" => Ok(RoutingMode::Rule),
            "custom" => Ok(RoutingMode::Custom),
            _ => Err(format!("Unknown routing mode: {}", s)),
        }
    }
}

impl std::fmt::Display for RoutingMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RoutingMode::Global => write!(f, "global"),
            RoutingMode::Rule => write!(f, "rule"),
            RoutingMode::Custom => write!(f, "custom"),
        }
    }
}

/// Валидирует имя файла правила: только из allowlist, без пути
pub fn validate_rule_filename(filename: &str) -> Result<String, VisheraError> {
    if filename.contains('/') || filename.contains('\\') || filename.contains("..") {
        return Err(VisheraError::InvalidConfig(
            "Invalid rule filename: path traversal detected".to_string(),
        ));
    }
    if !ALLOWED_RULE_FILES.contains(&filename) {
        return Err(VisheraError::InvalidConfig(format!(
            "Rule file '{}' is not allowed. Allowed: {:?}",
            filename, ALLOWED_RULE_FILES
        )));
    }
    Ok(filename.to_string())
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VisheraConfig {
    pub proxy: serde_json::Value,
    pub routing_mode: RoutingMode,
    pub rule_set_path: Option<String>,
    pub custom_rule_set_path: Option<String>,
    pub dns_config: Option<serde_json::Value>,
    #[serde(skip_serializing, skip_deserializing)]
    pub dns_scan_result: Option<DnsScanResult>,
}

impl VisheraConfig {
    pub async fn from_vless_uri(uri: &str) -> Result<Self, VisheraError> {
        let url = Url::parse(uri)?;
        if url.scheme() != "vless" {
            return Err(VisheraError::InvalidConfig("Scheme must be 'vless'".into()));
        }
        let uuid = url.username();
        if uuid.is_empty() {
            return Err(VisheraError::InvalidConfig("Missing UUID".into()));
        }
        if uuid::Uuid::parse_str(uuid).is_err() {
            return Err(VisheraError::InvalidConfig("Invalid UUID format".into()));
        }
        let server = url
            .host_str()
            .ok_or_else(|| VisheraError::InvalidConfig("Missing server host".into()))?
            .to_string();
        let server_port = url.port().unwrap_or(443);
        let query: HashMap<String, String> = url.query_pairs().into_owned().collect();
        let public_key = query
            .get("pbk")
            .ok_or_else(|| VisheraError::InvalidConfig("Missing public key (pbk)".into()))?
            .clone();
        let sni = query
            .get("sni")
            .ok_or_else(|| VisheraError::InvalidConfig("Missing SNI".into()))?
            .clone();
        let short_id = query.get("sid").unwrap_or(&"".to_string()).clone();
        let flow = query.get("flow").cloned();
        let fingerprint = query
            .get("fp")
            .cloned()
            .unwrap_or_else(|| "chrome".to_string());
        let security = query
            .get("security")
            .cloned()
            .unwrap_or_else(|| "reality".to_string());
        let network_type = query
            .get("type")
            .cloned()
            .unwrap_or_else(|| "tcp".to_string());
        if security != "reality" {
            return Err(VisheraError::InvalidConfig(
                "Only 'security=reality' is supported".into(),
            ));
        }
        let mut outbound = serde_json::Map::new();
        outbound.insert(
            "type".to_string(),
            serde_json::Value::String("vless".to_string()),
        );
        outbound.insert(
            "uuid".to_string(),
            serde_json::Value::String(uuid.to_string()),
        );
        outbound.insert("server".to_string(), serde_json::Value::String(server));
        outbound.insert(
            "server_port".to_string(),
            serde_json::Value::Number(server_port.into()),
        );
        outbound.insert(
            "tag".to_string(),
            serde_json::Value::String("proxy".to_string()),
        );
        if network_type == "tcp" {
            outbound.insert(
                "packet_encoding".to_string(),
                serde_json::Value::String("xudp".to_string()),
            );
        }
        if let Some(flow) = flow {
            if !flow.is_empty() && flow != "none" {
                outbound.insert("flow".to_string(), serde_json::Value::String(flow));
            }
        }
        let mut tls_obj = serde_json::Map::new();
        tls_obj.insert("enabled".to_string(), serde_json::Value::Bool(true));
        tls_obj.insert("server_name".to_string(), serde_json::Value::String(sni));
        tls_obj.insert(
            "alpn".to_string(),
            serde_json::Value::Array(vec![
                serde_json::Value::String("h2".to_string()),
                serde_json::Value::String("http/1.1".to_string()),
            ]),
        );
        tls_obj.insert("insecure".to_string(), serde_json::Value::Bool(false));
        let mut utls_obj = serde_json::Map::new();
        utls_obj.insert("enabled".to_string(), serde_json::Value::Bool(true));
        utls_obj.insert(
            "fingerprint".to_string(),
            serde_json::Value::String(fingerprint),
        );
        tls_obj.insert("utls".to_string(), serde_json::Value::Object(utls_obj));
        let mut reality_obj = serde_json::Map::new();
        reality_obj.insert("enabled".to_string(), serde_json::Value::Bool(true));
        reality_obj.insert(
            "public_key".to_string(),
            serde_json::Value::String(public_key),
        );
        if !short_id.is_empty() {
            reality_obj.insert("short_id".to_string(), serde_json::Value::String(short_id));
        }
        tls_obj.insert(
            "reality".to_string(),
            serde_json::Value::Object(reality_obj),
        );
        outbound.insert("tls".to_string(), serde_json::Value::Object(tls_obj));

        log::info!("🔧 Starting automatic DNS configuration...");
        let dns_tester = DnsTester::new();
        let dns_scan_result = dns_tester.auto_configure_dns().await?;
        let optimized_dns = dns_tester.generate_singbox_dns_config(&dns_scan_result);
        Ok(VisheraConfig {
            proxy: serde_json::Value::Object(outbound),
            routing_mode: RoutingMode::Global,
            rule_set_path: Some("rule_set_russia.json".to_string()),
            custom_rule_set_path: Some("custom_rule_set.json".to_string()),
            dns_config: Some(optimized_dns),
            dns_scan_result: Some(dns_scan_result),
        })
    }

    pub async fn to_singbox_config(&self) -> Result<String, VisheraError> {
        self.validate()?;
        let (route_rules, final_outbound) = match self.routing_mode {
            RoutingMode::Global => (self.generate_global_rules(), "proxy".to_string()),
            RoutingMode::Rule => {
                let rule_path = self
                    .rule_set_path
                    .as_deref()
                    .unwrap_or("rule_set_russia.json");
                validate_rule_filename(rule_path)?;
                self.generate_rule_rules(rule_path)?
            }
            RoutingMode::Custom => {
                let custom_path = self
                    .custom_rule_set_path
                    .as_deref()
                    .unwrap_or("custom_rule_set.json");
                validate_rule_filename(custom_path)?;
                self.generate_rule_rules(custom_path)?
            }
        };

        let dns_block = if let Some(dns_config) = &self.dns_config {
            self.generate_dynamic_dns_config(dns_config)
        } else {
            self.generate_fallback_dns_config()
        };

        let config = serde_json::json!({
            "log": {
                "level": "info",
                "timestamp": true
            },
            "dns": dns_block,
            "inbounds": [
                {
                    "type": "tun",
                    "tag": "tun-in",
                    "interface_name": TUN_INTERFACE,
                    "mtu": TUN_MTU,
                    "strict_route": true,
                    "sniff": true,
                    "sniff_override_destination": true,
                    "domain_strategy": "prefer_ipv4",
                    "stack": "gvisor",
                    "endpoint_independent_nat": true,
                    "auto_route": true,
                    "inet4_address": INET4_ADDRESS,
                    "inet6_address": INET6_ADDRESS
                }
            ],
            "outbounds": [
                self.proxy,
                {
                    "type": "direct",
                    "tag": "direct"
                },
                {
                    "tag": "dns-out",
                    "type": "dns"
                }
            ],
            "route": {
                "rules": route_rules,
                "auto_detect_interface": true,
                "final": final_outbound
            }
        });
        serde_json::to_string_pretty(&config).map_err(Into::into)
    }

    fn generate_dynamic_dns_config(&self, dns_config: &serde_json::Value) -> serde_json::Value {
        let direct_servers: Vec<String> = dns_config["direct_addresses"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_else(|| {
                vec![
                    "udp://223.5.5.5".to_string(),
                    "udp://223.6.6.6".to_string(),
                    "udp://1.1.1.1".to_string(),
                    "udp://1.0.0.1".to_string(),
                    "udp://8.8.8.8".to_string(),
                    "udp://8.8.4.4".to_string(),
                ]
            });

        let proxy_servers: Vec<String> = dns_config["proxy_addresses"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_else(|| {
                vec![
                    "tls://1.1.1.1".to_string(),
                    "tls://1.0.0.1".to_string(),
                    "https://dns.cloudflare.com/dns-query".to_string(),
                    "tls://8.8.8.8".to_string(),
                    "tls://8.8.4.4".to_string(),
                    "https://dns.google/dns-query".to_string(),
                ]
            });

        let mut servers = Vec::new();

        // Создаем 6 proxy DNS серверов (только TLS/HTTPS)
        for (i, server) in proxy_servers.iter().enumerate() {
            if i < 6 {
                servers.push(serde_json::json!({
                    "tag": format!("proxy-dns-{}", i),
                    "address": server,
                    "detour": "proxy"
                }));
            }
        }

        // Создаем 6 direct DNS серверов (любые протоколы)
        for (i, server) in direct_servers.iter().enumerate() {
            if i < 6 {
                servers.push(serde_json::json!({
                    "tag": format!("direct-dns-{}", i),
                    "address": server
                }));
            }
        }

        // Создаем правила для ВСЕХ серверов каждого типа
        let mut rules = Vec::new();

        // Правила для proxy трафика - используем все 6 proxy серверов
        for i in 0..6 {
            rules.push(serde_json::json!({
                "outbound": "proxy",
                "server": format!("proxy-dns-{}", i)
            }));
        }

        // Правила для direct трафика - используем все 6 direct серверов
        for i in 0..6 {
            rules.push(serde_json::json!({
                "outbound": "direct",
                "server": format!("direct-dns-{}", i)
            }));
        }

        serde_json::json!({
            "servers": servers,
            "rules": rules,
            "final": "direct-dns-0",
            "strategy": "prefer_ipv4",
            "disable_cache": false,
            "disable_expire": false,
            "independent_cache": true
        })
    }

    fn generate_fallback_dns_config(&self) -> serde_json::Value {
        let servers = vec![
            // 6 proxy DNS серверов (ТОЛЬКО TLS/HTTPS)
            serde_json::json!({ "tag": "proxy-dns-0", "address": "tls://1.1.1.1", "detour": "proxy" }),
            serde_json::json!({ "tag": "proxy-dns-1", "address": "https://dns.cloudflare.com/dns-query", "detour": "proxy" }),
            serde_json::json!({ "tag": "proxy-dns-2", "address": "tls://8.8.8.8", "detour": "proxy" }),
            serde_json::json!({ "tag": "proxy-dns-3", "address": "tls://1.0.0.1", "detour": "proxy" }),
            serde_json::json!({ "tag": "proxy-dns-4", "address": "https://dns.google/dns-query", "detour": "proxy" }),
            serde_json::json!({ "tag": "proxy-dns-5", "address": "tls://9.9.9.9", "detour": "proxy" }),
            // 6 direct DNS серверов (любые протоколы)
            serde_json::json!({ "tag": "direct-dns-0", "address": "udp://223.5.5.5" }),
            serde_json::json!({ "tag": "direct-dns-1", "address": "udp://223.6.6.6" }),
            serde_json::json!({ "tag": "direct-dns-2", "address": "udp://1.1.1.1" }),
            serde_json::json!({ "tag": "direct-dns-3", "address": "udp://1.0.0.1" }),
            serde_json::json!({ "tag": "direct-dns-4", "address": "udp://8.8.8.8" }),
            serde_json::json!({ "tag": "direct-dns-5", "address": "udp://8.8.4.4" }),
        ];

        let mut rules = Vec::new();

        // Правила для ВСЕХ 6 proxy серверов
        for i in 0..6 {
            rules.push(serde_json::json!({
                "outbound": "proxy",
                "server": format!("proxy-dns-{}", i)
            }));
        }

        // Правила для ВСЕХ 6 direct серверов
        for i in 0..6 {
            rules.push(serde_json::json!({
                "outbound": "direct",
                "server": format!("direct-dns-{}", i)
            }));
        }

        serde_json::json!({
            "servers": servers,
            "rules": rules,
            "final": "direct-dns-0",
            "strategy": "prefer_ipv4",
            "disable_cache": false,
            "disable_expire": false,
            "independent_cache": true
        })
    }

    fn generate_global_rules(&self) -> Vec<serde_json::Value> {
        vec![
            serde_json::json!({ "protocol": "dns", "outbound": "dns-out" }),
            serde_json::json!({
                "ip_cidr": ["10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16", "127.0.0.0/8", "169.254.0.0/16"],
                "outbound": "direct"
            }),
        ]
    }

    fn generate_rule_rules(
        &self,
        rule_file_path: &str,
    ) -> Result<(Vec<serde_json::Value>, String), VisheraError> {
        if !Path::new(rule_file_path).exists() {
            return Err(VisheraError::InvalidConfig(format!(
                "Rule file not found: {}",
                rule_file_path
            )));
        }
        let rule_content = std::fs::read_to_string(rule_file_path)
            .map_err(|e| VisheraError::InvalidConfig(format!("Failed to read rule file: {}", e)))?;
        let rule_config: serde_json::Value = serde_json::from_str(&rule_content)
            .map_err(|e| VisheraError::InvalidConfig(format!("Invalid rule file format: {}", e)))?;

        let route_rules = rule_config
            .get("route_rules")
            .and_then(|r| r.as_array())
            .cloned()
            .unwrap_or_else(|| vec![]);

        let final_outbound = rule_config
            .get("final_outbound")
            .and_then(|f| f.as_str())
            .unwrap_or("direct")
            .to_string();

        let mut all_rules = Vec::new();
        all_rules.push(serde_json::json!({ "protocol": "dns", "outbound": "dns-out" }));
        all_rules.push(serde_json::json!({
            "ip_cidr": ["10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16", "127.0.0.0/8", "169.254.0.0/16"],
            "outbound": "direct"
        }));
        all_rules.extend(route_rules);
        Ok((all_rules, final_outbound))
    }

    pub fn set_routing_mode(&mut self, mode: RoutingMode) {
        self.routing_mode = mode;
    }

    pub fn set_custom_rule_set_path(&mut self, path: Option<String>) {
        self.custom_rule_set_path = path;
    }

    // ИСПРАВЛЕННАЯ ФУНКЦИЯ С ВСЕМИ ВАРИАНТАМИ MATCH
    pub fn validate(&self) -> Result<(), VisheraError> {
        let outbound = self
            .proxy
            .as_object()
            .ok_or_else(|| VisheraError::InvalidConfig("Proxy must be an object".to_string()))?;

        let required = ["type", "server", "server_port", "uuid"];
        for field in required {
            if !outbound.contains_key(field) {
                return Err(VisheraError::InvalidConfig(format!(
                    "Missing field: {}",
                    field
                )));
            }
        }

        if let Some(tls) = outbound.get("tls").and_then(|t| t.as_object()) {
            if tls.get("enabled") != Some(&serde_json::Value::Bool(true)) {
                return Err(VisheraError::InvalidConfig(
                    "TLS must be enabled".to_string(),
                ));
            }
            if let Some(reality) = tls.get("reality").and_then(|r| r.as_object()) {
                if reality.get("enabled") != Some(&serde_json::Value::Bool(true)) {
                    return Err(VisheraError::InvalidConfig(
                        "Reality must be enabled".to_string(),
                    ));
                }
                if !reality.contains_key("public_key") {
                    return Err(VisheraError::InvalidConfig(
                        "Missing public key in Reality".to_string(),
                    ));
                }
            }
        }

        // ПРАВИЛЬНЫЙ MATCH СО ВСЕМИ ВАРИАНТАМИ
        match self.routing_mode {
            RoutingMode::Rule => {
                let path = self
                    .rule_set_path
                    .as_deref()
                    .unwrap_or("rule_set_russia.json");
                validate_rule_filename(path)?;
                if !Path::new(path).exists() {
                    return Err(VisheraError::InvalidConfig(format!(
                        "Rule set file not found: {}",
                        path
                    )));
                }
            }
            RoutingMode::Custom => {
                let path = self
                    .custom_rule_set_path
                    .as_deref()
                    .unwrap_or("custom_rule_set.json");
                validate_rule_filename(path)?;
                if !Path::new(path).exists() {
                    return Err(VisheraError::InvalidConfig(format!(
                        "Custom rule set file not found: {}",
                        path
                    )));
                }
            }
            RoutingMode::Global => {
                // Для Global mode нет дополнительной валидации
            }
        }

        Ok(())
    }

    pub fn create_compatible_test_config() -> String {
        serde_json::to_string_pretty(&serde_json::json!({
            "log": { "level": "debug", "timestamp": true },
            "inbounds": [{
                "type": "tun", "tag": "tun-in", "interface_name": TUN_INTERFACE,
                "mtu": TUN_MTU,
                "strict_route": true, "sniff": true,
                "sniff_override_destination": true, "domain_strategy": "prefer_ipv4",
                "stack": "gvisor", "endpoint_independent_nat": true,
                "auto_route": true, "inet4_address": INET4_ADDRESS, "inet6_address": INET6_ADDRESS
            }],
            "outbounds": [{ "type": "direct", "tag": "direct" }],
            "route": { "auto_detect_interface": true, "final": "direct" }
        }))
        .unwrap()
    }
}
