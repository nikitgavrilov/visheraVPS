// src/core/config.rs

use crate::core::auth::UserSession;
use crate::error::VisheraError;
use crate::services::dns::{DnsScanResult, DnsTester};
use crate::utils::constants::{
    API_SECRET, CONTROLLER_HOST, CONTROLLER_PORT, INET4_ADDRESS, TUN_INTERFACE, TUN_MTU,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};
use url::Url;

static FALLBACK_DIRECT_SERVERS: &[&str] = &["udp://223.5.5.5", "udp://8.8.8.8"];
static FALLBACK_PROXY_SERVERS: &[&str] = &["tls://1.1.1.1", "tls://8.8.8.8"];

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
        return Err(VisheraError::InvalidConfig("Path traversal".into()));
    }
    if !ALLOWED_RULE_FILES.contains(&filename) {
        return Err(VisheraError::InvalidConfig("File not allowed".into()));
    }
    Ok(filename.to_string())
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
            return Err(VisheraError::InvalidConfig("No valid servers".into()));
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
        if let Ok(Some(scan)) = dns_tester.load_cached_scan().await {
            loaded_dns_config = Some(dns_tester.generate_singbox_dns_config(&scan));
            loaded_scan_result = Some(scan);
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
        let uuid = url.username();
        let server = url
            .host_str()
            .ok_or_else(|| VisheraError::InvalidConfig("No host in URI".to_string()))?
            .to_string();
        let port = url.port().unwrap_or(443);
        let q: HashMap<String, String> = url.query_pairs().into_owned().collect();

        Ok(serde_json::json!({
            "type": "vless", "tag": tag, "server": server, "server_port": port, "uuid": uuid,
            "flow": q.get("flow").filter(|v| v != &"none"),
            "packet_encoding": if q.get("type").map(|s| s.as_str()) == Some("tcp") { "xudp" } else { "" },
            "tls": {
                "enabled": true, "server_name": q.get("sni").unwrap_or(&String::new()), "insecure": false, "alpn": ["h2", "http/1.1"],
                "reality": { "enabled": true, "public_key": q.get("pbk").unwrap_or(&String::new()), "short_id": q.get("sid").unwrap_or(&String::new()) },
                "utls": { "enabled": true, "fingerprint": q.get("fp").unwrap_or(&"chrome".to_string()) }
            }
        }))
    }

    pub async fn resolve_server_ip(&mut self) -> Result<(), String> {
        let mut resolved = 0;
        for outbound in &mut self.proxy_outbounds {
            if let Some(obj) = outbound.as_object_mut() {
                if let Some(host) = obj
                    .get("server")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                {
                    if host.parse::<std::net::IpAddr>().is_ok() {
                        continue;
                    }
                    if let Ok(mut addrs) = tokio::net::lookup_host(format!("{}:443", host)).await {
                        if let Some(addr) = addrs.find(|a| a.is_ipv4()) {
                            obj.insert(
                                "server".to_string(),
                                serde_json::Value::String(addr.ip().to_string()),
                            );
                            resolved += 1;
                        }
                    }
                }
            }
        }
        if resolved > 0 {
            log::info!("✅ Batch resolved {} server IPs.", resolved);
        }
        Ok(())
    }

    fn get_all_server_ips(&self) -> Vec<String> {
        self.proxy_outbounds
            .iter()
            .filter_map(|o| o.get("server").and_then(|v| v.as_str()))
            .filter(|s| s.parse::<std::net::Ipv4Addr>().is_ok())
            .map(|s| format!("{}/32", s))
            .collect()
    }

    pub async fn to_singbox_config(&self) -> Result<String, VisheraError> {
        self.validate()?;
        let server_ips = self.get_all_server_ips();

        // 1. Читаем правила маршрутизации
        let (mut rules, final_outbound) = match self.routing_mode {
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

        let mut loaded_rule_sets = HashSet::new();
        let mut rule_set_definitions = Vec::new();
        let configs_path = crate::get_app_data_file("configs")?;

        // 2. ИЩЕМ ТЕГИ, КОТОРЫЕ НАДО ОТПРАВЛЯТЬ В ПРОКСИ (ДЛЯ DNS)
        let mut proxy_dns_tags = Vec::new();

        // Проходим по правилам для генерации Definitions и сбора тегов для DNS
        for rule in &mut rules {
            if let Some(rs_list) = rule.get("rule_set").and_then(|v| v.as_array()) {
                let mut new_rs_list = Vec::new();
                let is_proxy_rule = rule.get("outbound").and_then(|v| v.as_str()) == Some("proxy");

                for rs_val in rs_list {
                    if let Some(raw_tag) = rs_val.as_str() {
                        // Парсим тег "geosite:youtube"
                        let parts: Vec<&str> = raw_tag.split(':').collect();
                        if parts.len() == 2 {
                            let folder = parts[0];
                            let name = parts[1];
                            let filename = format!("{}.srs", name);

                            let file_path = configs_path.join(folder).join(&filename);
                            if file_path.exists() {
                                let def_tag = format!("{}-{}", folder, name); // geosite-youtube

                                // Регистрируем rule_set definition
                                if !loaded_rule_sets.contains(&def_tag) {
                                    rule_set_definitions.push(serde_json::json!({
                                        "tag": def_tag, "type": "local", "format": "binary", "path": file_path.to_string_lossy()
                                    }));
                                    loaded_rule_sets.insert(def_tag.clone());
                                }
                                new_rs_list.push(serde_json::Value::String(def_tag.clone()));

                                // Если это правило направляет трафик в PROXY и это GEOSITE,
                                // то мы должны использовать PROXY DNS для этого тега.
                                if is_proxy_rule && folder == "geosite" {
                                    proxy_dns_tags.push(def_tag);
                                }
                            } else {
                                log::warn!("⚠️ Rule set file not found: {:?}", file_path);
                            }
                        } else {
                            new_rs_list.push(rs_val.clone());
                        }
                    }
                }
                if !new_rs_list.is_empty() {
                    rule.as_object_mut().unwrap().insert(
                        "rule_set".to_string(),
                        serde_json::Value::Array(new_rs_list),
                    );
                }
            }
        }

        // 3. Генерируем DNS конфиг с учетом собранных тегов
        let dns_block = self.generate_dynamic_dns_config(proxy_dns_tags);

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

        let mut final_outbounds = Vec::new();
        final_outbounds.push(selector_outbound);
        final_outbounds.extend(self.proxy_outbounds.clone());
        final_outbounds.push(serde_json::json!({ "type": "direct", "tag": "direct" }));

        let config = serde_json::json!({
            "log": { "level": "info", "timestamp": true },
            "experimental": {
                "cache_file": { "enabled": true, "path": cache_db_path, "store_fakeip": true },
                "clash_api": { "external_controller": format!("{}:{}", CONTROLLER_HOST, CONTROLLER_PORT), "secret": API_SECRET }
            },
            "dns": dns_block,
            "inbounds": [{
                "type": "tun", "tag": "tun-in", "interface_name": dynamic_tun_name, "mtu": TUN_MTU, "address": [INET4_ADDRESS],
                "auto_route": true, "domain_strategy": "ipv4_only", "stack": "gvisor", "sniff": true, "sniff_override_destination": true
            }],
            "outbounds": final_outbounds,
            "route": {
                "rule_set": rule_set_definitions,
                "rules": rules,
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
            .map_err(|e| VisheraError::InvalidConfig(e.to_string()))?;
        let json: serde_json::Value = serde_json::from_str(&content)
            .map_err(|e| VisheraError::InvalidConfig(e.to_string()))?;

        let mut final_rules = Vec::new();
        final_rules.push(serde_json::json!({ "port": CONTROLLER_PORT, "outbound": "direct" }));
        if !server_ips.is_empty() {
            final_rules.push(serde_json::json!({ "ip_cidr": server_ips, "outbound": "direct" }));
        }

        final_rules.push(serde_json::json!({ "protocol": "dns", "action": "hijack-dns" }));
        final_rules.push(serde_json::json!({ "ip_cidr": ["10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16", "127.0.0.0/8"], "outbound": "direct" }));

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

    // ТЕПЕРЬ ПРИНИМАЕТ СПИСОК ТЕГОВ ДЛЯ ПРОКСИРОВАНИЯ
    fn generate_dynamic_dns_config(&self, proxy_dns_tags: Vec<String>) -> serde_json::Value {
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

        let mut dns_rules = Vec::new();

        // 1. Приоритетные правила: Сайты из списка CustomRu -> в Proxy DNS
        if !proxy_dns_tags.is_empty() {
            dns_rules.push(serde_json::json!({
                "rule_set": proxy_dns_tags,
                "server": "proxy-dns-0"
            }));
        }

        // 2. (Опционально) Все остальное - через Local DNS (для CustomRu это по сути default)
        // Для Global default будет proxy-dns-0, так что правило не нужно.

        // Стратегия по умолчанию (final) зависит от режима
        let final_dns = if self.routing_mode == RoutingMode::CustomRu {
            "direct-dns-0" // В CustomRu по умолчанию идем локально
        } else {
            "proxy-dns-0" // В Global и Custom (обычно) идем через прокси
        };

        serde_json::json!({
            "servers": servers,
            "rules": dns_rules,
            "final": final_dns,
            "strategy": "ipv4_only",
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
