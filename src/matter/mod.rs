//! Matter protocol integration
//! 
//! This module wraps Matter protocol operations including:
//! - Device discovery via mDNS
//! - Device commissioning (PASE/CASE)
//! - Cluster commands (OnOff, LevelControl, ColorControl)

pub mod commands;
pub mod controller;
pub mod discovery;
