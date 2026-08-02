# Changelog

Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/);
versioning follows [SemVer](https://semver.org/).

This changelog covers the epoch-chrono fork. Upstream history lives in
[winfunc/opcode](https://github.com/winfunc/opcode).

## [Unreleased]

### Security

- Triaged the 38 code-scanning warnings the PR #21 baseline left open. All 31
  `github-actions-mutable-action-tag` findings — every third-party action
  reference across `build-linux.yml`, `build-macos.yml`, `build-test.yml`,
  `pr-check.yml`, `quality-gates.yml` and `release.yml` still using a floating
  tag — are now pinned to a commit SHA with the tag in a trailing comment,
  matching the convention `security.yml` already used. `dtolnay/rust-toolchain`
  has no version tags at all — `stable` is a moving branch — so it is pinned to
  its current tip instead. The remaining 7 `detect-non-literal-regexp`
  findings, in `FloatingPromptInput.tsx` and `hooksManager.ts`, were reviewed
  and are not vulnerabilities: one builds a `RegExp` from a value already
  passed through a metacharacter-escaping `.replace()`, the other only checks
  a locally-authored hook pattern for syntax validity and never matches it
  against external input. Both are scoped `nosemgrep` with the reasoning
  in-line, not blanket-suppressed.

### Changed

- Semgrep and Trivy now emit SARIF and upload it to GitHub code scanning, so
  their findings are annotated on the diff instead of sitting in an artifact
  nobody downloads. Both remain advisory and neither is a required status check.
  Trivy moved from `quality-gates.yml` to `security.yml`: the former runs on
  pull requests only, and code scanning results are needed on the default branch
  too. This is what makes the branch ruleset's "require code scanning results"
  rule possible to satisfy — before it, the repository had no code-scanning
  analyses at all, so enabling that rule would have blocked every pull request
  indefinitely.
- Both scan steps now parse their own SARIF before uploading. Findings do not
  fail the job; an unwritten report does. Uploading nothing would register as a
  clean scan.
- The Semgrep step summary read `result.level`, which Semgrep does not emit — it
  carries severity on the rule, under
  `tool.driver.rules[].defaultConfiguration.level`. Every one of the 41 findings
  was therefore labelled `?`, hiding which three were errors. The summary now
  resolves through the rule table and sorts errors first.

### Fixed

- `release.yml` passed `secrets: inherit` to both reusable build workflows.
  That hands them every secret the repository has regardless of what they
  declare: `build-linux.yml` declares none at all and was receiving the Apple
  signing material. `build-macos.yml` now receives exactly the seven secrets it
  declares under `workflow_call`, and `build-linux.yml` receives none. The
  current cost is zero because this fork has no Actions secrets — which is
  precisely why it is worth fixing before the first release tag adds them.

### Security

- Dependabot alerts and security updates were disabled — GitHub turns them off
  by default on forks, so the `dependabot.yml` committed with the guardrails had
  never opened a single pull request. Enabling them surfaced one high-severity
  advisory immediately: `dawidd6/action-download-artifact@v3`, an artifact
  poisoning vulnerability affecting everything below v6. `osv-scanner` reads
  `Cargo.lock` and `bun.lock` and does not look at workflow actions at all, so
  this class of finding was outside the reach of the existing gate.

## [0.3.0] — 2026-08-02

First version number of this fork. Upstream stopped at 0.2.1; the features below
are not in it, so continuing to report 0.2.1 would have claimed a parity that does
not exist. No release tag is cut here — see the note at the foot of this section.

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
  Sonnet 5. The same list drives the agent pickers, so creating or running an agent
  is no longer limited to two models while a session had four.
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
- `ccs` was resolved through `PATH`, which a GUI application on macOS does not
  inherit from the shell. Launched from Raycast the app received a `PATH` with no
  mise shims, so it behaved as though CCS were not installed: the selector did not
  render, and — worse — a stored profile silently fell back to `~/.claude`, so the
  app read a different account's data with no error. Absolute locations are now
  searched when `PATH` fails.
- The About panel claimed "© 2025 Asterisk. All rights reserved.", which named the
  wrong year, omitted this fork, and contradicted the AGPL-3.0 licence the project
  ships under. The upstream notice is kept, as that licence requires, with this
  fork's added alongside it.
- The NFO credits carried the version as a string literal; it now comes from
  `getVersion()` and cannot drift from the manifests.

### Removed

- The demo video embedded in the README. The recording was uploaded to the
  upstream repository and served from GitHub's CDN, so this fork was showing a
  demo it does not own and cannot replace.
- `bun.lockb` — pre-1.2 binary lockfile, stale since `bun.lock` was added.
- `@types/sharp` — deprecated stub, unused, and the last thing pulling a
  vulnerable `sharp` 0.34 into the bun tree.

### Note on tagging

The version is set in the manifests but **no `v0.3.0` release tag is cut**.
`build-macos.yml` triggers on release tags and imports an Apple signing
certificate; this repository has no Actions secrets, so the tag would start a
workflow that fails by construction. `.github/actionlint.yaml` also still
registers the retired `macos-13` runner, which the Intel leg has no host to
schedule on. Both need resolving before the first tagged release.
