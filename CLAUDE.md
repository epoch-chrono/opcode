# opcode

GUI app and toolkit for Claude Code. Tauri 2 (Rust) + React 18 + TypeScript,
built with Bun and Vite. This is a fork of
[winfunc/opcode](https://github.com/winfunc/opcode) maintained by epoch-chrono.

> **Fork discipline: divergences from upstream get an ADR.** When a change here
> departs from upstream behaviour, write it down in `docs/adr/` in the same PR.
> The next person merging upstream sees a conflict; the ADR is what tells them
> which side to keep.

## Commands

```bash
mise install                    # guardrail tooling: pre-commit, gitleaks, semgrep, actionlint
pre-commit install              # activate the local hooks
pre-commit run --all-files      # run every hook manually, before opening a PR

bun install                     # frontend deps (bun.lock is the lockfile CI uses)
bun run build                   # tsc + vite build
bun run check                   # tsc --noEmit && cargo check
just run                        # build and run the desktop app
just web                        # web server, loopback only
just web-lan                    # web server on the network, for phone access
```

Rust lives in `src-tauri/`. `cargo test --bin opcode-web` covers the web-server
security helpers.

## Structure

- **`src/`** — React frontend. `src/lib/apiAdapter.ts` is the Tauri/web-mode split.
- **`src-tauri/src/commands/`** — Tauri IPC commands, the desktop attack surface.
- **`src-tauri/src/web_server.rs`** — web mode: HTTP + WebSocket, spawns `claude`.
- **`docs/`** — TechDocs (Backstage): `index.md` + `adr/`.
- **`web_server.design.md`** — web mode design and security model.

## Security (non-negotiable)

- **No secrets in the repo.** Web mode generates its own token at startup;
  nothing needs committing for it to work. `.envrc` is gitignored and
  `.envrc.example` is the template.
- **Two dependency trees.** `Cargo.lock` and `bun.lock`/`package-lock.json`.
  `bun.lock` is what CI installs — verifying only npm is how vulnerable versions
  shipped once already. Scan both: `osv-scanner scan source --recursive .`
- **Accepted findings are documented, never silenced.** `osv-scanner.toml` and
  `.gitleaks.toml` each carry a reason; OSV exceptions also carry an expiry.
  An exception without an expiry is a permanent downgrade of the gate. Gitleaks
  allowlist entries are the exact string, never a `paths` clause — a path
  allowlist blinds the scanner to a whole directory. Never `--no-verify`.
- **Anything touching `web_server.rs` re-reads
  [ADR-0002](docs/adr/0002-web-server-security-model.md).** Every default there
  is restrictive on purpose: loopback bind, mandatory access token, same-origin
  enforcement, permission prompts on. Do not relax one without an ADR.
- **Never interpolate `${{ }}` into a workflow `run:` block.** Pass values
  through `env:`. Expressions are substituted into the script text before the
  shell runs.
- **Gitleaks and Semgrep in pre-commit are the last line, not the first.** If
  one fires, stop and sanitise — a secret that reaches history gets rotated, not
  deleted.

## Conventions

- **Commits** in English, Conventional Commits (`fix(web):`, `chore(deps):`),
  matching the existing history. The body explains *why*, not *what*.
- **Merge** through the GitHub UI with human review — never via API/`gh`.
- **First person singular** in commits, PRs and documentation.
- **Never** mention AI tooling in commits, PRs or any artifact.
- Code and docs in English; this is a public fork of an English project.
