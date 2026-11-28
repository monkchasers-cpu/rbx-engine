//! rbx-engine: A Rust-based Roblox engine focused on maximum FPS using DirectX 12
//!
//! This engine aims to load and render Roblox place files (.rbxl) with high performance
//! by leveraging DirectX 12's low-level GPU control and modern Rust practices.

mod renderer;
mod scene;
mod assets;
mod platform;

use anyhow::Result;
use tracing::{info, error};

fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env()
            .add_directive("rbx_engine=debug".parse()?))
        .init();

    info!("Starting rbx-engine v{}", env!("CARGO_PKG_VERSION"));

    // Create and run the application
    let mut app = platform::Application::new()?;
    app.run()?;

    info!("Engine shutdown complete");
    Ok(())
}