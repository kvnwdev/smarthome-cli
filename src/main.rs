//! Smart Home CLI - Control Matter devices from the command line

mod cli;
mod config;
mod db;
mod matter;

use clap::Parser;
use cli::Cli;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize config directory
    config::ensure_config_dir()?;
    
    // Initialize database
    let db = db::Database::open()?;
    db.initialize()?;
    
    // Parse CLI and execute
    let cli = Cli::parse();
    cli.execute(&db).await
}
