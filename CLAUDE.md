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
bun run build                   # tsc && vite build → dist/
bun run check                   # bun run build, then cargo check
just run                        # build and run the desktop app
just web                        # web server, loopback only
just web-lan                    # web server on the network, for phone access
```

**`cargo check` and `cargo build` need `dist/` to exist.** `tauri.conf.json` points
`frontendDist` at `../dist`, and `web_server.rs` pulls `dist/index.html` in through
`include_str!`. On a clean checkout the Rust side cannot compile until the frontend
has been built once — that is why `bun run check` builds first rather than running
`tsc --noEmit` alone.

### Tests

```bash
cargo test --manifest-path src-tauri/Cargo.toml           # all 41 tests, every target
cargo test --manifest-path src-tauri/Cargo.toml -- web_server::tests   # one module
cargo test --manifest-path src-tauri/Cargo.toml -- cross_origin_requests_are_rejected  # one test
```

Tests live in three `mod tests` blocks: `web_server.rs` (the access-token and
same-origin helpers), `commands/claude.rs` (session path resolution) and
`checkpoint/state.rs`. There is no frontend test runner.

## Architecture

**One crate, two binaries.** `src-tauri/Cargo.toml` builds `opcode`
(`src/main.rs`, the Tauri desktop app) and `opcode-web` (`src/web_main.rs` +
`web_server.rs`, an Axum HTTP/WebSocket server for driving a session from a
phone). They share `opcode_lib` but are separate deployment surfaces with
different threat models — do not assume a change to one applies to the other.

**Two paths from frontend to backend, and they must not be conflated:**

- `src/lib/api.ts` — Tauri IPC. A single ~1900-line object with ~150 async
  methods; every desktop call to Rust funnels through it.
- `src/lib/apiAdapter.ts` — web mode. Same-origin `fetch` plus a WebSocket to
  `/ws/claude`. `detectEnvironment()` picks between the two at runtime.

**The request path worth tracing first**, because it crosses nearly every layer:
`App.tsx` → `ClaudeCodeSession.tsx` → `api.ts` (or `apiAdapter.ts`) →
`src-tauri/src/commands/claude.rs` → a spawned `claude` process →
JSONL streamed back → `StreamMessage.tsx` → `ToolWidgets.tsx`.

Subsystems that stand alone: `src-tauri/src/checkpoint/` (session timeline and
file snapshots), `src-tauri/src/process/registry.rs` (tracks spawned processes),
`src/lib/analytics/` (PostHog telemetry with its own consent manager),
`src/stores/` (Zustand).

### Parallel implementations — check which one is live before editing

Several components exist twice. Editing the wrong copy is silent and wasteful:

- **`Topbar.tsx` is not mounted at all.** `App.tsx:390` has its render commented out —
  navigation moved to `CustomTitlebar.tsx`, which is what `App.tsx:381` actually
  renders. Anything added to `Topbar` compiles, ships, and never appears; Vite even
  tree-shakes it out of the bundle, so the built app looks untouched. Put chrome in
  `CustomTitlebar.tsx`. Verify with `rg -n 'Topbar' src/App.tsx` before editing.
- `src/App.tsx` (monolith) vs `src/components/App.cleaned.tsx` (tab-delegating variant)
- `UsageDashboard.tsx` (adds caching/memoisation) vs `UsageDashboard.original.tsx`
- `ClaudeCodeSession.tsx` vs `ClaudeCodeSession.refactored.tsx`
- `FilePicker.tsx` vs `FilePicker.optimized.tsx`, `SessionList.tsx` vs `SessionList.optimized.tsx`
- `ToolWidgets.tsx` bundles 24 widgets; three of them (`TodoWidget`, `LSWidget`,
  `LSResultWidget`) also exist standalone under `src/components/widgets/`.
  `ToolWidgets.new.tsx` is a 3-line stub re-exporting the new directory — a
  half-finished extraction.

## Security (non-negotiable)

- **No secrets in the repo.** Web mode generates its own token at startup;
  nothing needs committing for it to work. `.envrc` is gitignored and
  `.envrc.example` is the template.
- **Two dependency trees.** `Cargo.lock` and `bun.lock`/`package-lock.json`.
  `bun.lock` is what CI installs — verifying only npm is how vulnerable versions
  shipped once already. Scan both:
  `osv-scanner scan source --recursive --config osv-scanner.toml .`
  The `--config` flag is required, not cosmetic: osv-scanner resolves the config
  relative to each lockfile's own directory, so the root file never reaches
  `src-tauri/Cargo.lock` without it.
- **A blocking CI gate must be able to fail.** Workflow `run:` blocks are
  `bash -e` without `pipefail`, so `scanner | tee log` returns tee's status and
  passes unconditionally. Every blocking step sets `set -o pipefail`. Prove a new
  gate goes red on a known-bad input before trusting it green.
- **Accepted findings are documented, never silenced.** `osv-scanner.toml` and
  `.gitleaks.toml` each carry a reason; OSV exceptions also carry an expiry.
  An exception without an expiry is a permanent downgrade of the gate. Gitleaks
  allowlist entries are the exact string, never a `paths` clause — a path
  allowlist blinds the scanner to a whole directory. Never `--no-verify`.
- **Anything touching `web_server.rs` re-reads
  [ADR-0002](docs/adr/0002-web-server-security-model.md).** Every default there
  is restrictive on purpose: loopback bind, mandatory access token, same-origin
  enforcement, permission prompts on. Do not relax one without an ADR.
- **The active Claude configuration directory comes from
  `claude_config::active_dir()`, never from `home_dir().join(".claude")`.**
  Project-scoped `<project>/.claude` paths are a different thing and stay as they
  are, and `claude_binary.rs` keeps looking for the binary under `~/.claude/local`.
  There are **three** copies of `create_command_with_env` — `commands/claude.rs`,
  `commands/agents.rs`, `claude_binary.rs` — each with its own allowlist that drops
  `CLAUDE_CONFIG_DIR`, so all three set it explicitly. They have drifted before:
  only `claude_binary.rs` passes the proxy variables. Patch one, patch all three.
  See [ADR-0004](docs/adr/0004-ccs-profile-support.md). The web binary resolves from
  the environment only and must never gain a profile selector.
- **Never interpolate `${{ }}` into a workflow `run:` block.** Pass values
  through `env:`. Expressions are substituted into the script text before the
  shell runs.
- **Gitleaks and Semgrep in pre-commit are the last line, not the first.** If
  one fires, stop and sanitise — a secret that reaches history gets rotated, not
  deleted.

## CI

`security.yml` blocks (gitleaks + osv-scanner) and also carries two jobs that
report rather than block — Semgrep and Trivy, both uploading SARIF to code
scanning. **Anything producing code-scanning results belongs in `security.yml`,
not `quality-gates.yml`**: the latter runs on pull requests only, and a ruleset
rule requiring code scanning results wants them for the commit *and* the branch
being updated, so a producer that never runs on main can never satisfy it. Each
upload needs a distinct `category`, or the second replaces the first and only
one tool's findings survive. `quality-gates.yml` mirrors the blocking jobs
advisory-only and adds `cargo fmt`/`clippy`/`test`. `pr-check.yml` and
`build-test.yml` build on every PR — both install the Tauri GTK/WebKit apt
packages first, without which `cargo check` dies on `glib-2.0 not found`.

A scanner that reports must still fail when it does not run. Semgrep and Trivy
end their scan step by parsing their own SARIF: findings are advisory, an
unwritten report is not — uploading nothing registers as a clean scan, which is
the same defect as a gate that cannot go red.

Two things about reading Semgrep's SARIF, both of which have already cost a
wrong answer here:

- **Severity is not on the result.** Semgrep leaves `result.level` unset and
  puts the level on the rule, at
  `tool.driver.rules[].defaultConfiguration.level`. Code scanning resolves this;
  a script reading `result.level` directly sees `None` for every finding.
- **A local `semgrep scan` does not reproduce CI.** Running the same version
  (`1.169.0`, pinned in `mise.toml` and the workflow image) with the same
  `--config` flags against this repository yields a materially different rule
  set — 15 `rust.actix.path-traversal` errors locally that the CI run does not
  report at all, logged in or anonymous. Verify a finding against the SARIF the
  CI actually produced (`gh run download <id> --name semgrep-sarif`), not
  against a local scan.
- **`// nosemgrep` does not close the GitHub alert.** It stops the *next* scan
  from re-flagging the line and marks the SARIF result `suppressions:
  [{kind: inSource}]` — confirmed present in the uploaded SARIF — but GitHub
  still opens a code-scanning alert for it regardless. It doesn't block merges
  here (`alerts_threshold` on the ruleset is `errors`, and these are warnings),
  but it does leave a reviewed false positive sitting in the open-alerts list
  looking untriaged. Close the loop with `gh api -X PATCH
  repos/.../code-scanning/alerts/<n> -f state=dismissed -f
  dismissed_reason="false positive" -f dismissed_comment="..."` — the comment
  is where the reasoning lives, same discipline as an `osv-scanner.toml`
  exception.

