//! Device control commands (on, off, toggle, set, status)

use colored::Colorize;
use crate::db::Database;
use crate::matter::commands::{self, DeviceState};

/// Turn a device on
pub async fn on(device: &str, db: &Database, verbose: bool) -> anyhow::Result<()> {
    let dev = db.get_device(device)?
        .ok_or_else(|| anyhow::anyhow!("Device not found: {}", device))?;
    
    if verbose {
        println!("Sending ON command to {} ({})", dev.name, dev.node_id);
    }
    
    commands::send_on(&dev.node_id, dev.endpoint_id.unwrap_or(1)).await?;
    
    db.update_last_seen(&dev.node_id)?;
    println!("{} {} is now {}", "✓".green(), dev.name.cyan(), "ON".green().bold());
    
    Ok(())
}

/// Turn a device off
pub async fn off(device: &str, db: &Database, verbose: bool) -> anyhow::Result<()> {
    let dev = db.get_device(device)?
        .ok_or_else(|| anyhow::anyhow!("Device not found: {}", device))?;
    
    if verbose {
        println!("Sending OFF command to {} ({})", dev.name, dev.node_id);
    }
    
    commands::send_off(&dev.node_id, dev.endpoint_id.unwrap_or(1)).await?;
    
    db.update_last_seen(&dev.node_id)?;
    println!("{} {} is now {}", "✓".green(), dev.name.cyan(), "OFF".red().bold());
    
    Ok(())
}

/// Toggle a device on/off
pub async fn toggle(device: &str, db: &Database, verbose: bool) -> anyhow::Result<()> {
    let dev = db.get_device(device)?
        .ok_or_else(|| anyhow::anyhow!("Device not found: {}", device))?;
    
    if verbose {
        println!("Sending TOGGLE command to {} ({})", dev.name, dev.node_id);
    }
    
    commands::send_toggle(&dev.node_id, dev.endpoint_id.unwrap_or(1)).await?;
    
    db.update_last_seen(&dev.node_id)?;
    println!("{} {} toggled", "✓".green(), dev.name.cyan());
    
    Ok(())
}

/// Set device level (brightness, color)
pub async fn set(device: &str, value: &str, db: &Database, verbose: bool) -> anyhow::Result<()> {
    let dev = db.get_device(device)?
        .ok_or_else(|| anyhow::anyhow!("Device not found: {}", device))?;
    
    // Parse value - could be percentage, color name, or hex color
    let parsed = parse_value(value)?;
    
    if verbose {
        println!("Setting {} ({}) to {:?}", dev.name, dev.node_id, parsed);
    }
    
    match parsed {
        ParsedValue::Brightness(level) => {
            commands::send_brightness(&dev.node_id, dev.endpoint_id.unwrap_or(1), level).await?;
            println!("{} {} brightness set to {}%", "✓".green(), dev.name.cyan(), level);
        }
        ParsedValue::ColorTemp(temp) => {
            commands::send_color_temp(&dev.node_id, dev.endpoint_id.unwrap_or(1), temp).await?;
            println!("{} {} color temperature set to {}K", "✓".green(), dev.name.cyan(), temp);
        }
        ParsedValue::ColorRgb(r, g, b) => {
            commands::send_color_rgb(&dev.node_id, dev.endpoint_id.unwrap_or(1), r, g, b).await?;
            println!("{} {} color set to RGB({}, {}, {})", "✓".green(), dev.name.cyan(), r, g, b);
        }
    }
    
    db.update_last_seen(&dev.node_id)?;
    Ok(())
}

