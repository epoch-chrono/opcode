# Changelog

Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/);
versioning follows [SemVer](https://semver.org/).

This changelog covers the epoch-chrono fork. Upstream history lives in
[winfunc/opcode](https://github.com/winfunc/opcode).

## [Unreleased]

### Security

- Web-server mode required no authentication: `/ws/claude` had no token, no
  `Origin` check and `CorsLayer::allow_origin(Any)`, bound to every interface
  regardless of `--host`, and ran `claude -p <prompt>
  --dangerously-skip-permissions` with a client-supplied working directory. That
  is unauthenticated remote code execution, reachable both from the network and
  from any web page the user had open (CORS does not cover WebSocket upgrades).
  Every route now requires an access token, cross-origin requests are rejected,
  the bind defaults to loopback, and `--dangerously-skip-permissions` is opt-in.
  See [ADR-0002](docs/adr/0002-web-server-security-model.md).
- `release.yml` interpolated `${{ inputs.version }}` directly into a shell
  script. Values now reach it through `env:`.
- Cleared 48 dependency advisories across both trees — one critical (node-tar
  arbitrary file write), several high (openssl, rustls-webpki, quinn-proto,
  vite, rollup, postcss). `bun.lock`, the lockfile CI installs from, had been
  verified only through `npm audit` and still carried vulnerable versions.

- `apply_proxy_settings` wrote proxy URLs to the log at `info` level, including a
  loop over every environment variable whose name contains `PROXY`. A proxy URL
  carries its credentials in the authority component, so the password reached the
  log file whenever settings were applied. Values are now redacted to
  `scheme://***@host:port`. Inherited from upstream, which still has it.
- `claude.yml` fired on issues and comments containing `@claude` and used
  `secrets.ANTHROPIC_API_KEY`. The issue tracker is public, so any outsider could
  start a run; it cost nothing only because this repository has no Actions
  secrets. Reduced to a `workflow_dispatch` stub, as `claude-code-review.yml`
  already was.

### Added

- **CCS profile support.** The active Claude configuration directory is resolved
  once — UI selection beats `CLAUDE_CONFIG_DIR` beats `~/.claude` — and a selector
  in the titlebar switches between the account profiles `ccs auth list` reports.
  Sessions, usage, agents, slash commands and checkpoints all follow the selection.
  See [ADR-0004](docs/adr/0004-ccs-profile-support.md).
- The model picker offers Haiku, Sonnet, Opus and Fable, plus a free-text field for
  any other id `claude --model` accepts. These are aliases, not pinned IDs, so the
  labels cannot go stale the way the previous "Claude 4 Sonnet" did — it ran
  Sonnet 5.
- Security guardrails: `pre-commit` hooks, a blocking `security.yml` (gitleaks +
  osv-scanner over both lockfiles) and an advisory `quality-gates.yml`.
  See [ADR-0003](docs/adr/0003-security-guardrails.md).
- Repository scaffolding: `CLAUDE.md`, `SECURITY.md`, `CODEOWNERS`, PR template,
  TechDocs (`mkdocs.yml` + `docs/adr/`), `mise.toml`, `.envrc.example` and
  Dependabot.
- `just web-lan` for the network-exposed web server, now that `just web` is
  loopback only.

### Changed

- `action-gh-release` moved from the deprecated v1 to v3.0.2, pinned by SHA.
- All six existing workflows declare `permissions`; `release.yml` scopes
  `contents: write` to the job that needs it.

### Fixed

- Every pull request build was red. `cargo check` failed on a Tauri major/minor
  mismatch between the Rust crates and the npm packages; `pr-check.yml` never
  installed the GTK/WebKit apt packages, so it died on `glib-2.0 not found`; and
  `build-test.yml` targeted `ubuntu-24.04-arm64`, a runner that does not exist, so
  the job sat queued until the whole run timed out and took its logs with it.
- `bun run check` could not work from a clean checkout: `tauri.conf.json` points
  `frontendDist` at `../dist`, which does not exist until the frontend is built.
  The script now builds first.
- The profile selector shipped in an unmounted component. `Topbar.tsx` is
  commented out in `App.tsx` — navigation moved to `CustomTitlebar.tsx` — so the
  feature compiled, shipped, and was tree-shaken out of the bundle, leaving a
  build indistinguishable from one without it.

### Removed

- The demo video embedded in the README. The recording was uploaded to the
  upstream repository and served from GitHub's CDN, so this fork was showing a
  demo it does not own and cannot replace.
- `bun.lockb` — pre-1.2 binary lockfile, stale since `bun.lock` was added.
- `@types/sharp` — deprecated stub, unused, and the last thing pulling a
  vulnerable `sharp` 0.34 into the bun tree.
