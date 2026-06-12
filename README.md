# burrow

A self-hosted reverse-proxy + tunnel manager in **Rust** — give a private or local
service a public HTTPS endpoint over an encrypted reverse tunnel, with automatic
Let's Encrypt certificates.

burrow is a ground-up **Rust rewrite of [boringproxy](https://github.com/boringproxy/boringproxy)**
(Go, MIT). It keeps boringproxy's model but fixes the design-level issues that pile up in
the original — see [TRIAGE.md](./TRIAGE.md) for how each of the ~56 upstream issues is handled.

> **Status: work in progress.** The workspace, data types, and CI are in place; the server,
> client, and tunnel transport are landing incrementally — see [ROADMAP.md](./ROADMAP.md).

## Why a rewrite

The biggest change: boringproxy's server relies on the **host's `sshd` + `~/.ssh/authorized_keys`**
to terminate the reverse tunnel — the root of a whole cluster of issues (own SSH port,
`GatewayPorts`, authorized-keys location, setcap, "how do SSH connections even work"). burrow
**embeds its own SSH server** (via [`russh`](https://crates.io/crates/russh)): its own host key,
its own key store in the database, its own configurable port and bind address. That single
decision resolves 23 of the triaged issues outright; a cleaner config layer, correct
reverse-proxy header handling, and client keepalive/reconnect cover most of the rest.

- TLS: [`rustls`](https://crates.io/crates/rustls) only — no OpenSSL, no TLS 1.0/1.1.
- Certs: [`rustls-acme`](https://crates.io/crates/rustls-acme) on-demand issuance.
- Storage: [`redb`](https://crates.io/crates/redb) embedded DB.
- Async: [`tokio`](https://crates.io/crates/tokio).

## Architecture

```text
                    :443 (TLS, ACME)            reverse SSH tunnel
public client ──▶ burrow-server ──── routes Host ───▶ burrow-client ──▶ local service
  https://app.example.com   │  embedded russh server          (runs next to your app)
                            └─ JSON API on the admin domain (tokens, tunnels, users)
```

- **`burrow-server`** — runs on a host with a public IP; terminates TLS, routes by hostname,
  runs the embedded SSH server and the JSON API.
- **`burrow-client`** — runs next to your service; authenticates with a token, opens reverse
  tunnels, and forwards traffic to the local backend.

## Requirements

- A server with a **public IP** and a **domain** (admin domain + a record per tunnel host).
- Open ports: **80** (ACME + redirect), **443** (HTTPS), and the SSH port (default **2222**).

## Quickstart (planned)

```bash
# server (public host)
burrow-server --admin-domain bp.example.com --acme-email you@example.com

# mint a token (server admin), then on the machine with your service:
burrow-client --server bp.example.com --token <token>
# create a tunnel app.example.com -> 127.0.0.1:3000 via the API, and it's live over HTTPS.
```

## Repo layout

```
crates/core     shared types, config, storage, proxy helpers
crates/server   burrow-server binary
crates/client   burrow-client binary
deploy          Dockerfile + example systemd unit
```

## Credits

Design and protocol concepts derive from **boringproxy** by Anders Pitman and contributors.
MIT licensed — see [LICENSE](./LICENSE).