/// Get device status
pub async fn status(device: Option<&str>, db: &Database, verbose: bool) -> anyhow::Result<()> {
    match device {
        Some(name) => {
            // Single device status
            let dev = db.get_device(name)?
                .ok_or_else(|| anyhow::anyhow!("Device not found: {}", name))?;
            
            if verbose {
                println!("Querying status of {} ({})", dev.name, dev.node_id);
            }
            
            let state = commands::get_status(&dev.node_id, dev.endpoint_id.unwrap_or(1)).await?;
            print_device_status(&dev.name, &state);
        }
        None => {
            // All devices status
            let devices = db.list_devices(None)?;
            
            if devices.is_empty() {
                println!("{}", "No devices configured.".yellow());
                return Ok(());
            }
            
            println!("{:<20} {:<10} {:<10} {:<15}", 
                "DEVICE".bold(), "STATE".bold(), "LEVEL".bold(), "ROOM".bold());
            println!("{}", "-".repeat(55));
            
            for dev in devices {
                match commands::get_status(&dev.node_id, dev.endpoint_id.unwrap_or(1)).await {
                    Ok(state) => {
                        let on_off = if state.on { "ON".green() } else { "OFF".red() };
                        let level = state.level.map(|l| format!("{}%", l)).unwrap_or("-".to_string());
                        let room = dev.room.as_deref().unwrap_or("-");
                        println!("{:<20} {:<10} {:<10} {:<15}", dev.name, on_off, level, room);
                    }
                    Err(e) => {
                        if verbose {
                            eprintln!("Error querying {}: {}", dev.name, e);
                        }
                        println!("{:<20} {:<10} {:<10} {:<15}", 
                            dev.name, "?".yellow(), "-", dev.room.as_deref().unwrap_or("-"));
                    }
                }
            }
        }
    }
    
    Ok(())
}

fn print_device_status(name: &str, state: &DeviceState) {
    println!("{}", format!("Status: {}", name).bold());
    println!("{}", "-".repeat(30));
    
    let on_off = if state.on { "ON".green().bold() } else { "OFF".red().bold() };
    println!("{:<15} {}", "Power:", on_off);
    
    if let Some(level) = state.level {
        println!("{:<15} {}%", "Brightness:", level);
    }
    
    if let Some(temp) = state.color_temp {
        println!("{:<15} {}K", "Color Temp:", temp);
    }
    
    if let Some((r, g, b)) = state.color_rgb {
        println!("{:<15} RGB({}, {}, {})", "Color:", r, g, b);
    }
}

#[derive(Debug)]
enum ParsedValue {
    Brightness(u8),
    ColorTemp(u16),
    ColorRgb(u8, u8, u8),
}

fn parse_value(value: &str) -> anyhow::Result<ParsedValue> {
    let value = value.trim().to_lowercase();
    
    // Check for percentage (brightness)
    if value.ends_with('%') {
        let num: u8 = value.trim_end_matches('%').parse()?;
        return Ok(ParsedValue::Brightness(num.min(100)));
    }
    
    // Check for plain number (brightness)
    if let Ok(num) = value.parse::<u8>() {
        return Ok(ParsedValue::Brightness(num.min(100)));
    }
    
    // Check for hex color
    if value.starts_with('#') && value.len() == 7 {
        let r = u8::from_str_radix(&value[1..3], 16)?;
        let g = u8::from_str_radix(&value[3..5], 16)?;
        let b = u8::from_str_radix(&value[5..7], 16)?;
        return Ok(ParsedValue::ColorRgb(r, g, b));
    }
    
    // Check for color names
    match value.as_str() {
        "warm" | "warm white" => Ok(ParsedValue::ColorTemp(2700)),
        "cool" | "cool white" => Ok(ParsedValue::ColorTemp(6500)),
        "daylight" => Ok(ParsedValue::ColorTemp(5000)),
        "soft" | "soft white" => Ok(ParsedValue::ColorTemp(3000)),
        "red" => Ok(ParsedValue::ColorRgb(255, 0, 0)),
        "green" => Ok(ParsedValue::ColorRgb(0, 255, 0)),
        "blue" => Ok(ParsedValue::ColorRgb(0, 0, 255)),
        "white" => Ok(ParsedValue::ColorRgb(255, 255, 255)),
        "orange" => Ok(ParsedValue::ColorRgb(255, 165, 0)),
        "purple" => Ok(ParsedValue::ColorRgb(128, 0, 128)),
        "pink" => Ok(ParsedValue::ColorRgb(255, 192, 203)),
        "yellow" => Ok(ParsedValue::ColorRgb(255, 255, 0)),
        _ => {
            // Try parsing as color temp in Kelvin (e.g., "4000K")
            if value.ends_with('k') {
                let temp: u16 = value.trim_end_matches('k').parse()?;
                return Ok(ParsedValue::ColorTemp(temp));
            }
            anyhow::bail!("Unknown value format: {}. Use percentage (50%), color name (warm), or hex (#FF5500)", value)
        }
    }
}
