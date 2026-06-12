//! `burrow-client` — runs next to a local service and opens a reverse tunnel
//! to a `burrow-server`, giving the service a public endpoint.
//!
//! Scaffold: argument + logging wiring is in place; the API poll loop and the
//! russh reverse tunnel (with keepalive + auto-reconnect) land in the next
//! build steps.

use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "burrow-client", version, about = "burrow tunnel client")]
struct Args {
    /// burrow-server hostname (the admin domain).
    #[arg(long, env = "BURROW_SERVER")]
    server: Option<String>,

    /// Access token minted on the server.
    #[arg(long, env = "BURROW_TOKEN", hide_env_values = true)]
    token: Option<String>,

    /// This client's name. Defaults to `user@hostname` (boringproxy #131).
    #[arg(long, env = "BURROW_CLIENT_NAME")]
    client_name: Option<String>,

    /// Poll interval in milliseconds (0 disables polling; boringproxy #58).
    #[arg(long, env = "BURROW_POLL_INTERVAL_MS", default_value_t = 2000)]
    poll_interval_ms: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing();
    let args = Args::parse();
    let client_name = args.client_name.clone().unwrap_or_else(default_client_name);
    tracing::info!(version = burrow_core::VERSION, %client_name, "burrow-client starting");
    println!(
        "burrow-client {} — scaffold. Client implementation lands in the next build steps.",
        burrow_core::VERSION
    );
    Ok(())
}

/// `user@hostname`, falling back to `burrow-client` if either is unavailable.
fn default_client_name() -> String {
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "user".into());
    let host = std::env::var("HOSTNAME").unwrap_or_else(|_| "host".into());
    format!("{user}@{host}")
}

fn init_tracing() {
    use tracing_subscriber::EnvFilter;
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();
}
