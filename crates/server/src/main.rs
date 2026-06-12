//! `burrow-server` — the public-facing reverse-proxy + tunnel manager.
//!
//! Scaffold: argument + logging wiring is in place; the HTTP/HTTPS listeners,
//! embedded SSH server, ACME, and JSON API land in the next build steps
//! (see ROADMAP.md / the build sequence in the plan).

use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "burrow-server",
    version,
    about = "burrow reverse-proxy + tunnel server"
)]
struct Args {
    /// Admin/control-plane domain (serves the JSON API).
    #[arg(long, env = "BURROW_ADMIN_DOMAIN")]
    admin_domain: Option<String>,

    /// HTTP listener port (ACME challenges + redirect to HTTPS).
    #[arg(long, env = "BURROW_HTTP_PORT", default_value_t = 80)]
    http_port: u16,

    /// HTTPS listener port.
    #[arg(long, env = "BURROW_HTTPS_PORT", default_value_t = 443)]
    https_port: u16,

    /// Embedded SSH server port for client reverse tunnels.
    #[arg(long, env = "BURROW_SSH_PORT", default_value_t = 2222)]
    ssh_port: u16,

    /// Database directory.
    #[arg(long, env = "BURROW_DB_DIR", default_value = "./burrow-data")]
    db_dir: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing();
    let args = Args::parse();
    tracing::info!(
        version = burrow_core::VERSION,
        ?args,
        "burrow-server starting"
    );
    println!(
        "burrow-server {} — scaffold. Server implementation lands in the next build steps.",
        burrow_core::VERSION
    );
    Ok(())
}

fn init_tracing() {
    use tracing_subscriber::EnvFilter;
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();
}
