# Security Policy

## Reporting a vulnerability

Report privately through [GitHub Security Advisories](https://github.com/epoch-chrono/opcode/security/advisories/new).
Please do not open a public issue for a security problem.

Include what you need to demonstrate the issue: affected version or commit,
platform, reproduction steps, and the impact you believe it has. A working proof
of concept helps but is not required.

Expect an acknowledgement within a few days. This is a fork maintained on a
best-effort basis, not a funded project with an on-call rotation — if a report
affects upstream as well, it is worth sending there too.

## Scope

This repository is a fork of [winfunc/opcode](https://github.com/winfunc/opcode).
Issues inherited from upstream are in scope here to the extent that this fork
ships them, but the durable fix usually belongs upstream.

The parts of this codebase that warrant the most scrutiny:

- **Web-server mode (`opcode-web`)** — a local HTTP/WebSocket server that can
  drive Claude Code. Its security model is documented in
  [ADR-0002](docs/adr/0002-web-server-security-model.md); the short version is
  that an access token and a same-origin check stand between a reachable port
  and code execution.
- **Process execution** — the desktop app and web mode both spawn the `claude`
  binary with user-supplied arguments and working directories.
- **Tauri IPC surface** — commands exposed to the frontend in `src-tauri/src/commands/`.

## What is not a vulnerability

- Running `opcode-web --host 0.0.0.0` and reaching it from another machine. That
  is the documented purpose of the flag, and it warns on startup.
- Running with `--dangerously-skip-permissions` and observing that Claude then
  runs tools unattended. That is what the flag does, and it is opt-in.

In both cases the access token is the control. Losing the token is the
vulnerability; the flags are not.

## Supported versions

The `main` branch. This fork does not backport fixes to tagged releases.
