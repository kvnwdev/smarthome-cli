//! Matter cluster commands
//!
//! Implements commands for common Matter clusters:
//! - OnOff (0x0006)
//! - LevelControl (0x0008)
//! - ColorControl (0x0300)

use serde::{Deserialize, Serialize};

/// Device state information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceState {
    pub on: bool,
    pub level: Option<u8>,
    pub color_temp: Option<u16>,
    pub color_rgb: Option<(u8, u8, u8)>,
}

// Matter cluster IDs
#[allow(dead_code)]
const CLUSTER_ON_OFF: u32 = 0x0006;
#[allow(dead_code)]
const CLUSTER_LEVEL_CONTROL: u32 = 0x0008;
#[allow(dead_code)]
const CLUSTER_COLOR_CONTROL: u32 = 0x0300;

// OnOff commands
#[allow(dead_code)]
const CMD_OFF: u8 = 0x00;
#[allow(dead_code)]
const CMD_ON: u8 = 0x01;
#[allow(dead_code)]
const CMD_TOGGLE: u8 = 0x02;

// LevelControl commands
#[allow(dead_code)]
const CMD_MOVE_TO_LEVEL: u8 = 0x00;
#[allow(dead_code)]
const CMD_MOVE_TO_LEVEL_WITH_ON_OFF: u8 = 0x04;

/// Send ON command to a device
pub async fn send_on(node_id: &str, endpoint: i32) -> anyhow::Result<()> {
    // TODO: Implement actual Matter communication
    // This will use the rust-matc library or direct protocol implementation
    
    tracing_stub("ON", node_id, endpoint);
    
    // Placeholder - will be replaced with actual Matter protocol
    send_matter_command(node_id, endpoint, CLUSTER_ON_OFF, CMD_ON, &[]).await
}

/// Send OFF command to a device
pub async fn send_off(node_id: &str, endpoint: i32) -> anyhow::Result<()> {
    tracing_stub("OFF", node_id, endpoint);
    send_matter_command(node_id, endpoint, CLUSTER_ON_OFF, CMD_OFF, &[]).await
}

/// Send TOGGLE command to a device
pub async fn send_toggle(node_id: &str, endpoint: i32) -> anyhow::Result<()> {
    tracing_stub("TOGGLE", node_id, endpoint);
    send_matter_command(node_id, endpoint, CLUSTER_ON_OFF, CMD_TOGGLE, &[]).await
}

/// Set brightness level (0-100)
pub async fn send_brightness(node_id: &str, endpoint: i32, level: u8) -> anyhow::Result<()> {
    tracing_stub(&format!("BRIGHTNESS {}", level), node_id, endpoint);
    
    // Convert 0-100 to 0-254 (Matter uses 0-254 for level)
    let matter_level = (level as u16 * 254 / 100) as u8;
    
    // MoveToLevelWithOnOff command payload: level, transition_time (2 bytes)
    let payload = [matter_level, 0x00, 0x00]; // instant transition
    
    send_matter_command(node_id, endpoint, CLUSTER_LEVEL_CONTROL, CMD_MOVE_TO_LEVEL_WITH_ON_OFF, &payload).await
}

/// Set color temperature in Kelvin
pub async fn send_color_temp(node_id: &str, endpoint: i32, kelvin: u16) -> anyhow::Result<()> {
    tracing_stub(&format!("COLOR_TEMP {}K", kelvin), node_id, endpoint);
    
    // Convert Kelvin to Mireds (Matter uses mireds)
    // Mireds = 1,000,000 / Kelvin
    let mireds = (1_000_000u32 / kelvin as u32) as u16;
    
    // MoveToColorTemperature command: mireds (2 bytes), transition_time (2 bytes)
    let payload = [
        (mireds & 0xFF) as u8,
        (mireds >> 8) as u8,
        0x00, 0x00, // instant transition
    ];
    
    send_matter_command(node_id, endpoint, CLUSTER_COLOR_CONTROL, 0x0A, &payload).await
}

/// Set RGB color
pub async fn send_color_rgb(node_id: &str, endpoint: i32, r: u8, g: u8, b: u8) -> anyhow::Result<()> {
    tracing_stub(&format!("COLOR RGB({},{},{})", r, g, b), node_id, endpoint);
    
    // Convert RGB to Hue/Saturation (Matter ColorControl uses HSV)
    let (hue, saturation) = rgb_to_hs(r, g, b);
    
    // MoveToHueAndSaturation command
    let payload = [
        hue,
        saturation,
        0x00, 0x00, // instant transition
    ];
    
    send_matter_command(node_id, endpoint, CLUSTER_COLOR_CONTROL, 0x06, &payload).await
}

/// Get current device status
pub async fn get_status(node_id: &str, endpoint: i32) -> anyhow::Result<DeviceState> {
    tracing_stub("GET_STATUS", node_id, endpoint);
    
    // TODO: Implement actual Matter attribute read
    // For now, return a placeholder state
    
    // This will be replaced with actual attribute reads:
    // - OnOff cluster, attribute 0 (OnOff)
    // - LevelControl cluster, attribute 0 (CurrentLevel)
    // - ColorControl cluster, various attributes
    
    Ok(DeviceState {
        on: true, // Placeholder
        level: Some(100),
        color_temp: None,
        color_rgb: None,
    })
}

/// Internal: Send a Matter command (placeholder)
async fn send_matter_command(
    node_id: &str,
    endpoint: i32,
    cluster: u32,
    command: u8,
    payload: &[u8],
) -> anyhow::Result<()> {
    // TODO: This is where we'll integrate with rust-matc or implement the protocol
    //
    // Steps:
    // 1. Load controller credentials from config
    // 2. Establish CASE session with device (using node_id to look up address)
    // 3. Send InvokeRequest with the cluster command
    // 4. Handle response
    
    // For now, log and succeed (development stub)
    eprintln!(
        "[STUB] Would send command to node {} endpoint {} cluster 0x{:04X} cmd 0x{:02X} payload {:?}",
        node_id, endpoint, cluster, command, payload
    );
    
    Ok(())
}

/// Convert RGB to Hue/Saturation for Matter ColorControl
fn rgb_to_hs(r: u8, g: u8, b: u8) -> (u8, u8) {
    let r = r as f32 / 255.0;
    let g = g as f32 / 255.0;
    let b = b as f32 / 255.0;
    
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    
    // Saturation (0-254 for Matter)
    let saturation = if max == 0.0 {
        0.0
    } else {
        delta / max
    };
    
    // Hue (0-254 for Matter, representing 0-360 degrees)
    let hue = if delta == 0.0 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / delta) % 6.0)
    } else if max == g {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    
    let hue = if hue < 0.0 { hue + 360.0 } else { hue };
    
    // Convert to Matter range (0-254)
    let hue_matter = (hue / 360.0 * 254.0) as u8;
    let sat_matter = (saturation * 254.0) as u8;
    
    (hue_matter, sat_matter)
}

/// Stub for development tracing
fn tracing_stub(cmd: &str, node_id: &str, endpoint: i32) {
    // This will be removed once we have real implementation
    let _ = (cmd, node_id, endpoint);
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_rgb_to_hs() {
        // Red should be hue ~0
        let (h, s) = rgb_to_hs(255, 0, 0);
        assert!(h < 10 || h > 250); // Near 0/254
        assert!(s > 250); // Full saturation
        
        // White should have low saturation
        let (_, s) = rgb_to_hs(255, 255, 255);
        assert!(s < 5);
    }
}
