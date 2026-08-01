<!--
PR format: first person singular, technical and direct.
Context/problem -> what changed -> validation -> what is out of scope.
Delete the sections that do not apply.
-->

## Context

<!-- The problem or need behind this PR. -->

## What changed

<!-- Objective bullets. -->
-

## Validation

<!-- How I tested it: commands, output, tests, smoke run. Evidence, not claims. -->
- `bun run check` →
- `cargo test --manifest-path src-tauri/Cargo.toml` →
- `pre-commit run --all-files` →

## Out of scope

<!-- What deliberately does NOT go in this PR, and why. -->

## ADR

<!--
Link the ADR if this changes a default, diverges from upstream, or constrains
future work. A structural change without an ADR is a conflict waiting to happen
on the next upstream merge.
-->

## Security

<!--
Delete if untouched. Otherwise: does this change the web-mode surface, the Tauri
IPC surface, or how the `claude` binary is spawned? Does it relax a guardrail
(osv-scanner.toml, .gitleaks.toml, a CI gate)? Say so explicitly.
-->
