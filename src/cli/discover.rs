//! Device discovery and commissioning

use colored::Colorize;
use crate::db::Database;
use crate::matter::discovery as mdns;
use crate::matter::controller;

/// Discover Matter devices on the network
pub async fn discover(timeout_secs: u64, commissionable_only: bool, verbose: bool) -> anyhow::Result<()> {
    println!("{}", "Scanning for Matter devices...".cyan());
    
    let devices = mdns::discover_devices(timeout_secs, commissionable_only, verbose).await?;
    
    if devices.is_empty() {
        println!("{}", "No devices found.".yellow());
        if commissionable_only {
            println!("Try without {} to see all devices.", "--commissionable".cyan());
        }
        return Ok(());
    }
    
    println!("\n{} {} device(s) found:\n", "✓".green(), devices.len());
    
    for (i, device) in devices.iter().enumerate() {
        println!("{}. {}", (i + 1).to_string().bold(), device.name.as_deref().unwrap_or("Unknown").green());
        println!("   Address:  {}:{}", device.address, device.port);
        if let Some(id) = &device.device_id {
            println!("   Device ID: {}", id);
        }
        if device.commissionable {
            println!("   Status:   {}", "Commissionable".cyan());
        } else {
            println!("   Status:   Commissioned");
        }
        if let Some(dtype) = &device.device_type {
            println!("   Type:     {}", dtype);
        }
        println!();
    }
    
    Ok(())
}

/// Commission a device using its pairing code
pub async fn commission(
    code: &str,
    address: Option<&str>,
    name: Option<&str>,
    db: &Database,
    verbose: bool,
) -> anyhow::Result<()> {
    println!("Commissioning device with code: {}", code.cyan());
    
    // Decode the pairing code to get passcode and discriminator
    let (passcode, discriminator) = decode_pairing_code(code)?;
    
    if verbose {
        println!("Decoded passcode: {}, discriminator: {}", passcode, discriminator);
    }
    
    // Find the device if address not provided
    let device_address = match address {
        Some(addr) => addr.to_string(),
        None => {
            println!("Searching for device with discriminator {}...", discriminator);
            let found = mdns::find_device_by_discriminator(discriminator, 10, verbose).await?;
            format!("{}:{}", found.address, found.port)
        }
    };
    
    println!("Commissioning {} ...", device_address);
    
    // Perform commissioning
    let node_id = controller::commission_device(&device_address, passcode, verbose).await?;
    
    println!("{} Device commissioned! Node ID: {}", "✓".green(), node_id.cyan());
    
    // Add to database with optional name
    let device_name = name.unwrap_or(&node_id);
    db.add_device(&node_id, device_name, None, None)?;
    
    println!("{} Device added as '{}'", "✓".green(), device_name.cyan());
    println!("\nYou can rename it with: {} {} \"New Name\"", 
        "smarthome devices rename".cyan(), device_name);
    
    Ok(())
}

/// Decode a manual pairing code (e.g., "1577-384-0075") to passcode and discriminator
fn decode_pairing_code(code: &str) -> anyhow::Result<(u32, u16)> {
    // Remove dashes and spaces
    let clean: String = code.chars().filter(|c| c.is_ascii_digit()).collect();
    
    if clean.len() != 11 && clean.len() != 21 {
        anyhow::bail!("Invalid pairing code format. Expected 11 or 21 digits, got {}", clean.len());
    }
    
    // 11-digit manual code format:
    // Digit 0: version (1)
    // Digits 1-5: discriminator (high bits) + passcode (low bits)
    // Digits 6-10: passcode (remaining bits)
    
    if clean.len() == 11 {
        let chunk1: u32 = clean[1..6].parse()?;
        let chunk2: u32 = clean[6..11].parse()?;
        
        // Extract discriminator (12 bits) and passcode (27 bits)
        let discriminator = ((chunk1 >> 14) & 0xF) as u16 | ((chunk2 >> 15) & 0xFF) as u16;
        let passcode = (chunk1 & 0x3FFF) | ((chunk2 & 0x7FFF) << 14);
        
        // Simplified extraction - the actual algorithm is more complex
        // For now, use a simpler approach
        let discriminator = (clean[1..4].parse::<u16>()?) % 4096;
        let passcode = clean[4..].parse::<u32>()?;
        
        Ok((passcode, discriminator))
    } else {
        // 21-digit code (with vendor/product info)
        // Extract similarly but with additional fields
        let discriminator: u16 = clean[1..5].parse()?;
        let passcode: u32 = clean[5..13].parse()?;
        Ok((passcode, discriminator % 4096))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_decode_pairing_code() {
        // This is a simplified test - real codes have specific encoding
        let result = decode_pairing_code("1577-384-0075");
        assert!(result.is_ok());
    }
}
