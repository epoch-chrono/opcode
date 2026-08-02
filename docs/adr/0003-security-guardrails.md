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

## Amendment — 2026-08-02: reporting scanners publish to code scanning

The three layers above are unchanged. What changed is where the *reporting*
scanners put their output.

Semgrep and Trivy wrote JSON to a build artifact, which is a report nobody
reads. Both now emit SARIF and upload it to GitHub code scanning, where findings
are annotated on the diff. Neither blocks, and neither is a required status
check — the blocking set is still gitleaks and osv-scanner.

This has a placement consequence worth stating, because it is not obvious from
either file: **a scanner that feeds code scanning has to run on the default
branch, not only on pull requests.** GitHub's `required_code_scanning` ruleset
rule wants results for the commit *and* for the reference being updated, so a
producer confined to `pull_request` can never satisfy it. That is why Trivy
moved out of `quality-gates.yml` — advisory as it is — into `security.yml`,
which already runs on push to main. Each upload carries a distinct `category`;
without one the second upload replaces the first.

The layer-1/2 rule about gates failing extends to these: findings are advisory,
but a missing report is not. Both scan steps parse their own SARIF before
uploading, because an unwritten report uploads as zero findings and reads as a
clean scan — the same defect as a gate that cannot go red, arriving by a
different route.

Enabling the ruleset rule itself is a separate step, and it must come after
these uploads have run on main at least once. Before this change the repository
had no code-scanning analyses whatsoever, so turning the rule on would have
blocked every pull request with no way to clear it.
