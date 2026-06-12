//! Data types shared across the API, the database, and the client.
//!
//! Ported from boringproxy's `database.go` entities, with serde derives so the
//! same structs serialize to the JSON API and persist to the embedded DB.

use serde::{Deserialize, Serialize};

/// Where TLS is terminated for a tunnel.
///
/// MVP implements [`TlsTermination::Server`] and [`TlsTermination::Passthrough`];
/// the client-side modes are tracked in ROADMAP.md.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum TlsTermination {
    /// Server terminates TLS and reverse-proxies HTTP to the backend.
    #[default]
    Server,
    /// Server terminates TLS and raw-TCP-proxies the (still-encrypted) stream.
    ServerTls,
    /// Server passes the TLS stream through; the client terminates (HTTP).
    Client,
    /// Server passes through; the client raw-TLS-proxies.
    ClientTls,
    /// Raw TLS passthrough, no termination on either side.
    Passthrough,
}

/// A token's owner and optional client scope.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenData {
    pub owner: String,
    /// If set, the token may only act for this client name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<String>,
}

/// A user account.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct User {
    #[serde(default)]
    pub is_admin: bool,
    /// Registered client names belonging to this user.
    #[serde(default)]
    pub clients: Vec<String>,
}

/// Optional HTTP Basic Auth guarding a tunnel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BasicAuth {
    pub username: String,
    pub password: String,
}

/// A tunnel: a public `domain` mapped to a backend reached through the
/// client's reverse SSH tunnel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tunnel {
    pub domain: String,
    pub owner: String,
    pub client_name: String,
    /// Backend the client forwards to (default `127.0.0.1`).
    #[serde(default = "default_client_addr")]
    pub client_addr: String,
    pub client_port: u16,
    /// Port the server's SSH listener binds for this tunnel (0 = auto-allocate).
    #[serde(default)]
    pub tunnel_port: u16,
    /// Bind `0.0.0.0` (external TCP) vs `127.0.0.1`.
    #[serde(default)]
    pub allow_external_tcp: bool,
    #[serde(default)]
    pub tls_termination: TlsTermination,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basic_auth: Option<BasicAuth>,
    /// Unix seconds; used to order lists by date (boringproxy #153).
    #[serde(default)]
    pub created_at: u64,
}

fn default_client_addr() -> String {
    "127.0.0.1".to_string()
}

/// Request body for `POST /api/tunnels`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTunnelRequest {
    pub domain: String,
    #[serde(default)]
    pub owner: Option<String>,
    pub client_name: String,
    #[serde(default = "default_client_addr")]
    pub client_addr: String,
    pub client_port: u16,
    #[serde(default)]
    pub allow_external_tcp: bool,
    #[serde(default)]
    pub tls_termination: TlsTermination,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basic_auth: Option<BasicAuth>,
}
