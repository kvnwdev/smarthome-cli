//! Database models

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: i64,
    pub node_id: String,
    pub name: String,
    pub device_type: Option<String>,
    pub room: Option<String>,
    pub endpoint_id: Option<i32>,
    pub commissioned_at: Option<String>,
    pub last_seen: Option<String>,
}
