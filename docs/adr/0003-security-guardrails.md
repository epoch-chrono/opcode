# ADR-0003 — Security guardrails: pre-commit, two CI layers, documented exceptions

## Status

Accepted

## Context

A security review of this fork found an unauthenticated RCE in web mode
(see [ADR-0002](0002-web-server-security-model.md)) and 48 dependency
advisories across the two trees — one critical, several high. None of it was
caught by CI, because the repository had no SAST, no secret scanning and no
dependency scanning at all. The existing workflows only built and tested.

The dependency finding is the instructive one. `npm audit` reported the npm tree
clean while `bun.lock` — the lockfile CI actually installs from — still resolved
vulnerable versions. A gate that reads only one of the two lockfiles is a gate
that reports success while the build ships the vulnerability.

## Decision

Three layers, deliberately redundant.

1. **`pre-commit`, locally** — gitleaks, Semgrep, general hygiene, `actionlint`
   and `cargo fmt --check`. Runs on staged files, so it stays fast. Catches the
   secret before it exists in history, which is the only point at which the fix
   is still "delete the line" rather than "rotate the credential".

2. **`security.yml`, blocking** — Semgrep (reported), gitleaks (blocking) and
   osv-scanner over every lockfile (blocking). Both `Cargo.lock` and the npm
   lockfiles are scanned, because the miss above was a single-ecosystem check.

3. **`quality-gates.yml`, advisory** — the same scanners with
   `continue-on-error`, plus an OSV report that deliberately ignores
   `osv-scanner.toml` so accepted advisories stay visible rather than
   disappearing.

Accepted findings are documented, never silenced: dependency advisories in
`osv-scanner.toml`, each with a reason and an `ignoreUntil` date; gitleaks
findings in `.gitleaks.toml` under `[allowlist].regexes`, as the exact string
and never a `paths` clause, because a path allowlist blinds the scanner to a
whole directory. An exception without an expiry is a silent permanent downgrade
of the gate.

Tool versions are pinned in `mise.toml` and GitHub Actions are pinned by commit
SHA, so what runs in CI is what was reviewed.

A blocking gate has to be able to fail, and that is not free in Actions: `run:`
blocks are `bash -e` without `pipefail`, so `scanner | tee log` reports tee's
exit status and passes unconditionally. Every blocking step sets
`set -o pipefail` explicitly. Likewise, `osv-scanner` resolves
`osv-scanner.toml` relative to each lockfile's own directory, so the scan passes
`--config osv-scanner.toml` — without it the root config never reaches
`src-tauri/Cargo.lock`. When adding a gate, prove it fails on a known-bad input
before trusting it green.

## Consequences

- A PR that introduces a secret, or a dependency with a known advisory that has
  a fix available, does not merge.
- The GTK3/unic layer that Tauri v2 pulls in transitively is unmaintained and
  cannot move. Those advisories are accepted in `osv-scanner.toml` with a
  2027-02-01 review date rather than left to fail the build forever.
- Dependabot keeps both trees moving so the gate stays passable. It does not
  understand `bun.lock`, so its PRs need a `bun install` before merge — the OSV
  job surfaces that drift instead of letting it pass.
- The advisory layer is redundant with the blocking one on purpose. When the
  blocking layer is tuned or an exception is added, the advisory layer still
  reports the full picture.
