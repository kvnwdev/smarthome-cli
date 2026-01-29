//! Database module for device and room management

pub mod models;
pub mod schema;

use rusqlite::{Connection, params};
use std::path::PathBuf;
use crate::config;
use models::Device;

pub struct Database {
    conn: Connection,
}

impl Database {
    /// Open or create the database
    pub fn open() -> anyhow::Result<Self> {
        let path = config::db_path();
        let conn = Connection::open(&path)?;
        Ok(Self { conn })
    }
    
    /// Open an in-memory database (for testing)
    #[allow(dead_code)]
    pub fn open_memory() -> anyhow::Result<Self> {
        let conn = Connection::open_in_memory()?;
        Ok(Self { conn })
    }
    
    /// Initialize the database schema
    pub fn initialize(&self) -> anyhow::Result<()> {
        self.conn.execute_batch(schema::SCHEMA)?;
        Ok(())
    }
    
    /// Add a new device
    pub fn add_device(
        &self,
        node_id: &str,
        name: &str,
        device_type: Option<&str>,
        room: Option<&str>,
    ) -> anyhow::Result<()> {
        self.conn.execute(
            "INSERT INTO devices (node_id, name, device_type, room, commissioned_at)
             VALUES (?1, ?2, ?3, ?4, datetime('now'))
             ON CONFLICT(node_id) DO UPDATE SET
                name = ?2,
                device_type = COALESCE(?3, device_type),
                room = COALESCE(?4, room)",
            params![node_id, name, device_type, room],
        )?;
        Ok(())
    }
    
    /// Get a device by name or node_id
    pub fn get_device(&self, name_or_id: &str) -> anyhow::Result<Option<Device>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, node_id, name, device_type, room, endpoint_id, commissioned_at, last_seen
             FROM devices
             WHERE name = ?1 OR node_id = ?1"
        )?;
        
        let device = stmt.query_row([name_or_id], |row| {
            Ok(Device {
                id: row.get(0)?,
                node_id: row.get(1)?,
                name: row.get(2)?,
                device_type: row.get(3)?,
                room: row.get(4)?,
                endpoint_id: row.get(5)?,
                commissioned_at: row.get(6)?,
                last_seen: row.get(7)?,
            })
        }).ok();
        
        Ok(device)
    }
    
    /// List all devices, optionally filtered by room
    pub fn list_devices(&self, room: Option<&str>) -> anyhow::Result<Vec<Device>> {
        let mut devices = Vec::new();
        
        let sql = match room {
            Some(_) => "SELECT id, node_id, name, device_type, room, endpoint_id, commissioned_at, last_seen
                        FROM devices WHERE room = ?1 ORDER BY name",
            None => "SELECT id, node_id, name, device_type, room, endpoint_id, commissioned_at, last_seen
                     FROM devices ORDER BY room, name",
        };
        
        let mut stmt = self.conn.prepare(sql)?;
        
        let rows = if let Some(r) = room {
            stmt.query([r])?
        } else {
            stmt.query([])?
        };
        
        let mapped = rows.mapped(|row| {
            Ok(Device {
                id: row.get(0)?,
                node_id: row.get(1)?,
                name: row.get(2)?,
                device_type: row.get(3)?,
                room: row.get(4)?,
                endpoint_id: row.get(5)?,
                commissioned_at: row.get(6)?,
                last_seen: row.get(7)?,
            })
        });
        
        for device in mapped {
            devices.push(device?);
        }
        
        Ok(devices)
    }
    
    /// Remove a device
    pub fn remove_device(&self, name_or_id: &str) -> anyhow::Result<()> {
        self.conn.execute(
            "DELETE FROM devices WHERE name = ?1 OR node_id = ?1",
            [name_or_id],
        )?;
        Ok(())
    }
    
    /// Rename a device
    pub fn rename_device(&self, name_or_id: &str, new_name: &str) -> anyhow::Result<()> {
        self.conn.execute(
            "UPDATE devices SET name = ?2 WHERE name = ?1 OR node_id = ?1",
            params![name_or_id, new_name],
        )?;
        Ok(())
    }
    
    /// Move a device to a room
    pub fn move_device_to_room(&self, name_or_id: &str, room: &str) -> anyhow::Result<()> {
        self.conn.execute(
            "UPDATE devices SET room = ?2 WHERE name = ?1 OR node_id = ?1",
            params![name_or_id, room],
        )?;
        Ok(())
    }
    
    /// Update last_seen timestamp
    pub fn update_last_seen(&self, node_id: &str) -> anyhow::Result<()> {
        self.conn.execute(
            "UPDATE devices SET last_seen = datetime('now') WHERE node_id = ?1",
            [node_id],
        )?;
        Ok(())
    }
    
    /// List all rooms with device count
    pub fn list_rooms(&self) -> anyhow::Result<Vec<(String, i32)>> {
        let mut stmt = self.conn.prepare(
            "SELECT room, COUNT(*) as count FROM devices 
             WHERE room IS NOT NULL 
             GROUP BY room ORDER BY room"
        )?;
        
        let rooms = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i32>(1)?))
        })?;
        
        let mut result = Vec::new();
        for room in rooms {
            result.push(room?);
        }
        Ok(result)
    }
    
    /// Create a room (by assigning it to at least one device, or just noting it)
    pub fn create_room(&self, _name: &str) -> anyhow::Result<()> {
        // Rooms are implicit - they exist when devices are assigned to them
        // This is a no-op but could be extended to store room metadata
        Ok(())
    }
    
    /// Delete a room (unassign all devices from it)
    pub fn delete_room(&self, name: &str) -> anyhow::Result<()> {
        self.conn.execute(
            "UPDATE devices SET room = NULL WHERE room = ?1",
            [name],
        )?;
        Ok(())
    }
    
    /// Rename a room
    pub fn rename_room(&self, old_name: &str, new_name: &str) -> anyhow::Result<()> {
        self.conn.execute(
            "UPDATE devices SET room = ?2 WHERE room = ?1",
            params![old_name, new_name],
        )?;
        Ok(())
    }
}