`build-macos.yml` runs only on a release tag: it imports an Apple certificate,
and this fork has no Actions secrets, so it fails anywhere else.
`claude-code-review.yml` and `claude.yml` are disabled stubs — both need a paid
API key; each original definition is preserved as comments in its file. `claude.yml`
also had an open trigger surface: it fired on issues and comments containing
`@claude`, and the issue tracker is public, so any outsider could start a run. It
only ever cost nothing because the repository has no Actions secrets.

Known, deliberately unfixed: `.github/actionlint.yaml` registers the retired
`macos-13` runner so the linter passes. The Intel leg of the macOS build has no
runner to schedule on and will break on the next release.

## Known documentation inconsistencies

Do not "fix" these silently in an unrelated PR, and do not trust them as sources:

- `README.md` still carries upstream **attribution**: the Discord invite, the
  `@getAsterisk` tip, "Made with ❤️ by Asterisk", and a star-history chart plotting
  upstream's stars. Left deliberately — that is a credit question, not a factual
  one, and it needs a decision rather than an edit. The **functional** upstream
  links were wrong and are fixed: the clone URL pointed at `getAsterisk/opcode`, so
  following the build instructions gave you a different codebase, and the
  Report Bug / Request Feature links pointed at a tracker whose last merged pull
  request was October 2025.
- `web_server.design.md` contradicts itself: a current "Security Model" section
  alongside a stale "Security Notes" section claiming CORS allows all origins and
  `--dangerously-skip-permissions` is always on. ADR-0002 is the authority.
- The PostHog `phc_` key in `src/lib/analytics/index.ts` came from upstream, so
  this fork sends telemetry to a project it does not control. It is a public
  ingest key, not a leak — allowlisted in `.gitleaks.toml` with that reasoning.

## Conventions

- **Commits** in English, Conventional Commits (`fix(web):`, `chore(deps):`),
  matching the existing history. The body explains *why*, not *what*.
- **Merge** through the GitHub UI with human review — never via API/`gh`.
- **First person singular** in commits, PRs and documentation.
- **Never** mention AI tooling in commits, PRs or any artifact.
- Code and docs in English; this is a public fork of an English project.
