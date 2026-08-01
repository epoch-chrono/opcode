# ADR-0002 — Web-server mode: token, same-origin, loopback by default

## Status

Accepted

## Context

`opcode-web` exposed `/ws/claude` with no authentication, no `Origin` check and
`CorsLayer::allow_origin(Any)`, bound to `0.0.0.0` regardless of the `--host`
flag (which was parsed and then discarded). The WebSocket handler takes `prompt`
and `project_path` from the client and runs
`claude -p <prompt> --dangerously-skip-permissions` in that directory.

That is arbitrary code execution as the user running the server, reachable two
ways:

1. Anyone who could reach the port on the network.
2. Any web page the user happened to have open. CORS does not apply to WebSocket
   upgrades, and nothing validated `Origin`, so a page on any origin could open
   the socket and drive Claude — the classic cross-site WebSocket hijacking
   shape. Being on the network was not required.

The read-only endpoints (`/api/projects`, `/api/settings/claude`,
`/api/settings/system-prompt`, `/api/mcp/servers`) were equally open, leaking
project paths, Claude configuration and configured MCP servers.

The feature itself is worth keeping: driving a session from a phone is the
reason web mode exists. The problem was that every default chose reach over
safety.

## Decision

Every default is restrictive; each relaxation is an explicit flag.

1. **Access token on every route** — API, static assets, frontend and the
   WebSocket. Accepted as `Authorization: Bearer`, an `opcode_token` cookie, or
   a one-shot `?token=` query that the server trades for an
   `HttpOnly; SameSite=Strict` cookie, so the secret stops travelling in URLs,
   `Referer` headers and browser history. Generated at startup (256 bits from
   `uuid` v4 over `getrandom`) and printed as a ready-to-open URL; overridable
   with `--token` / `OPCODE_WEB_TOKEN`. Compared in constant time.

2. **Same-origin enforcement** — a request whose `Origin` does not match its
   `Host` is rejected with 403. This is what closes the WebSocket hijacking
   path, since CORS never covered it. Requests with no `Origin` are not
   browser-initiated and are left to token authentication.

3. **No CORS layer at all** — the frontend is served from this same origin, so a
   permissive policy bought nothing and widened the surface.

4. **Loopback by default** — `127.0.0.1`. `--host 0.0.0.0` now actually takes
   effect and warns on startup.

5. **Permission prompts stay on** — `--dangerously-skip-permissions` is opt-in
   via flag or `OPCODE_WEB_DANGEROUSLY_SKIP_PERMISSIONS`, and warns when
   enabled.

## Consequences

- Web mode requires the token URL printed at startup. There is no anonymous
  access, including to static assets.
- The frontend needed no change: it already talks to this same origin, so the
  cookie rides along on both `fetch` and the WebSocket.
- Reverse proxies must preserve `Host` and `Origin`. A proxy that rewrites
  `Host` without rewriting `Origin` will see its requests rejected — correctly,
  since the server cannot tell that case apart from a hijack attempt.
- This diverges from upstream. A future merge from `winfunc/opcode` will
  conflict around `web_server.rs`; this ADR is the reason to keep our side.
- The token is now the whole control. Treat `--host 0.0.0.0` as publishing a
  shell, and prefer a tunnel with its own authentication over exposing the port.
