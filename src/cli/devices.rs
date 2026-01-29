//! Device management commands

use clap::Subcommand;
use colored::Colorize;
use crate::db::Database;

#[derive(Subcommand)]
pub enum DevicesCommand {
    /// List all devices
    List {
        /// Output format (table, json)
        #[arg(short, long, default_value = "table")]
        output: String,
        
        /// Filter by room
        #[arg(short, long)]
        room: Option<String>,
    },
    
    /// Add/register a device (after commissioning)
    Add {
        /// Matter node ID
        node_id: String,
        
        /// Friendly name
        #[arg(short, long)]
        name: String,
        
        /// Device type (light, switch, plug)
        #[arg(short = 't', long)]
        device_type: Option<String>,
        
        /// Room assignment
        #[arg(short, long)]
        room: Option<String>,
    },
    
    /// Remove a device from the database
    Remove {
        /// Device name or ID
        device: String,
        
        /// Skip confirmation
        #[arg(short, long)]
        force: bool,
    },
    
    /// Rename a device
    Rename {
        /// Current name or ID
        device: String,
        
        /// New name
        new_name: String,
    },
    
    /// Move device to a room
    Move {
        /// Device name or ID
        device: String,
        
        /// Room name
        room: String,
    },
    
    /// Show device details
    Info {
        /// Device name or ID
        device: String,
    },
}

impl DevicesCommand {
    pub fn execute(self, db: &Database) -> anyhow::Result<()> {
        match self {
            DevicesCommand::List { output, room } => list_devices(db, &output, room.as_deref()),
            DevicesCommand::Add { node_id, name, device_type, room } => {
                add_device(db, &node_id, &name, device_type.as_deref(), room.as_deref())
            }
            DevicesCommand::Remove { device, force } => remove_device(db, &device, force),
            DevicesCommand::Rename { device, new_name } => rename_device(db, &device, &new_name),
            DevicesCommand::Move { device, room } => move_device(db, &device, &room),
            DevicesCommand::Info { device } => device_info(db, &device),
        }
    }
}

fn list_devices(db: &Database, output: &str, room_filter: Option<&str>) -> anyhow::Result<()> {
    let devices = db.list_devices(room_filter)?;
    
    if devices.is_empty() {
        println!("{}", "No devices found.".yellow());
        println!("Run {} to find devices on your network.", "smarthome discover".cyan());
        return Ok(());
    }
    
    match output {
        "json" => {
            println!("{}", serde_json::to_string_pretty(&devices)?);
        }
        _ => {
            // Table output
            println!("{:<20} {:<15} {:<15} {:<20}", 
                "NAME".bold(), "TYPE".bold(), "ROOM".bold(), "NODE ID".bold());
            println!("{}", "-".repeat(70));
            
            for device in devices {
                let room = device.room.as_deref().unwrap_or("-");
                let dtype = device.device_type.as_deref().unwrap_or("unknown");
                println!("{:<20} {:<15} {:<15} {:<20}", 
                    device.name.green(), dtype, room, device.node_id.dimmed());
            }
        }
    }
    
    Ok(())
}

fn add_device(
    db: &Database,
    node_id: &str,
    name: &str,
    device_type: Option<&str>,
    room: Option<&str>,
) -> anyhow::Result<()> {
    db.add_device(node_id, name, device_type, room)?;
    println!("{} Added device {} ({})", "✓".green(), name.cyan(), node_id);
    Ok(())
}

fn remove_device(db: &Database, device: &str, force: bool) -> anyhow::Result<()> {
    if !force {
        println!("Remove device {}? This won't unpair it from the fabric.", device.yellow());
        println!("Use {} to confirm.", "--force".cyan());
        return Ok(());
    }
    
    db.remove_device(device)?;
    println!("{} Removed device {}", "✓".green(), device);
    Ok(())
}

fn rename_device(db: &Database, device: &str, new_name: &str) -> anyhow::Result<()> {
    db.rename_device(device, new_name)?;
    println!("{} Renamed {} → {}", "✓".green(), device, new_name.cyan());
    Ok(())
}

fn move_device(db: &Database, device: &str, room: &str) -> anyhow::Result<()> {
    db.move_device_to_room(device, room)?;
    println!("{} Moved {} to room {}", "✓".green(), device.cyan(), room.cyan());
    Ok(())
}

fn device_info(db: &Database, device: &str) -> anyhow::Result<()> {
    let dev = db.get_device(device)?
        .ok_or_else(|| anyhow::anyhow!("Device not found: {}", device))?;
    
    println!("{}", "Device Info".bold());
    println!("{}", "-".repeat(40));
    println!("{:<15} {}", "Name:".bold(), dev.name.green());
    println!("{:<15} {}", "Node ID:".bold(), dev.node_id);
    println!("{:<15} {}", "Type:".bold(), dev.device_type.as_deref().unwrap_or("unknown"));
    println!("{:<15} {}", "Room:".bold(), dev.room.as_deref().unwrap_or("-"));
    println!("{:<15} {}", "Endpoint:".bold(), dev.endpoint_id.map(|e| e.to_string()).unwrap_or("-".to_string()));
    
    if let Some(commissioned) = dev.commissioned_at {
        println!("{:<15} {}", "Commissioned:".bold(), commissioned);
    }
    if let Some(seen) = dev.last_seen {
        println!("{:<15} {}", "Last seen:".bold(), seen);
    }
    
    Ok(())
}
