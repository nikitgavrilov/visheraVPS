use ipnet::IpNet;
use std::net::IpAddr;

pub fn is_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ipv4) => {
            ipv4.is_private() || ipv4.is_loopback() || ipv4.is_link_local() || ipv4.is_broadcast()
        }
        IpAddr::V6(ipv6) => ipv6.is_loopback() || ipv6.is_unicast_link_local(),
    }
}

pub fn is_ip_in_cidr(ip: &str, cidr: &str) -> bool {
    if let (Ok(ip_addr), Ok(ip_net)) = (ip.parse::<IpAddr>(), cidr.parse::<IpNet>()) {
        ip_net.contains(&ip_addr)
    } else {
        false
    }
}

pub fn get_private_cidrs() -> Vec<IpNet> {
    vec![
        "10.0.0.0/8".parse().unwrap(),
        "172.16.0.0/12".parse().unwrap(),
        "192.168.0.0/16".parse().unwrap(),
        "127.0.0.0/8".parse().unwrap(),
        "169.254.0.0/16".parse().unwrap(),
        "::1/128".parse().unwrap(),
        "fc00::/7".parse().unwrap(),
        "fe80::/10".parse().unwrap(),
    ]
}

pub fn cidr_to_ip_net(cidr: &str) -> Result<IpNet, String> {
    cidr.parse::<IpNet>()
        .map_err(|e| format!("Invalid CIDR format '{}': {}", cidr, e))
}

pub fn expand_cidr_to_ips(cidr: &str) -> Result<Vec<IpAddr>, String> {
    let ip_net: IpNet = cidr
        .parse()
        .map_err(|e| format!("Invalid CIDR format '{}': {}", cidr, e))?;

    match ip_net {
        IpNet::V4(net) => {
            let mut ips = Vec::new();
            for ip in net.hosts() {
                ips.push(IpAddr::V4(ip));
            }
            Ok(ips)
        }
        IpNet::V6(net) => {
            let mut ips = Vec::new();
            for ip in net.hosts().take(1000) {
                ips.push(IpAddr::V6(ip));
            }
            Ok(ips)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_private_ip() {
        assert!(is_private_ip("192.168.1.1".parse().unwrap()));
        assert!(is_private_ip("10.0.0.1".parse().unwrap()));
        assert!(is_private_ip("172.16.0.1".parse().unwrap()));
        assert!(is_private_ip("127.0.0.1".parse().unwrap()));
        assert!(!is_private_ip("8.8.8.8".parse().unwrap()));
    }

    #[test]
    fn test_ip_in_cidr() {
        assert!(is_ip_in_cidr("192.168.1.1", "192.168.1.0/24"));
        assert!(is_ip_in_cidr("10.0.0.5", "10.0.0.0/8"));
        assert!(!is_ip_in_cidr("8.8.8.8", "192.168.1.0/24"));
    }
}
