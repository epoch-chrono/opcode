# Welcome Contributors

We welcome contributions to enhance opcode's capabilities and improve its performance. To report bugs, create a [GitHub issue](https://github.com/epoch-chrono/opcode/issues). For a security vulnerability, use the private channel in [SECURITY.md](SECURITY.md) instead — not an issue.

> Before contributing, read through the existing issues and pull requests to see if someone else is already working on something similar. That way you can avoid duplicating efforts.

## Setup

```bash
mise install          # pre-commit, gitleaks, semgrep, actionlint
pre-commit install    # git hook — gitleaks and Semgrep run before every commit
bun install
bun run check         # tsc --noEmit && cargo check
```

## Flow

1. Branch from `main`, named by type: `feat/…`, `fix/…`, `docs/…`, `chore/…`, `sec/…`.
2. Make the change. Run `bun run check`, `cargo test --manifest-path src-tauri/Cargo.toml` and `pre-commit run --all-files`.
3. Commit with [Conventional Commits](https://www.conventionalcommits.org/) in lowercase, matching the existing history: `fix(web): …`, `chore(deps): …`. The body explains *why*.
4. Open the PR against `main` following the template: context → what changed → validation → out of scope.
5. **A structural change needs an ADR** in `docs/adr/` in the same PR. That means anything that changes a default, diverges from upstream, or constrains future work. This is a fork — the ADR is what tells the next person merging upstream which side to keep.

## Guardrails

- Never `--no-verify`. If gitleaks or Semgrep fires, stop and sanitise: a secret that reaches history gets rotated, not deleted.
- A test fixture that needs a fake secret goes in `.gitleaks.toml` under `[allowlist].regexes`, as the exact string, never with a `paths` clause.
- A dependency advisory with a fix available gets the fix. Only genuinely unfixable ones go in `osv-scanner.toml`, with a reason and an expiry.
- Never interpolate `${{ }}` into a workflow `run:` block — pass values through `env:`.

See [`CLAUDE.md`](CLAUDE.md) for the full repository conventions.

## Pull Request Guidelines

When submitting a pull request, please follow these guidelines:

1. **Title**: Conventional Commits, lowercase, optionally scoped:
   - `feat:` for new features
   - `fix:` for bug fixes
   - `docs:` for documentation changes
   - `refactor:` for code refactoring
   - `perf:` for performance improvements
   - `chore:` for everything else

   For example:
   - `feat(agents): add custom agent timeout configuration`
   - `fix(web): resolve session list scrolling issue`

2. **Description**: Provide a clear and detailed description of your changes in the pull request. Explain the problem you are solving, the approach you took, and any potential side effects or limitations of your changes.

3. **Documentation**: Update the relevant documentation to reflect your changes. This includes the README file, code comments, and any other relevant documentation.

4. **Dependencies**: If your changes require new dependencies, ensure that they are properly documented and added to the `package.json` or `Cargo.toml` files.

5. If the pull request does not meet the above guidelines, it may be closed without merging.

**Note**: Please ensure that you have the latest version of the code before creating a pull request. If you have an existing fork, just sync your fork with the latest version of the opcode repository.

## Coding Standards

### Frontend (React/TypeScript)
- Use TypeScript for all new code
- Follow functional components with hooks
- Use Tailwind CSS for styling
- Add JSDoc comments for exported functions and components

### Backend (Rust)
- Follow Rust standard conventions
- Use `cargo fmt` for formatting
- Use `cargo clippy` for linting
- Handle all `Result` types explicitly
- Add comprehensive documentation with `///` comments

### Security Requirements
- Validate all inputs from the frontend
- Use prepared statements for database operations
- Never log sensitive data (tokens, passwords, etc.)
- Use secure defaults for all configurations

## Testing
- Add tests for new functionality
- Ensure all existing tests pass
- Run `cargo test` for Rust code
- Test the application manually before submitting

Please adhere to the coding conventions, maintain clear documentation, and provide thorough testing for your contributions.
