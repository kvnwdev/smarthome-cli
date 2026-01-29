//! Database schema

pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS devices (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    node_id TEXT UNIQUE NOT NULL,
    name TEXT NOT NULL,
    device_type TEXT,
    room TEXT,
    endpoint_id INTEGER DEFAULT 1,
    commissioned_at DATETIME,
    last_seen DATETIME
);

CREATE INDEX IF NOT EXISTS idx_devices_name ON devices(name);
CREATE INDEX IF NOT EXISTS idx_devices_room ON devices(room);

CREATE TABLE IF NOT EXISTS controller (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    controller_id TEXT NOT NULL,
    fabric_id TEXT,
    initialized_at DATETIME,
    ca_cert_path TEXT,
    controller_cert_path TEXT
);
"#;
