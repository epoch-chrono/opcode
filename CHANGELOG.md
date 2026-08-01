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

### Added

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

### Removed

- `bun.lockb` — pre-1.2 binary lockfile, stale since `bun.lock` was added.
- `@types/sharp` — deprecated stub, unused, and the last thing pulling a
  vulnerable `sharp` 0.34 into the bun tree.
