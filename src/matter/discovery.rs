//! mDNS device discovery for Matter devices

use std::time::Duration;
use std::collections::HashMap;
use mdns_sd::{ServiceDaemon, ServiceEvent};

/// Discovered Matter device
#[derive(Debug, Clone)]
pub struct DiscoveredDevice {
    pub name: Option<String>,
    pub address: String,
    pub port: u16,
    pub device_id: Option<String>,
    pub device_type: Option<String>,
    pub commissionable: bool,
    pub discriminator: Option<u16>,
}

/// Matter service types for mDNS discovery
const MATTER_COMMISSIONABLE: &str = "_matterc._udp.local.";
const MATTER_COMMISSIONED: &str = "_matter._tcp.local.";

/// Discover Matter devices on the network
pub async fn discover_devices(
    timeout_secs: u64,
    commissionable_only: bool,
    verbose: bool,
) -> anyhow::Result<Vec<DiscoveredDevice>> {
    let mdns = ServiceDaemon::new()?;
    let mut devices: HashMap<String, DiscoveredDevice> = HashMap::new();
    
    // Browse for commissionable devices
    let receiver = mdns.browse(MATTER_COMMISSIONABLE)?;
    
    if verbose {
        println!("Browsing for commissionable Matter devices...");
    }
    
    let deadline = std::time::Instant::now() + Duration::from_secs(timeout_secs);
    
    while std::time::Instant::now() < deadline {
        match receiver.recv_timeout(Duration::from_millis(500)) {
            Ok(event) => {
                if let ServiceEvent::ServiceResolved(info) = event {
                    let addresses: Vec<_> = info.get_addresses().iter().collect();
                    if let Some(addr) = addresses.first() {
                        let device = DiscoveredDevice {
                            name: Some(info.get_fullname().to_string()),
                            address: addr.to_string(),
                            port: info.get_port(),
                            device_id: info.get_properties().get("D").map(|v| v.val_str().to_string()),
                            device_type: info.get_properties().get("DT").map(|v| v.val_str().to_string()),
                            commissionable: true,
                            discriminator: info.get_properties()
                                .get("D")
                                .and_then(|v| v.val_str().parse().ok()),
                        };
                        
                        if verbose {
                            println!("Found: {} at {}:{}", 
                                device.name.as_deref().unwrap_or("Unknown"),
                                device.address, device.port);
                        }
                        
                        devices.insert(device.address.clone(), device);
                    }
                }
            }
            Err(flume::RecvTimeoutError::Timeout) => continue,
            Err(e) => {
                if verbose {
                    eprintln!("mDNS error: {}", e);
                }
                break;
            }
        }
    }
    
    // Also browse for commissioned devices if not filtering
    if !commissionable_only {
        let receiver = mdns.browse(MATTER_COMMISSIONED)?;
        
        if verbose {
            println!("Browsing for commissioned Matter devices...");
        }
        
        let deadline = std::time::Instant::now() + Duration::from_secs(timeout_secs / 2);
        
        while std::time::Instant::now() < deadline {
            match receiver.recv_timeout(Duration::from_millis(500)) {
                Ok(event) => {
                    if let ServiceEvent::ServiceResolved(info) = event {
                        let addresses: Vec<_> = info.get_addresses().iter().collect();
                        if let Some(addr) = addresses.first() {
                            let key = addr.to_string();
                            if !devices.contains_key(&key) {
                                let device = DiscoveredDevice {
                                    name: Some(info.get_fullname().to_string()),
                                    address: addr.to_string(),
                                    port: info.get_port(),
                                    device_id: None,
                                    device_type: None,
                                    commissionable: false,
                                    discriminator: None,
                                };
                                
                                if verbose {
                                    println!("Found commissioned: {} at {}:{}", 
                                        device.name.as_deref().unwrap_or("Unknown"),
                                        device.address, device.port);
                                }
                                
                                devices.insert(key, device);
                            }
                        }
                    }
                }
                Err(flume::RecvTimeoutError::Timeout) => continue,
                Err(_) => break,
            }
        }
    }
    
    mdns.shutdown()?;
    Ok(devices.into_values().collect())
}

/// Find a specific device by discriminator
pub async fn find_device_by_discriminator(
    discriminator: u16,
    timeout_secs: u64,
    verbose: bool,
) -> anyhow::Result<DiscoveredDevice> {
    let devices = discover_devices(timeout_secs, true, verbose).await?;
    
    devices.into_iter()
        .find(|d| d.discriminator == Some(discriminator))
        .ok_or_else(|| anyhow::anyhow!(
            "No commissionable device found with discriminator {}. \
             Make sure the device is in pairing mode.", discriminator
        ))
}
