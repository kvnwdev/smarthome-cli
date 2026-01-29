//! Configuration directory and file paths

use directories::ProjectDirs;
use std::path::PathBuf;
use std::fs;

/// Get the configuration directory path
pub fn config_dir() -> PathBuf {
    ProjectDirs::from("dev", "kvnw", "smarthome")
        .map(|d| d.config_dir().to_path_buf())
        .unwrap_or_else(|| {
            dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".config")
                .join("smarthome")
        })
}

/// Get the database file path
pub fn db_path() -> PathBuf {
    config_dir().join("devices.db")
}

/// Get the certificates directory path
pub fn certs_dir() -> PathBuf {
    config_dir().join("certs")
}

/// Get the CA certificate path
pub fn ca_cert_path() -> PathBuf {
    certs_dir().join("ca.pem")
}

/// Get the controller certificate path
pub fn controller_cert_path() -> PathBuf {
    certs_dir().join("controller.pem")
}

/// Get the controller key path
pub fn controller_key_path() -> PathBuf {
    certs_dir().join("controller.key")
}

/// Ensure the configuration directory exists
pub fn ensure_config_dir() -> anyhow::Result<()> {
    let dir = config_dir();
    if !dir.exists() {
        fs::create_dir_all(&dir)?;
    }
    
    let certs = certs_dir();
    if !certs.exists() {
        fs::create_dir_all(&certs)?;
    }
    
    Ok(())
}
