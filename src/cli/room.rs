//! Room management and control

use clap::Subcommand;
use colored::Colorize;
use crate::db::Database;
use crate::matter::commands;

#[derive(Subcommand)]
pub enum RoomCommand {
    /// List all rooms
    List,
    
    /// Create a new room
    Create {
        /// Room name
        name: String,
    },
    
    /// Delete a room (doesn't delete devices)
    Delete {
        /// Room name
        name: String,
    },
    
    /// Rename a room
    Rename {
        /// Current name
        old_name: String,
        
        /// New name
        new_name: String,
    },
    
    /// Show devices in a room
    Show {
        /// Room name
        name: String,
    },
}

impl RoomCommand {
    pub fn execute(self, db: &Database) -> anyhow::Result<()> {
        match self {
            RoomCommand::List => list_rooms(db),
            RoomCommand::Create { name } => create_room(db, &name),
            RoomCommand::Delete { name } => delete_room(db, &name),
            RoomCommand::Rename { old_name, new_name } => rename_room(db, &old_name, &new_name),
            RoomCommand::Show { name } => show_room(db, &name),
        }
    }
}

fn list_rooms(db: &Database) -> anyhow::Result<()> {
    let rooms = db.list_rooms()?;
    
    if rooms.is_empty() {
        println!("{}", "No rooms configured.".yellow());
        println!("Assign devices to rooms with: {} <device> <room>", "smarthome devices move".cyan());
        return Ok(());
    }
    
    println!("{}", "Rooms:".bold());
    println!("{}", "-".repeat(40));
    
    for (room, count) in rooms {
        println!("  {:<20} {} device(s)", room.green(), count);
    }
    
    Ok(())
}

fn create_room(db: &Database, name: &str) -> anyhow::Result<()> {
    db.create_room(name)?;
    println!("{} Created room '{}'", "✓".green(), name.cyan());
    Ok(())
}

fn delete_room(db: &Database, name: &str) -> anyhow::Result<()> {
    db.delete_room(name)?;
    println!("{} Deleted room '{}' (devices moved to no room)", "✓".green(), name);
    Ok(())
}

fn rename_room(db: &Database, old_name: &str, new_name: &str) -> anyhow::Result<()> {
    db.rename_room(old_name, new_name)?;
    println!("{} Renamed room {} → {}", "✓".green(), old_name, new_name.cyan());
    Ok(())
}

fn show_room(db: &Database, name: &str) -> anyhow::Result<()> {
    let devices = db.list_devices(Some(name))?;
    
    if devices.is_empty() {
        println!("No devices in room '{}'", name.yellow());
        return Ok(());
    }
    
    println!("{} ({})", name.bold(), format!("{} devices", devices.len()).dimmed());
    println!("{}", "-".repeat(40));
    
    for dev in devices {
        let dtype = dev.device_type.as_deref().unwrap_or("unknown");
        println!("  {} ({})", dev.name.green(), dtype);
    }
    
    Ok(())
}

/// Control all devices in a room
pub async fn control_room(room: &str, action: &str, db: &Database, verbose: bool) -> anyhow::Result<()> {
    let devices = db.list_devices(Some(room))?;
    
    if devices.is_empty() {
        anyhow::bail!("No devices in room '{}'", room);
    }
    
    let action_lower = action.to_lowercase();
    
    println!("{} {} in room '{}'...", 
        match action_lower.as_str() {
            "on" => "Turning on",
            "off" => "Turning off",
            _ => "Setting",
        },
        format!("{} device(s)", devices.len()),
        room.cyan()
    );
    
    let mut success = 0;
    let mut failed = 0;
    
    for dev in &devices {
        let endpoint = dev.endpoint_id.unwrap_or(1);
        let result = match action_lower.as_str() {
            "on" => commands::send_on(&dev.node_id, endpoint).await,
            "off" => commands::send_off(&dev.node_id, endpoint).await,
            value => {
                // Parse as brightness
                if let Ok(level) = value.trim_end_matches('%').parse::<u8>() {
                    commands::send_brightness(&dev.node_id, endpoint, level.min(100)).await
                } else {
                    anyhow::bail!("Unknown action: {}. Use 'on', 'off', or a brightness value.", action);
                }
            }
        };
        
        match result {
            Ok(_) => {
                if verbose {
                    println!("  {} {}", "✓".green(), dev.name);
                }
                success += 1;
                let _ = db.update_last_seen(&dev.node_id);
            }
            Err(e) => {
                if verbose {
                    eprintln!("  {} {} - {}", "✗".red(), dev.name, e);
                }
                failed += 1;
            }
        }
    }
    
    if failed == 0 {
        println!("{} All {} device(s) updated", "✓".green(), success);
    } else {
        println!("{} {}/{} device(s) updated ({} failed)", 
            "⚠".yellow(), success, devices.len(), failed);
    }
    
    Ok(())
}
