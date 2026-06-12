# Roadmap

burrow ships an MVP first (see the build sequence), then the items below. Each
maps to one or more triaged boringproxy issues (see [TRIAGE.md](./TRIAGE.md)).

## MVP (in progress)

- [x] Workspace scaffold + data types + CI
- [ ] `burrow-core`: config (clap + env + file), `redb` store, token auth
- [ ] `burrow-server`: HTTP/HTTPS listeners, `rustls-acme` on-demand certs, SNI routing
- [ ] `burrow-server`: JSON REST API (`/api/tunnels|tokens|users|clients`)
- [ ] `burrow-server`: embedded `russh` SSH server (reverse `tcpip-forward`)
- [ ] `burrow-client`: poll + russh reverse tunnel + keepalive/auto-reconnect
- [ ] Reverse proxy: Host preservation, hop-by-hop strip, `X-Forwarded-*`, basic-auth
- [ ] Server-side TLS termination end-to-end

## Post-MVP

- [ ] Web UI (`--enable-web-ui`) — boringproxy #172 keeps it optional
- [ ] Client-side TLS termination + `passthrough` / `client-tls` modes
- [ ] DNS-01 ACME + provider APIs → wildcard certs — #116, #117, #15
- [ ] PROXY protocol + true source-IP under client termination — #199, #114
- [ ] Load balancing (one domain → many backends) — #135
- [ ] Raw-TCP tunnels (databases / non-HTTP)
- [ ] Prometheus `/metrics` — #32
- [ ] Tunnel-through-TLS for egress-restricted clients — #167
- [ ] Domain ownership claims (multi-tenant) — #64
