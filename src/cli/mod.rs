//! CLI command definitions and handlers

pub mod control;
pub mod devices;
pub mod discover;
pub mod room;

use clap::{Parser, Subcommand};
use crate::db::Database;

#[derive(Parser)]
#[command(name = "smarthome")]
#[command(author = "Kevin Willoughby")]
#[command(version)]
#[command(about = "Control Matter smart home devices from the command line")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
    
    /// Enable verbose output
    #[arg(short, long, global = true)]
    pub verbose: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Discover Matter devices on the network
    Discover {
        /// Timeout in seconds
        #[arg(short, long, default_value = "5")]
        timeout: u64,
        
        /// Show only commissionable devices
        #[arg(long)]
        commissionable: bool,
    },
    
    /// Commission a device to this controller's fabric
    Commission {
        /// Manual pairing code (e.g., 1577-384-0075)
        code: String,
        
        /// Device IP address (if known)
        #[arg(short, long)]
        address: Option<String>,
        
        /// Friendly name for the device
        #[arg(short, long)]
        name: Option<String>,
    },
    
    /// Manage devices
    #[command(subcommand)]
    Devices(devices::DevicesCommand),
    
    /// Control a device - turn it on
    On {
        /// Device name or ID
        device: String,
    },
    
    /// Control a device - turn it off
    Off {
        /// Device name or ID
        device: String,
    },
    
    /// Toggle a device on/off
    Toggle {
        /// Device name or ID
        device: String,
    },
    
    /// Set device level (brightness, etc.)
    Set {
        /// Device name or ID
        device: String,
        
        /// Value to set (0-100 for brightness, or color like "warm", "cool", "#FF5500")
        value: String,
    },
    
    /// Get device status
    Status {
        /// Device name or ID (optional, shows all if omitted)
        device: Option<String>,
    },
    
    /// Manage rooms
    #[command(subcommand)]
    Room(room::RoomCommand),
    
    /// Control all devices in a room
    RoomControl {
        /// Room name
        room: String,
        
        /// Action: on, off, or a brightness value
        action: String,
    },
    
    /// Initialize or reset the controller
    Init {
        /// Force re-initialization (destroys existing fabric)
        #[arg(long)]
        force: bool,
    },
}

impl Cli {
    pub async fn execute(self, db: &Database) -> anyhow::Result<()> {
        match self.command {
            Commands::Discover { timeout, commissionable } => {
                discover::discover(timeout, commissionable, self.verbose).await
            }
            Commands::Commission { code, address, name } => {
                discover::commission(&code, address.as_deref(), name.as_deref(), db, self.verbose).await
            }
            Commands::Devices(cmd) => cmd.execute(db),
            Commands::On { device } => control::on(&device, db, self.verbose).await,
            Commands::Off { device } => control::off(&device, db, self.verbose).await,
            Commands::Toggle { device } => control::toggle(&device, db, self.verbose).await,
            Commands::Set { device, value } => control::set(&device, &value, db, self.verbose).await,
            Commands::Status { device } => control::status(device.as_deref(), db, self.verbose).await,
            Commands::Room(cmd) => cmd.execute(db),
            Commands::RoomControl { room, action } => {
                room::control_room(&room, &action, db, self.verbose).await
            }
            Commands::Init { force } => {
                crate::matter::controller::initialize(force, self.verbose).await
            }
        }
    }
}
