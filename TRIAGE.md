# boringproxy issue triage

Triage of all open [boringproxy](https://github.com/boringproxy/boringproxy/issues) issues
(56 open; 53 unique actionable rows after de-duping) against burrow's design. Verdicts assume
burrow's stack: embedded `russh` SSH server + client, `rustls-acme`, `redb`, `tokio`, and
config via `clap` with env-var + config-file support.

## Verdict legend

- **RESOLVED-BY-DESIGN** — the rewrite fixes it for free; no extra work.
- **IMPLEMENT** — valid; built into the MVP (effort S/M).
- **ROADMAP** — valid but deferred (see [ROADMAP.md](./ROADMAP.md)).
- **DOCS** — needs documentation, not code.
- **INVALID/STALE** — not applicable to the rewrite.

## Table

| # | Title | Category | Verdict | How burrow handles it |
|---|-------|----------|---------|-----------------------|
| 205 | -allow-http can't get past login/token page | bug | RESOLVED-BY-DESIGN | `Secure` cookie set only over TLS; ACME gated on the real HTTPS listener. Kills the login loop. |
| 200 | Disable insecure TLS versions by default | enhancement | RESOLVED-BY-DESIGN | rustls speaks only TLS 1.2/1.3. |
| 199 | Implement PROXY protocol | enhancement | ROADMAP | Listener designed so a PROXY v1/v2 parser can wrap the accept loop later. |
| 192 | setcap (macOS low ports) | question | DOCS | README: macOS has no setcap; use a high port + redirect, or run as root. |
| 190 | Tunneling redirect to local IP | question | INVALID/STALE | Backend app emits absolute `127.0.0.1` URLs; not a proxy bug. Host is forwarded correctly (#62). |
| 189 | Clarify a public IP is required | docs | DOCS | README "Requirements". |
| 181 | How are ssh connections supposed to work | question | RESOLVED-BY-DESIGN | Embedded russh server — never touches host sshd. Documented model. |
| 178 | Client always attempts certs on non-80/443 | bug | RESOLVED-BY-DESIGN | ACME only when client TLS termination is actually selected. |
| 176 | Usage of the REST API | docs | DOCS | Clean JSON-only `/api/*`, documented. |
| 172 | Flag for disabling admin web GUI | enhancement | RESOLVED-BY-DESIGN | Web UI is optional; MVP is API+CLI only. |
| 171 | Use env vars or file instead of flags | enhancement | RESOLVED-BY-DESIGN | clap `env=` + config-file layering. |
| 167 | Tunnel SSH through TLS | enhancement | ROADMAP | SSH transport behind a trait so a TLS-wrapped transport can slot in. |
| 163 | Allow proxy for SSH (ProxyCommand) | enhancement | ROADMAP | Explicit `--ssh-proxy` dialer later. |
| 158 | No login with admin on HTTP | bug | RESOLVED-BY-DESIGN | Conditional `Secure` cookie on scheme (root cause of #205). |
| 153 | Order lists by date in web UI | enhancement | IMPLEMENT (S) | `created_at` stored in redb; sort by date. |
| 152 | Use a port other than 22 for SSH | enhancement | RESOLVED-BY-DESIGN | Own russh server on `--ssh-port` (default 2222). |
| 151 | Bind to specific ipv4/ipv6 | enhancement | RESOLVED-BY-DESIGN | `--bind-address`. |
| 146 | Delete client tokens when client deleted | enhancement | IMPLEMENT (S) | Cascade delete in one redb transaction. |
| 144 | CLI arg for Let's Encrypt staging | enhancement | RESOLVED-BY-DESIGN | `--acme-staging`. |
| 135 | Load balancing across endpoints | question | ROADMAP | Tunnel registry as domain→Vec<backend> to enable later. |
| 133 | systemd unit files contain secrets | bug | RESOLVED-BY-DESIGN | env/file config → units use `EnvironmentFile=`. |
| 131 | Default client-name to user@hostname | enhancement | RESOLVED-BY-DESIGN | clap default derives `user@host`. |
| 129 | Disable auto certs on client | enhancement | RESOLVED-BY-DESIGN | TLS-termination mode is explicit; "no client cert" is first-class. |
| 128 | Disable/quiet server request logging | enhancement | RESOLVED-BY-DESIGN | `tracing` + `--log-level`/`RUST_LOG`. |
| 126 | Server not working on Windows | bug | INVALID/STALE | Go-specific; re-evaluate empirically on the Rust build. |
| 124 | Handle hop-by-hop headers properly | bug | RESOLVED-BY-DESIGN | Strip RFC 7230 hop-by-hop set + Connection-listed headers before forwarding. |
| 121 | Document ports 80/443/22 required | docs | DOCS | README "Requirements" (SSH port configurable). |
| 117 | Support various DNS provider APIs | enhancement | ROADMAP | DNS-01 provider plumbing; pairs with #116. |
| 116 | DNS ACME challenges | enhancement | ROADMAP | Unlocks wildcard (#15). |
| 114 | Preserve source IP under client termination | bug | ROADMAP | Needs PROXY protocol (#199); server-termination sets X-Forwarded-For now. |
| 112 | Build procedure (go.rice etc.) | bug | INVALID/STALE | cargo + `include_str!`; single `cargo build`. |
| 109 | Client termination allows bogus domains | bug | IMPLEMENT (S) | Validate domain at tunnel-create time. |
| 108 | Guide: run as a service on Linux | docs | DOCS | Hardened systemd unit in `deploy/`. |
| 103 | Control server bind address | enhancement | RESOLVED-BY-DESIGN | `--bind-address` (admin UI off WAN). |
| 98 | Document TLS termination options | docs | DOCS | README "TLS termination". |
| 84 | Bash install script | enhancement | DOCS | Official install script + docs. |
| 73 | Point subdomain to a path | question | ROADMAP | Optional per-tunnel path rewrite. |
| 69 | Validate user doesn't prepend "http" | enhancement | IMPLEMENT (S) | Normalize/validate domain field; pairs with #109. |
| 64 | Require domains be claimed by users | enhancement | ROADMAP | user→domain ownership table. |
| 62 | Host header not passed under client termination | bug | RESOLVED-BY-DESIGN | Forwarder always preserves `Host` + sets X-Forwarded-Host. |
| 61 | Nurturing the community | question | INVALID/STALE | Governance meta, not code. |
| 58 | Configurable polling period + disable | enhancement | IMPLEMENT (S) | `--poll-interval` (0 disables). |
| 57 | API: delete user + protect self-delete | enhancement | IMPLEMENT (M) | `DELETE /api/users/{name}` with last-admin/self guard. |
| 56 | API: delete token + protect self-delete | enhancement | IMPLEMENT (M) | `DELETE /api/tokens/{id}` guarding the in-use token. |
| 49 | Override authorized_keys location | enhancement | RESOLVED-BY-DESIGN | Keys live in redb; no authorized_keys file. |
| 41 | Client needs manual periodic restart | bug | RESOLVED-BY-DESIGN | russh keepalive + exponential-backoff reconnect; server evicts dead tunnels. |
| 40 | Docs: ClientAliveInterval | docs | RESOLVED-BY-DESIGN | Built-in keepalive (own both ends); documented. |
| 32 | Monitoring requests | enhancement | ROADMAP | Prometheus `/metrics`; tracing logs now. |
| 30 | ACME sanity check before cert | enhancement | IMPLEMENT (S) | Pre-flight reachability check before hitting ACME. |
| 25 | Docs: GatewayPorts for external TCP | bug/docs | RESOLVED-BY-DESIGN | Embedded server controls its own forward bind; no host sshd config. |
| 20 | Verbosity in error messages | enhancement | RESOLVED-BY-DESIGN | anyhow context + thiserror + tracing levels. |
| 15 | Wildcard support | enhancement | ROADMAP | Needs DNS-01 (#116/#117). |
| 4 | TLS handshake error wording | enhancement | RESOLVED-BY-DESIGN | Benign scanner handshakes logged at debug. |

## Summary

| Verdict | Count |
|---|---|
| RESOLVED-BY-DESIGN | 23 |
| IMPLEMENT (MVP) | 8 — #153, #146, #109, #69, #58, #57, #56, #30 |
| ROADMAP | 11 — #199, #167, #163, #135, #117, #116, #114, #73, #64, #32, #15 |
| DOCS | 7 — #192, #189, #176, #121, #108, #98, #84 |
| INVALID/STALE | 4 — #190, #126, #112, #61 |

## Genuine bugs the rewrite must not reproduce

1. **#41** — tunnels silently die and need a manual restart → ship keepalive + auto-reconnect
   and server-side liveness eviction. The single most important behavior to get right.
2. **#158 / #205** — unconditional `Secure` cookie breaks HTTP login (silent redirect loop) →
   set `Secure` conditionally on the request scheme; surface a clear error.
3. **#62** — `Host` header dropped under client termination broke vhost backends → always
   preserve `Host` on the upstream request.
4. **#124** — naive header copying enables hop-by-hop smuggling → strip the RFC 7230 set.
5. **#114** — source IP lost under end-to-end (client) termination → don't report `127.0.0.1`
   with no recovery path; design for PROXY protocol (#199).
6. **#109** — bogus-domain tunnels accepted silently → validate at creation time.
