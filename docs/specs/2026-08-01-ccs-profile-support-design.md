# CCS profile support — design

Date: 2026-08-01
Status: approved, not yet implemented

## Context

[CCS](https://docs.ccs.kaitran.ca/introduction) (Claude Code Switch) is a profile
and runtime manager that keeps several Claude accounts isolated from each other.
Each account profile gets its own instance directory under `~/.ccs/instances/<name>`,
and CCS launches Claude Code with `CLAUDE_CONFIG_DIR` pointed at it. Sessions,
credentials, settings, agents and slash commands all live inside that directory.

opcode has no notion of this. It resolves the Claude configuration directory as
`dirs::home_dir().join(".claude")` in twelve places, and `CLAUDE_CONFIG_DIR` appears
nowhere in the codebase.

The failure is not merely cosmetic. `create_command_with_env` — in both
`commands/claude.rs:242` and `claude_binary.rs:627` — filters the environment
through an allowlist (`PATH`, `HOME`, `USER`, `SHELL`, `LC_*`, `NODE_*`, `NVM_*`,
`HOMEBREW_*`, proxy variables). `CLAUDE_CONFIG_DIR` is not on it, so it is dropped
on the way to the child process. Launching opcode from a shell that has already
selected a profile therefore does **not** give you that profile: the spawned
`claude` falls back to `~/.claude`.

That allowlist is the reason a profile selector alone would fix nothing, and it is
the first thing this design changes.

The two binaries fail differently. `opcode-web` (`web_server.rs:645`) spawns with
the full inherited environment and no allowlist, so it would already pass the
variable through — but its read paths are hardcoded exactly like the desktop app's.

## Scope

In scope: CCS profiles of type `account`, which is what `ccs auth list` reports.

Out of scope, deliberately:

- **API and CLIProxy profiles** (`chutes`, `opencode`, `gemini`, `codex`, …). These
  carry `ANTHROPIC_AUTH_TOKEN` and friends. `ccs auth list --json` does not report
  them and `ccs api list` has no `--json`, so covering them means either parsing
  shell output or reading `~/.ccs/config.yaml` directly, and it means handling
  secrets inside opcode. Neither is justified by the current need.
- **Profile switching in web mode.** See "Web mode" below.
- **Migrating sessions between profiles.**

Restricting to account profiles removes the need for `ccs env <profile> --format raw`,
which was in an earlier draft of this design. For an account profile that command
returns exactly `CLAUDE_CONFIG_DIR='<instance_path>'`, and `instance_path` is already
a field of the structured `ccs auth list --json` output. One source, already JSON,
and no secret ever crosses into opcode.

## Resolution

A new module, `src-tauri/src/claude_config.rs`, owns the single answer to "which
Claude configuration directory is active". Precedence, highest first:

1. The profile selected in the UI, stored in `app_settings` under `ccs_active_profile`
2. `CLAUDE_CONFIG_DIR` from the environment
3. `~/.claude`

The UI selection wins over the environment on purpose: if you launch opcode from a
shell that already selected a profile and then pick a different one in the app, the
app must obey what you just clicked.

### What is stored

The **profile name**, never the resolved path. A stored path goes stale silently
when a profile is removed or CCS relocates its instances; a stored name fails loudly
and falls back. The name is resolved to a path at startup and on every change.

### How it is cached

A module-global `RwLock<PathBuf>` in `claude_config.rs`, initialised at startup.

The alternative — holding it in Tauri state and threading `AppHandle` through every
caller — was rejected. Several of the twelve call sites are plain helper functions
rather than commands, and `opcode-web` has no `AppHandle` at all. A global keeps the
diff proportional to the change and lets both binaries share one resolution path.

## Call sites

Of the twenty-one `.claude` path constructions in the Rust source, **twelve are
user-scoped and change. Seven are project-scoped and two locate the binary; neither
group moves.**

Getting this wrong is the way this change breaks the app, so it is the thing to look
at in review.

User-scoped — these move to the helper:

| File | Line |
|---|---|
| `main.rs` | 130 |
| `commands/usage.rs` | 295, 455, 628, 653 |
| `commands/slash_commands.rs` | 285, 365 |
| `commands/claude.rs` | 141 (`get_claude_dir`) |
| `commands/agents.rs` | 173, 1371, 1463, 1940 |

Project-scoped — `<project>/.claude`, unchanged:

| File | Line | What |
|---|---|---|
| `commands/claude.rs` | 2074, 2078 | project and local settings, read path |
| `commands/claude.rs` | 2124, 2131 | project and local settings, write path |
| `commands/slash_commands.rs` | 260, 358 | project commands |
| `commands/agents.rs` | 698 | project agents |

Both hook-settings functions also have a `"user"` arm — `commands/claude.rs:2069` and
`:2119` — which reaches user scope through `get_claude_dir()`. Changing that one
helper covers both.

Binary discovery — `claude_binary.rs:370` and `:443` — also stays as it is:

| File | Line | What |
|---|---|---|
| `claude_binary.rs` | 370, 443 | `~/.claude/local/claude`, the local-installer path |

These build a path to the **executable**, not to configuration. The configuration
directory moving does not move the binary: no CCS instance directory contains a
`local/claude`, and the binary on this machine lives at `/opt/homebrew/bin/claude`.
Pointing discovery at the active profile's directory would search somewhere the
binary is never installed, and would break discovery for anyone who does use the
`~/.claude/local` installer. It is listed here because it is the one site that looks
like it was missed rather than decided.

Two further matches are neither: `commands/claude.rs:1380` compares a filename
against the literal `".claude"` in a directory listing filter, and
`commands/mcp.rs:472-484` reads Claude *Desktop*'s `claude_desktop_config.json` under
`Library/Application Support/Claude` — a different application, and easy to misread
as user-scoped because it is home-based and named "Claude".

Checkpoints need no change. `CheckpointPaths::new` already takes `claude_dir` as a
parameter (`checkpoint/mod.rs:222`) and inherits whatever the caller resolved.

## Spawning

`CLAUDE_CONFIG_DIR` is **set explicitly** to the active directory rather than merely
inherited — inheriting alone would leave the UI selection with no effect, since a
profile picked in the UI is never in the environment to begin with.

There are **three** independent copies of `create_command_with_env`, not one:
`commands/claude.rs:234` (the session flow), `commands/agents.rs:1646` (agent runs)
and `claude_binary.rs:621` (version probing, and `commands/mcp.rs:13` which delegates
to it). All three need the change. The last one matters more than "version probing"
suggests, because every `claude mcp` invocation **writes** to the configuration
directory.

The copies were hand-written and have already drifted: only `claude_binary.rs` lets
`HTTP_PROXY`/`HTTPS_PROXY`/`NO_PROXY`/`ALL_PROXY` through. Patching one and missing
another is the failure mode with precedent in this file set.

`web_server.rs:645/749/832` need no change: they call no `.env()` method at all and
inherit the parent environment wholesale.

While editing: `commands/claude.rs:256` and `claude_binary.rs:647` log every inherited
variable as `key=value` at debug level. The `claude_binary.rs` one admits the proxy
variables, whose values routinely carry credentials as `user:pass@host`, so it is a
live leak rather than a latent one. Both are reduced to logging the name only.

## CCS discovery

`src-tauri/src/commands/ccs.rs` shells out to `ccs auth list --json` and parses the
result. It lives under `commands/` rather than at the crate root because it also holds
the four Tauri commands; `claude_config` stays at the root because it is core
resolution that the web binary needs without any command surface.

```json
{ "version": "8.8.1",
  "profiles": [ { "name": "epoch", "type": "account", "is_default": true,
                  "instance_path": "/Users/…/.ccs/instances/epoch",
                  "last_used": "2026-08-01T20:05:17.685Z" } ] }
```

Only `name`, `type`, `is_default`, `instance_path` and `last_used` are read. Unknown
fields are ignored so a future CCS release does not break parsing. Entries whose
`type` is not `account`, or whose `instance_path` is missing or empty, are skipped.

Parsing is a pure function over a `&str`, separate from the shell-out, so it can be
tested without CCS installed.

### When CCS is absent or broken

`ccs` missing from `PATH`, a non-zero exit, or unparseable output all resolve to
"unavailable": a logged warning, no error dialog, the selector not rendered, and
behaviour identical to today.

If a stored profile name is not in the returned list, resolution falls back to the
default and the stored name is **kept**, rendered in the list as disabled and marked
unavailable. Clearing it would destroy a deliberate choice over what may be a
temporary `PATH` problem; keeping it means the selection returns when CCS does.

## Tauri commands

- `ccs_is_available() -> bool`
- `ccs_list_profiles() -> Vec<CcsProfile>`
- `ccs_get_active_profile() -> Option<String>`
- `ccs_set_active_profile(name: Option<String>)` — `None` means the default `~/.claude`

## UI

`src/components/CcsProfileSelector.tsx`, a Popover in the Topbar beside the Claude
version indicator, following the existing `ClaudeVersionSelector` pattern. It renders
only when `ccs_is_available()` is true and only in desktop mode; it does not touch
`apiAdapter.ts`.

Switching a profile re-scopes every read path — sessions, usage, agents, slash
commands, checkpoints — and forces a refresh of those views. Partial re-scoping is
worse than no selector at all, because a screen showing one profile's sessions and
another's costs looks like it worked.

### Switching while a session runs

The selector is disabled, with a tooltip saying why, whenever
`registry.get_running_claude_sessions()` reports a live session.

The alternative is to allow it and let already-spawned processes keep the environment
they were given. That produces a window listing one profile's sessions while another
profile's session streams into it. Refusing is easier to understand than explaining
the mixed state afterwards.

## Web mode

`opcode-web` resolves the configuration directory from `CLAUDE_CONFIG_DIR` or
`~/.claude`, and nothing else: no database, no CCS discovery, no selector.

Letting a remote client choose a profile is letting it choose which credentials to
spend. Under the threat model in ADR-0002 the web surface is treated as hostile, so
identity is fixed at launch by whoever started the server. This gets recorded in
ADR-0004.

## Testing

Rust unit tests in `mod tests` blocks, matching the existing convention:

`ccs.rs`
- parses an account fixture into profiles carrying the right `instance_path`
- skips entries with a missing or empty `instance_path`
- skips entries whose `type` is not `account`
- ignores unknown fields
- returns an error on malformed JSON

`claude_config.rs`
- selection beats environment beats default
- a selected profile whose directory no longer exists falls back to the default
- an absent selection with `CLAUDE_CONFIG_DIR` set resolves to that directory

The shell-out itself is untested — `ccs` does not exist on CI runners, and the
uncovered part is one `Command::new`.

The existing 41 tests must still pass.

## Known limitation this introduces

Resuming a session already works and keeps working: `get_project_sessions`
(`commands/claude.rs:476`) resolves through `get_claude_dir()`, so it is one of the
twelve sites the helper replaces and follows the active profile for free.

What this change makes harder is *finding* a session. The session namespace is now
partitioned per profile as well as per project, so "which profile was that
conversation in?" becomes a question the app cannot answer from inside itself — the
only way into the session list is picking a project first.

I am not fixing that here, and it is not technical debt: per-profile scoping is the
correct design, and a cross-cutting session finder is a feature that never existed.
It is tracked as [#5](https://github.com/epoch-chrono/opcode/issues/5), which also
records why such a finder may list across profiles but must never resume across them.

## Rollback

Reverting the PR restores previous behaviour completely. The only persisted state is
one new `app_settings` row (`ccs_active_profile`); deleting that row returns the app
to `~/.claude`. No file is moved, and no existing session data is rewritten.

## ADR

ADR-0004 records this: it diverges from upstream, and it fixes the web surface's
identity at launch for a security reason that a future reader must not undo casually.
