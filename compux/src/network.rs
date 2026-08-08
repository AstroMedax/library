use sysinfo::Networks;

use crate::error::CompuxResult;

#[derive(Debug, Clone)]
pub struct Interface {
    pub name: String,
    pub mac: String,
    pub ips: Vec<String>,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
}

pub fn interfaces() -> CompuxResult<Vec<Interface>> {
    let networks = Networks::new_with_refreshed_list();
    Ok(networks
        .iter()
        .map(|(name, data)| Interface {
            name: name.clone(),
            mac: data.mac_address().to_string(),
            ips: data
                .ip_networks()
                .iter()
                .map(|n| n.addr.to_string())
                .collect(),
            rx_bytes: data.total_received(),
            tx_bytes: data.total_transmitted(),
        })
        .collect())
}

pub fn total_rx_bytes() -> CompuxResult<u64> {
    let networks = Networks::new_with_refreshed_list();
    Ok(networks.values().map(|d| d.total_received()).sum())
}

pub fn total_tx_bytes() -> CompuxResult<u64> {
    let networks = Networks::new_with_refreshed_list();
    Ok(networks.values().map(|d| d.total_transmitted()).sum())
}

pub fn total_rx_packets() -> CompuxResult<u64> {
    let networks = Networks::new_with_refreshed_list();
    Ok(networks.values().map(|d| d.total_packets_received()).sum())
}

pub fn total_tx_packets() -> CompuxResult<u64> {
    let networks = Networks::new_with_refreshed_list();
    Ok(networks.values().map(|d| d.total_packets_transmitted()).sum())
}

pub fn hostname() -> CompuxResult<String> {
    Ok(sysinfo::System::host_name().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_interfaces() {
        let ifaces = interfaces().unwrap();
        assert!(!ifaces.is_empty());
    }

    #[test]
    fn test_interface_fields() {
        let ifaces = interfaces().unwrap();
        let first = &ifaces[0];
        assert!(!first.name.is_empty());
    }

    #[test]
    fn test_total_rx() {
        let _rx = total_rx_bytes().unwrap();
    }

    #[test]
    fn test_total_tx() {
        let _tx = total_tx_bytes().unwrap();
    }

    #[test]
    fn test_hostname() {
        let h = hostname().unwrap();
        assert!(!h.is_empty());
    }

    #[test]
    fn test_rx_packets() {
        let _p = total_rx_packets().unwrap();
    }
}
