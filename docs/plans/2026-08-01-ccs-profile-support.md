# CCS Profile Support Implementation Plan

> **For agentic workers:** Steps use checkbox (`- [ ]`) syntax for tracking. Implement task-by-task, running the stated command after every step.

**Goal:** Let opcode read from, and spawn `claude` against, the Claude configuration directory of a CCS account profile chosen in the app, instead of always using `~/.claude`.

**Architecture:** One module owns the answer to "which configuration directory is active" and caches it in a process-global lock; twelve user-scoped call sites ask that module instead of building `~/.claude` themselves; the spawn path sets `CLAUDE_CONFIG_DIR` explicitly rather than hoping to inherit it. A second module discovers CCS account profiles by parsing `ccs auth list --json`. The selection is persisted in the existing `app_settings` table and surfaced by a Popover in the Topbar.

**Tech Stack:** Rust (Tauri 2, rusqlite, serde), React 18 + TypeScript, Bun + Vite.

**Spec:** `docs/specs/2026-08-01-ccs-profile-support-design.md`

## Global Constraints

- Code and documentation in English. Commits in English, Conventional Commits.
- First person singular in commits, PRs and documentation.
- Never mention AI tooling in commits, PRs or any artifact.
- Never use `--no-verify`. If a pre-commit hook fires, fix the cause.
- `cargo check` and `cargo build` need `dist/` to exist. It exists now; if a clean checkout is used, run `bun run build` first.
- The existing 41 Rust tests must still pass at every commit.
- **Test counts multiply across targets.** `cargo test` builds three test binaries — `src/lib.rs` (16), `src/main.rs` (9), `src/web_main.rs` (16) — and `main.rs` is the smaller one only because it does not declare `web_server`. Both `claude_config` and `commands` are declared in all three crate roots, so **every test added to them is counted three times**. Five new tests raise the total by fifteen, not five. The "Expected" counts below already account for this; a lower number means a module declaration was missed.
- Tests use `std` only — `src-tauri/Cargo.toml` has no `[dev-dependencies]` section, and this plan does not add one.
- **Only user-scoped `.claude` paths change.** The seven project-scoped ones (`commands/claude.rs:2074,2078,2124,2131`, `commands/slash_commands.rs:260,358`, `commands/agents.rs:698`) build `<project>/.claude` and must be left exactly as they are.
- **Binary discovery does not follow the configuration directory.** `claude_binary.rs:370` and `:443` build `~/.claude/local/claude` to find the *executable*. No CCS instance directory contains a `local/claude`, so pointing these at the active profile would search where the binary is never installed and would break discovery for anyone using the `~/.claude/local` installer. Leave both alone — this is decided, not overlooked.
- **`commands/mcp.rs:472-484` is Claude Desktop, not Claude Code.** It reads `claude_desktop_config.json` under `Library/Application Support/Claude`. Home-based and named "Claude", so it reads like a missed user-scoped site. It is a different application. Leave it alone.
- `src-tauri/src/main.rs`, `src-tauri/src/web_main.rs` and `src-tauri/src/lib.rs` each declare the module list separately. A new root module must be added to **all three** or one of the two binaries fails to compile.

---

## File Structure

| File | Responsibility |
|---|---|
| `src-tauri/src/claude_config.rs` | **Create.** Resolves and caches the active configuration directory. Knows nothing about CCS. |
| `src-tauri/src/commands/ccs.rs` | **Create.** Parses `ccs auth list --json`, and the four Tauri commands that expose profiles to the UI. |
| `src-tauri/src/commands/mod.rs` | Add `pub mod ccs;` |
| `src-tauri/src/lib.rs` | Add `pub mod claude_config;` |
| `src-tauri/src/main.rs` | Add `mod claude_config;`, resolve the stored profile at startup, register the four commands |
| `src-tauri/src/web_main.rs` | Add `mod claude_config;`, initialise from the environment only |
| `src-tauri/src/commands/claude.rs` | `get_claude_dir` delegates; spawn sets `CLAUDE_CONFIG_DIR`; debug log stops printing values |
| `src-tauri/src/claude_binary.rs` | Spawn sets `CLAUDE_CONFIG_DIR`; debug log stops printing values (this allowlist admits the proxy variables) |
| `src-tauri/src/commands/usage.rs` | Four sites delegate |
| `src-tauri/src/commands/agents.rs` | Four sites delegate; **its own** spawn allowlist sets `CLAUDE_CONFIG_DIR` |
| `src-tauri/src/commands/slash_commands.rs` | Two sites delegate |
| `src/lib/api.ts` | `CcsProfile` type and four methods |
| `src/components/CcsProfileSelector.tsx` | **Create.** The Popover. |
| `src/components/Topbar.tsx` | Render the selector |
| `docs/adr/0004-ccs-profile-support.md` | **Create.** |

---

### Task 1: The `claude_config` module

**Files:**
- Create: `src-tauri/src/claude_config.rs`
- Modify: `src-tauri/src/lib.rs`, `src-tauri/src/main.rs`, `src-tauri/src/web_main.rs`

**Interfaces:**
- Consumes: nothing.
- Produces:
  - `pub fn default_dir() -> PathBuf`
  - `pub fn resolve(selected: Option<&Path>, env_dir: Option<&Path>, default: &Path) -> PathBuf`
  - `pub fn init(selected: Option<&Path>)`
  - `pub fn active_dir() -> PathBuf`

- [ ] **Step 1: Create the module with its tests, tests first**

Create `src-tauri/src/claude_config.rs`:

```rust
//! Resolves the Claude configuration directory the app reads from and spawns against.
//!
//! Claude Code honours `CLAUDE_CONFIG_DIR`; CCS uses that variable to isolate each
//! account profile under its own instance directory. This module is the single
//! place that decides which directory is active, so the twelve user-scoped call
//! sites do not each have to.

use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};

static ACTIVE_DIR: OnceLock<RwLock<PathBuf>> = OnceLock::new();

/// `~/.claude` — what Claude Code uses when nothing overrides it.
pub fn default_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".claude")
}

/// Read `CLAUDE_CONFIG_DIR` from the environment, if it is set.
fn env_dir() -> Option<PathBuf> {
    std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from)
}

/// Decide which directory wins.
///
/// Precedence: the profile selected in the UI, then `CLAUDE_CONFIG_DIR`, then
/// `~/.claude`. The selection beats the environment on purpose — if the app was
/// launched from a shell that already chose a profile and the user then picks a
/// different one in the UI, the click has to win.
///
/// An override that does not point at an existing directory is skipped rather than
/// returned. A profile can be removed behind our back, and falling back to a
/// directory that works beats propagating one that does not.
pub fn resolve(selected: Option<&Path>, env_dir: Option<&Path>, default: &Path) -> PathBuf {
    if let Some(dir) = selected {
        if dir.is_dir() {
            return dir.to_path_buf();
        }
        log::warn!(
            "Selected Claude config dir {:?} does not exist; falling back",
            dir
        );
    }
    if let Some(dir) = env_dir {
        if dir.is_dir() {
            return dir.to_path_buf();
        }
        log::warn!("CLAUDE_CONFIG_DIR {:?} does not exist; falling back", dir);
    }
    default.to_path_buf()
}

/// Set the active directory. Called at startup and whenever the profile changes.
pub fn init(selected: Option<&Path>) {
    let dir = resolve(selected, env_dir().as_deref(), &default_dir());
    log::info!("Active Claude configuration directory: {:?}", dir);
    match ACTIVE_DIR.get() {
        Some(lock) => match lock.write() {
            Ok(mut guard) => *guard = dir,
            Err(poisoned) => *poisoned.into_inner() = dir,
        },
        None => {
            let _ = ACTIVE_DIR.set(RwLock::new(dir));
        }
    }
}

/// The active Claude configuration directory.
///
/// Falls back to resolving from the environment if `init` was never called, so a
/// code path that runs before startup finishes still gets a sane answer instead of
/// panicking.
pub fn active_dir() -> PathBuf {
    let lock =
        ACTIVE_DIR.get_or_init(|| RwLock::new(resolve(None, env_dir().as_deref(), &default_dir())));
    match lock.read() {
        Ok(guard) => guard.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two directories that certainly exist, so the tests need no fixtures.
    fn existing_a() -> PathBuf {
        std::env::temp_dir()
    }
    fn existing_b() -> PathBuf {
        dirs::home_dir().expect("home directory")
    }
    fn missing() -> PathBuf {
        existing_a().join("opcode-no-such-dir-6f1d0c2e")
    }

    #[test]
    fn selection_beats_environment() {
        let default = missing();
        assert_eq!(
            resolve(Some(&existing_a()), Some(&existing_b()), &default),
            existing_a()
        );
    }

    #[test]
    fn environment_used_when_nothing_is_selected() {
        let default = missing();
        assert_eq!(resolve(None, Some(&existing_b()), &default), existing_b());
    }

    #[test]
    fn missing_selection_falls_back_to_environment() {
        let default = missing();
        assert_eq!(
            resolve(Some(&missing()), Some(&existing_b()), &default),
            existing_b()
        );
    }

    #[test]
    fn missing_environment_falls_back_to_default() {
        let default = existing_a();
        assert_eq!(resolve(None, Some(&missing()), &default), existing_a());
    }

    #[test]
    fn default_used_when_nothing_overrides() {
        let default = existing_b();
        assert_eq!(resolve(None, None, &default), existing_b());
    }
}
```

- [ ] **Step 2: Declare the module in all three crate roots**

In `src-tauri/src/lib.rs`, after `pub mod checkpoint;`:

```rust
pub mod claude_config;
```

In `src-tauri/src/main.rs`, after `mod checkpoint;`:

```rust
mod claude_config;
```

In `src-tauri/src/web_main.rs`, after `mod checkpoint;`:

```rust
mod claude_config;
```

- [ ] **Step 3: Run the new tests**

Run: `cargo test --manifest-path src-tauri/Cargo.toml -- claude_config::tests`
Expected: 5 passed in each of the three targets, 15 in total.

- [ ] **Step 4: Run the whole suite**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: **56** passed, 0 failed — 41 existing plus 5 new counted once per target. If you see 46, the module was declared in only one crate root.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/claude_config.rs src-tauri/src/lib.rs src-tauri/src/main.rs src-tauri/src/web_main.rs
git commit -m "feat: resolve the Claude configuration directory in one place

opcode built ~/.claude by hand in twelve places and never read
CLAUDE_CONFIG_DIR, so it could not see a configuration directory chosen
outside it. This adds the module that owns the decision; the call sites move
over next.

A selected directory that no longer exists is skipped rather than returned:
a profile can be removed behind our back, and falling back to a directory
that works beats propagating one that does not."
```

---

### Task 2: CCS profile discovery

**Files:**
- Create: `src-tauri/src/commands/ccs.rs`
- Modify: `src-tauri/src/commands/mod.rs`

**Interfaces:**
- Consumes: nothing from Task 1.
- Produces:
  - `pub struct CcsProfile { pub name: String, pub instance_path: String, pub is_default: bool, pub last_used: Option<String> }`
  - `pub fn parse_profiles(json: &str) -> Result<Vec<CcsProfile>, String>`
  - `pub fn is_available() -> bool`
  - `pub fn list_profiles() -> Result<Vec<CcsProfile>, String>`
  - `pub fn instance_path_for(name: &str) -> Option<PathBuf>`

- [ ] **Step 1: Create the module with its tests**

Create `src-tauri/src/commands/ccs.rs`:

```rust
//! Discovery of CCS account profiles.
//!
//! CCS keeps each account profile in its own instance directory and launches
//! Claude Code with `CLAUDE_CONFIG_DIR` pointing at it. `ccs auth list --json`
//! reports those profiles, `instance_path` and all, which is everything opcode
//! needs — no secret ever crosses this boundary.
//!
//! Only `account` profiles are supported. API and CLIProxy profiles carry
//! credentials and are not reported by this command; see ADR-0004.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;

/// A CCS account profile, reduced to the fields opcode uses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CcsProfile {
    pub name: String,
    pub instance_path: String,
    pub is_default: bool,
    pub last_used: Option<String>,
}

#[derive(Deserialize)]
struct RawProfile {
    name: Option<String>,
    #[serde(rename = "type")]
    profile_type: Option<String>,
    instance_path: Option<String>,
    #[serde(default)]
    is_default: bool,
    #[serde(default)]
    last_used: Option<String>,
}

#[derive(Deserialize)]
struct RawList {
    #[serde(default)]
    profiles: Vec<RawProfile>,
}

/// Parse the output of `ccs auth list --json`.
///
/// Split from the shell-out so it can be tested without CCS installed — CI
/// runners have no `ccs` binary.
///
/// Entries that are not account profiles, or that carry no usable instance path,
/// are skipped rather than rejected. A future CCS release may list profile types
/// this build does not understand, and one unknown entry must not blank the list.
pub fn parse_profiles(json: &str) -> Result<Vec<CcsProfile>, String> {
    let raw: RawList = serde_json::from_str(json)
        .map_err(|e| format!("Failed to parse `ccs auth list --json` output: {}", e))?;

    Ok(raw
        .profiles
        .into_iter()
        .filter_map(|p| {
            if p.profile_type.as_deref() != Some("account") {
                return None;
            }
            let name = p.name.filter(|s| !s.is_empty())?;
            let instance_path = p.instance_path.filter(|s| !s.is_empty())?;
            Some(CcsProfile {
                name,
                instance_path,
                is_default: p.is_default,
                last_used: p.last_used,
            })
        })
        .collect())
}

/// Whether a working `ccs` is on `PATH`.
pub fn is_available() -> bool {
    Command::new("ccs")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Every CCS account profile, or an error if `ccs` could not be run.
pub fn list_profiles() -> Result<Vec<CcsProfile>, String> {
    let output = Command::new("ccs")
        .args(["auth", "list", "--json"])
        .output()
        .map_err(|e| format!("Failed to run `ccs auth list --json`: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "`ccs auth list --json` exited with {}",
            output.status
        ));
    }

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("`ccs auth list --json` produced non-UTF-8 output: {}", e))?;

    parse_profiles(&stdout)
}

/// The instance directory of a named profile, or `None` if it is gone.
pub fn instance_path_for(name: &str) -> Option<PathBuf> {
    match list_profiles() {
        Ok(profiles) => profiles
            .into_iter()
            .find(|p| p.name == name)
            .map(|p| PathBuf::from(p.instance_path)),
        Err(e) => {
            log::warn!("Could not resolve CCS profile '{}': {}", name, e);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
      "version": "8.8.1",
      "profiles": [
        { "name": "epoch", "type": "account", "is_default": true,
          "last_used": "2026-08-01T20:05:17.685Z",
          "instance_path": "/home/u/.ccs/instances/epoch" },
        { "name": "apoiase", "type": "account", "is_default": false,
          "last_used": null,
          "instance_path": "/home/u/.ccs/instances/apoiase" }
      ]
    }"#;

    #[test]
    fn parses_account_profiles() {
        let profiles = parse_profiles(SAMPLE).expect("parses");
        assert_eq!(profiles.len(), 2);
        assert_eq!(profiles[0].name, "epoch");
        assert_eq!(profiles[0].instance_path, "/home/u/.ccs/instances/epoch");
        assert!(profiles[0].is_default);
        assert_eq!(profiles[1].last_used, None);
    }

    #[test]
    fn skips_non_account_profiles() {
        let json = r#"{"profiles":[
            {"name":"glm","type":"api","instance_path":"/x"},
            {"name":"epoch","type":"account","instance_path":"/y"}
        ]}"#;
        let profiles = parse_profiles(json).expect("parses");
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].name, "epoch");
    }

    #[test]
    fn skips_entries_without_an_instance_path() {
        let json = r#"{"profiles":[
            {"name":"broken","type":"account"},
            {"name":"empty","type":"account","instance_path":""},
            {"name":"good","type":"account","instance_path":"/y"}
        ]}"#;
        let profiles = parse_profiles(json).expect("parses");
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].name, "good");
    }

    #[test]
    fn ignores_unknown_fields() {
        let json = r#"{"version":"9.0.0","future_key":42,"profiles":[
            {"name":"epoch","type":"account","instance_path":"/y",
             "some_new_field":{"nested":true}}
        ]}"#;
        assert_eq!(parse_profiles(json).expect("parses").len(), 1);
    }

    #[test]
    fn empty_list_is_not_an_error() {
        assert_eq!(parse_profiles(r#"{"profiles":[]}"#).expect("parses").len(), 0);
    }

    #[test]
    fn malformed_json_is_an_error() {
        assert!(parse_profiles("not json").is_err());
    }
}
```

- [ ] **Step 2: Declare the module**

In `src-tauri/src/commands/mod.rs`, keeping the list alphabetical, add **before** `pub mod claude;` — `ccs` sorts ahead of `claude`, since `c` < `l` at the third character:

```rust
pub mod agents;
pub mod ccs;
pub mod claude;
```

- [ ] **Step 3: Run the new tests**

Run: `cargo test --manifest-path src-tauri/Cargo.toml -- commands::ccs::tests`
Expected: 6 passed in each of the three targets, 18 in total.

- [ ] **Step 4: Run the whole suite**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: **74** passed, 0 failed.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/commands/ccs.rs src-tauri/src/commands/mod.rs
git commit -m "feat: discover CCS account profiles

\`ccs auth list --json\` reports each account profile with its instance path,
which is the whole of what opcode needs — restricting support to account
profiles means no credential ever crosses this boundary.

Parsing is split from the shell-out because CI runners have no ccs binary.
Unknown profile types and entries without an instance path are skipped rather
than rejected, so one entry a future release adds cannot blank the list."
```

---

### Task 3: Move the twelve user-scoped call sites

**Files:**
- Modify: `src-tauri/src/commands/claude.rs:138-143`
- Modify: `src-tauri/src/commands/usage.rs:293-295, 453-455, 626-628, 651-653`
- Modify: `src-tauri/src/commands/agents.rs:171-174, 1369-1371, 1462-1465, 1938-1940`
- Modify: `src-tauri/src/commands/slash_commands.rs:284-285, 363-366`
- Modify: `src-tauri/src/main.rs:127-139`

**Interfaces:**
- Consumes: `crate::claude_config::active_dir() -> PathBuf` from Task 1.
- Produces: nothing new.

> Do not touch `commands/claude.rs:2074,2078,2124,2131`, `commands/slash_commands.rs:260,358`, or `commands/agents.rs:698`. Those build `<project>/.claude` from a project path and are not user-scoped.

- [ ] **Step 1: `commands/claude.rs` — `get_claude_dir`**

Replace:

```rust
/// Gets the path to the ~/.claude directory
fn get_claude_dir() -> Result<PathBuf> {
    dirs::home_dir()
        .context("Could not find home directory")?
        .join(".claude")
        .canonicalize()
        .context("Could not find ~/.claude directory")
}
```

with:

```rust
/// Gets the path to the active Claude configuration directory
fn get_claude_dir() -> Result<PathBuf> {
    crate::claude_config::active_dir()
        .canonicalize()
        .context("Could not find the active Claude configuration directory")
}
```

- [ ] **Step 2: `commands/usage.rs` — all four sites**

Each of the four reads:

```rust
    let claude_path = dirs::home_dir()
        .ok_or("Failed to get home directory")?
        .join(".claude");
```

Replace each with:

```rust
    let claude_path = crate::claude_config::active_dir();
```

- [ ] **Step 3: `commands/agents.rs` — all four sites**

At `read_session_jsonl`, replace:

```rust
    let claude_dir = dirs::home_dir()
        .ok_or("Failed to get home directory")?
        .join(".claude")
        .join("projects");
```

with:

```rust
    let claude_dir = crate::claude_config::active_dir().join("projects");
```

At the two sites reading:

```rust
    let claude_dir = dirs::home_dir()
        .ok_or("Failed to get home directory")?
        .join(".claude");
```

replace each with:

```rust
    let claude_dir = crate::claude_config::active_dir();
```

Inside the `tokio::spawn` block, replace:

```rust
        let claude_dir = match dirs::home_dir() {
            Some(home) => home.join(".claude").join("projects"),
            None => return,
        };
```

with:

```rust
        let claude_dir = crate::claude_config::active_dir().join("projects");
```

- [ ] **Step 4: `commands/slash_commands.rs` — both sites**

Replace:

```rust
    if let Some(home_dir) = dirs::home_dir() {
        let user_commands_dir = home_dir.join(".claude").join("commands");
```

with:

```rust
    {
        let user_commands_dir = crate::claude_config::active_dir().join("commands");
```

The closing brace of that block stays where it is.

Then replace:

```rust
        dirs::home_dir()
            .ok_or_else(|| "Could not find home directory".to_string())?
            .join(".claude")
            .join("commands")
```

with:

```rust
        crate::claude_config::active_dir().join("commands")
```

- [ ] **Step 5: `main.rs` — the checkpoint state's directory**

Replace:

```rust
            // Set the Claude directory path
            if let Ok(claude_dir) = dirs::home_dir()
                .ok_or_else(|| "Could not find home directory")
                .and_then(|home| {
                    let claude_path = home.join(".claude");
                    claude_path
                        .canonicalize()
                        .map_err(|_| "Could not find ~/.claude directory")
                })
            {
```

with:

```rust
            // Set the Claude directory path
            if let Ok(claude_dir) = claude_config::active_dir().canonicalize() {
```

Only the `if let` condition changes. The block body — `let state_clone = checkpoint_state.clone();` and the `tauri::async_runtime::spawn(async move { state_clone.set_claude_dir(claude_dir).await; });` that follows — stays exactly as it is, along with its closing brace. `claude_dir` is still a `PathBuf`, so the body needs no adjustment.

- [ ] **Step 6: Build both binaries**

Run: `cargo check --manifest-path src-tauri/Cargo.toml --all-targets`
Expected: no errors. Unused-import warnings for `dirs` in a file where it is no longer used are real — remove those imports.

- [ ] **Step 7: Run the whole suite**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: **74** passed, 0 failed.

- [ ] **Step 8: Commit**

```bash
git add src-tauri/src/commands/claude.rs src-tauri/src/commands/usage.rs \
        src-tauri/src/commands/agents.rs src-tauri/src/commands/slash_commands.rs \
        src-tauri/src/main.rs
git commit -m "refactor: read from the active configuration directory

Twelve user-scoped sites built ~/.claude by hand. They now ask claude_config,
so a configuration directory chosen elsewhere reaches sessions, usage, agents
and slash commands alike.

The seven project-scoped sites are untouched: they build <project>/.claude
from a project path and have nothing to do with which profile is active."
```

---

### Task 4: Make the spawned process see the directory

**Files:**
- Modify: `src-tauri/src/commands/claude.rs:234-290`
- Modify: `src-tauri/src/commands/agents.rs:1646-1700`
- Modify: `src-tauri/src/claude_binary.rs:621-660`

**Interfaces:**
- Consumes: `crate::claude_config::active_dir()` from Task 1.
- Produces: nothing new.

> This is the step without which none of the rest has any effect. Each of these functions filters the environment through its own allowlist that drops `CLAUDE_CONFIG_DIR`, and a profile picked in the UI never reaches the environment at all — so the variable has to be set, not inherited.

**There are three independent copies of `create_command_with_env`, not one.** They were hand-copied and have already drifted: `claude_binary.rs` allows the four proxy variables through, `claude.rs` and `agents.rs` do not. Patching one and missing another is not hypothetical — it is what already happened to the proxy variables.

| Copy | Feeds | Miss it and… |
|---|---|---|
| `commands/claude.rs:234` | `execute`/`continue`/`resume_claude_code` | the main session flow ignores the profile |
| `commands/agents.rs:1646` | `execute_agent_run` via `create_agent_system_command` | agent runs silently use `~/.claude` |
| `claude_binary.rs:621` | version probing, and `commands/mcp.rs:13` which delegates to it | `claude mcp add` writes servers into the wrong profile's config |

`commands/mcp.rs:13` is a one-line delegate to the `claude_binary.rs` copy, so it needs no change of its own — but it is the reason that copy matters more than "version probing" suggests: every `claude mcp` invocation **writes** to the configuration directory.

`web_server.rs:645/749/832` need no change: they call no `.env()` method at all, so they inherit the parent environment wholesale.

- [ ] **Step 1: `commands/claude.rs` — stop logging values**

Replace:

```rust
            log::debug!("Inheriting env var: {}={}", key, value);
```

with:

```rust
            // Name only. The allowlist admits nothing secret today, but this log
            // must not become a leak the day it widens.
            log::debug!("Inheriting env var: {}", key);
```

- [ ] **Step 2: `commands/claude.rs` — set the variable**

Immediately after the `for (key, value) in std::env::vars()` loop closes, and before the NVM block, insert:

```rust
    // Set explicitly rather than inherited: the allowlist above drops this
    // variable, and a profile chosen in the UI is not in the environment at all.
    tokio_cmd.env("CLAUDE_CONFIG_DIR", crate::claude_config::active_dir());
```

- [ ] **Step 3: `commands/agents.rs` — set the variable**

In the `create_command_with_env` at line 1646, immediately after the `for (key, value) in std::env::vars()` loop closes, insert:

```rust
    // Same reasoning as commands::claude::create_command_with_env. Missing this
    // copy would leave agent runs spawning against ~/.claude while every other
    // part of the app followed the selected profile.
    tokio_cmd.env("CLAUDE_CONFIG_DIR", crate::claude_config::active_dir());
```

This copy logs nothing inside its loop, so it needs no redaction step.

- [ ] **Step 4: `claude_binary.rs` — set the variable and stop logging values**

In `create_command_with_env`, replace:

```rust
            debug!("Inheriting env var: {}={}", key, value);
```

with:

```rust
            // Name only — this allowlist admits HTTP_PROXY and ALL_PROXY, whose
            // values routinely carry credentials in the user:pass@host form.
            debug!("Inheriting env var: {}", key);
```

Then, immediately after the `for (key, value) in std::env::vars()` loop closes, insert:

```rust
    // Same reasoning as commands::claude::create_command_with_env. This copy also
    // backs commands::mcp, so without it `claude mcp add` writes servers into the
    // wrong profile's configuration directory.
    cmd.env("CLAUDE_CONFIG_DIR", crate::claude_config::active_dir());
```

- [ ] **Step 5: Verify all three copies were changed and no value-printing log remains**

Run: `rg -n 'CLAUDE_CONFIG_DIR' src-tauri/src/commands/claude.rs src-tauri/src/commands/agents.rs src-tauri/src/claude_binary.rs`
Expected: one match in each of the three files.

Run: `rg -n 'Inheriting env var' src-tauri/src`
Expected: two matches, neither containing `{}={}`.

- [ ] **Step 6: Build and test**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: **74** passed, 0 failed.

- [ ] **Step 7: Commit**

```bash
git add src-tauri/src/commands/claude.rs src-tauri/src/commands/agents.rs \
        src-tauri/src/claude_binary.rs
git commit -m "fix: pass the configuration directory to every spawned process

Three hand-copied allowlists filter the child environment, and none included
CLAUDE_CONFIG_DIR, so the variable was dropped on the way to the child and
launching opcode from a shell that had already chosen a profile gave the child
~/.claude anyway. Setting it explicitly is also the only way a profile picked
in the UI can reach the process.

All three needed it, for different reasons: claude.rs backs the session flow,
agents.rs backs agent runs, and claude_binary.rs backs commands::mcp, where
\`claude mcp add\` writes to the configuration directory rather than only
reading it. The copies have already drifted once — only claude_binary.rs lets
the proxy variables through — so patching one and missing another is the
failure mode with precedent here.

I also stopped logging inherited values in the claude_binary.rs copy, whose
allowlist admits HTTP_PROXY and ALL_PROXY; those values routinely carry
credentials as user:pass@host."
```

---

### Task 5: Commands, persistence and startup

**Files:**
- Modify: `src-tauri/src/commands/ccs.rs`
- Modify: `src-tauri/src/main.rs`

**Interfaces:**
- Consumes: `claude_config::init`, `commands::ccs::{is_available, list_profiles, instance_path_for, CcsProfile}`.
- Produces: Tauri commands `ccs_is_available`, `ccs_list_profiles`, `ccs_get_active_profile`, `ccs_set_active_profile`.

- [ ] **Step 1: Add the commands to `commands/ccs.rs`**

Add these imports at the top of the file:

```rust
use crate::checkpoint::state::CheckpointState;
use crate::commands::agents::AgentDb;
use crate::process::ProcessRegistryState;
use rusqlite::params;
use tauri::State;
```

Append to the file, before `#[cfg(test)] mod tests`:

```rust
const ACTIVE_PROFILE_KEY: &str = "ccs_active_profile";

/// Whether the UI should offer a profile selector at all.
#[tauri::command]
pub async fn ccs_is_available() -> bool {
    is_available()
}

/// Every CCS account profile.
#[tauri::command]
pub async fn ccs_list_profiles() -> Result<Vec<CcsProfile>, String> {
    list_profiles()
}

/// The profile name stored in settings, or `None` for the default `~/.claude`.
///
/// The name is stored, never the resolved path: a stored path goes stale in
/// silence when a profile is removed, whereas a stored name fails loudly and
/// falls back.
#[tauri::command]
pub async fn ccs_get_active_profile(db: State<'_, AgentDb>) -> Result<Option<String>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    match conn.query_row(
        "SELECT value FROM app_settings WHERE key = ?1",
        params![ACTIVE_PROFILE_KEY],
        |row| row.get::<_, String>(0),
    ) {
        Ok(name) => Ok(Some(name)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(format!("Failed to read the active CCS profile: {}", e)),
    }
}

/// Switch profile. `None` selects the default `~/.claude`.
#[tauri::command]
pub async fn ccs_set_active_profile(
    db: State<'_, AgentDb>,
    registry: State<'_, ProcessRegistryState>,
    checkpoint_state: State<'_, CheckpointState>,
    name: Option<String>,
) -> Result<(), String> {
    // Refuse while a session is live. Already-spawned processes keep the
    // environment they were given, so allowing this would leave the window
    // listing one profile's sessions while another profile's session streams
    // into it. The UI disables the control too; this is the part that cannot be
    // bypassed.
    if !registry.0.get_running_claude_sessions()?.is_empty() {
        return Err("Cannot switch profile while a session is running".to_string());
    }

    let selected = match &name {
        Some(n) => Some(
            instance_path_for(n).ok_or_else(|| format!("CCS profile '{}' was not found", n))?,
        ),
        None => None,
    };

    {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        match &name {
            Some(n) => conn.execute(
                "INSERT INTO app_settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = ?2",
                params![ACTIVE_PROFILE_KEY, n],
            ),
            None => conn.execute(
                "DELETE FROM app_settings WHERE key = ?1",
                params![ACTIVE_PROFILE_KEY],
            ),
        }
        .map_err(|e| format!("Failed to store the active CCS profile: {}", e))?;
    }

    crate::claude_config::init(selected.as_deref());

    // Checkpoints live under the configuration directory, so the state that was
    // handed the old one at startup has to be told about the new one.
    if let Ok(dir) = crate::claude_config::active_dir().canonicalize() {
        checkpoint_state.set_claude_dir(dir).await;
    }

    Ok(())
}
```

> `ProcessRegistryState` is `pub struct ProcessRegistryState(pub Arc<ProcessRegistry>)` (`src-tauri/src/process/registry.rs:531`), so `registry.0.get_running_claude_sessions()` returns `Result<Vec<ProcessInfo>, String>` and the `?` above is correct.

- [ ] **Step 2: Resolve the stored profile at startup, in `main.rs`**

In the `.setup(...)` closure, replace:

```rust
            // Re-open the connection for the app to manage
            let conn = init_database(&app.handle()).expect("Failed to initialize agents database");
            app.manage(AgentDb(Mutex::new(conn)));
```

with:

```rust
            // Re-open the connection for the app to manage
            let conn = init_database(&app.handle()).expect("Failed to initialize agents database");

            // Resolve the configuration directory before anything reads it. The
            // stored value is a profile name, so it is resolved through CCS here
            // and falls back to ~/.claude if that profile is gone.
            let stored_profile: Option<String> = conn
                .query_row(
                    "SELECT value FROM app_settings WHERE key = 'ccs_active_profile'",
                    [],
                    |row| row.get::<_, String>(0),
                )
                .ok();
            let selected = stored_profile
                .as_deref()
                .and_then(commands::ccs::instance_path_for);
            claude_config::init(selected.as_deref());

            app.manage(AgentDb(Mutex::new(conn)));
```

- [ ] **Step 3: Import and register the commands in `main.rs`**

Add near the other `use commands::...` blocks:

```rust
use commands::ccs::{
    ccs_get_active_profile, ccs_is_available, ccs_list_profiles, ccs_set_active_profile,
};
```

Inside `tauri::generate_handler![...]`, add:

```rust
            // CCS profiles
            ccs_is_available,
            ccs_list_profiles,
            ccs_get_active_profile,
            ccs_set_active_profile,
```

- [ ] **Step 4: Build**

Run: `cargo check --manifest-path src-tauri/Cargo.toml --all-targets`
Expected: no errors.

- [ ] **Step 5: Run the whole suite**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: **74** passed, 0 failed.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/commands/ccs.rs src-tauri/src/main.rs
git commit -m "feat: persist and apply the selected CCS profile

The selection is a profile name in app_settings, resolved through CCS at
startup and on every change. Storing the name rather than the resolved path
means a removed profile falls back loudly instead of pointing at a directory
that no longer exists.

Switching is refused while a session is running. Already-spawned processes
keep the environment they were given, so allowing it would leave the window
listing one profile's sessions while another profile's session streams in."
```

---

### Task 6: The web binary resolves from the environment only

**Files:**
- Modify: `src-tauri/src/web_main.rs`

**Interfaces:**
- Consumes: `claude_config::init` from Task 1.
- Produces: nothing new.

- [ ] **Step 1: Initialise before the server starts**

In `main`, immediately after `let args = Args::parse();`, insert:

```rust
    // The web binary takes its configuration directory from the environment and
    // nothing else — no database, no profile discovery, no selector. Letting a
    // remote client choose a profile would let it choose which credentials to
    // spend; see ADR-0002 and ADR-0004.
    claude_config::init(None);
```

- [ ] **Step 2: Confirm the web binary has no profile surface**

Run: `rg -n 'ccs|profile' src-tauri/src/web_server.rs src-tauri/src/web_main.rs`
Expected: only the comment added above. No route, no command, no handler.

- [ ] **Step 3: Build both binaries**

Run: `cargo check --manifest-path src-tauri/Cargo.toml --all-targets`
Expected: no errors.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/web_main.rs
git commit -m "feat(web): resolve the configuration directory from the environment

The web binary reads CLAUDE_CONFIG_DIR or falls back to ~/.claude, and gets no
profile discovery and no selector. Whoever starts the server fixes the identity
it runs under; a remote client choosing a profile would be a remote client
choosing which credentials to spend."
```

---

### Task 7: The selector

**Files:**
- Modify: `src/lib/api.ts`
- Create: `src/components/CcsProfileSelector.tsx`
- Modify: `src/components/Topbar.tsx`

**Interfaces:**
- Consumes: the four Tauri commands from Task 5.
- Produces: `CcsProfile` TypeScript type; `<CcsProfileSelector onProfileChanged={...} />`.

- [ ] **Step 1: Add the type and the four methods to `src/lib/api.ts`**

Add the type next to the other exported interfaces:

```ts
/**
 * A CCS account profile. `instance_path` is the Claude configuration directory
 * the profile isolates its sessions and credentials in.
 */
export interface CcsProfile {
  name: string;
  instance_path: string;
  is_default: boolean;
  last_used: string | null;
}
```

Add the methods to the `api` object, following the surrounding style:

```ts
  /**
   * Whether a working ccs binary is on PATH. The selector is hidden when false.
   */
  async ccsIsAvailable(): Promise<boolean> {
    try {
      return await apiCall<boolean>('ccs_is_available', {});
    } catch (error) {
      console.error("Failed to check for ccs:", error);
      return false;
    }
  },

  /**
   * Lists CCS account profiles.
   */
  async ccsListProfiles(): Promise<CcsProfile[]> {
    return apiCall<CcsProfile[]>('ccs_list_profiles', {});
  },

  /**
   * The selected profile name, or null when the default ~/.claude is in use.
   */
  async ccsGetActiveProfile(): Promise<string | null> {
    return apiCall<string | null>('ccs_get_active_profile', {});
  },

  /**
   * Switches profile. Pass null to go back to the default ~/.claude.
   * Rejects while a session is running.
   */
  async ccsSetActiveProfile(name: string | null): Promise<void> {
    return apiCall<void>('ccs_set_active_profile', { name });
  },
```

- [ ] **Step 2: Create `src/components/CcsProfileSelector.tsx`**

```tsx
import React, { useEffect, useState } from "react";
import { Check, Layers } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Popover } from "@/components/ui/popover";
import { api, type CcsProfile } from "@/lib/api";
import { cn } from "@/lib/utils";

interface CcsProfileSelectorProps {
  /**
   * Called after the profile changed, so the caller can refresh every view that
   * reads from the configuration directory.
   */
  onProfileChanged?: () => void;
  className?: string;
}

/**
 * Selects which CCS account profile the app reads from and spawns against.
 *
 * Renders nothing when ccs is not on PATH, which keeps the app identical to what
 * it was for anyone not using CCS.
 */
export const CcsProfileSelector: React.FC<CcsProfileSelectorProps> = ({
  onProfileChanged,
  className,
}) => {
  const [available, setAvailable] = useState(false);
  const [profiles, setProfiles] = useState<CcsProfile[]>([]);
  const [active, setActive] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [open, setOpen] = useState(false);

  useEffect(() => {
    void load();
  }, []);

  const load = async () => {
    const isAvailable = await api.ccsIsAvailable();
    setAvailable(isAvailable);
    if (!isAvailable) return;
    try {
      const [list, current] = await Promise.all([
        api.ccsListProfiles(),
        api.ccsGetActiveProfile(),
      ]);
      setProfiles(list);
      setActive(current);
    } catch (err) {
      console.error("Failed to load CCS profiles:", err);
    }
  };

  const select = async (name: string | null) => {
    if (busy || name === active) return;
    setBusy(true);
    setError(null);
    try {
      await api.ccsSetActiveProfile(name);
      setActive(name);
      setOpen(false);
      onProfileChanged?.();
    } catch (err) {
      // The backend refuses while a session is running; show why rather than
      // failing silently.
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  if (!available) return null;

  // A stored profile that ccs no longer reports still shows, marked, rather than
  // being dropped: a PATH problem should not look like the selection was lost.
  const missing = active !== null && !profiles.some((p) => p.name === active);

  const trigger = (
    <Button variant="ghost" size="sm" className="h-auto py-1 px-2 hover:bg-accent">
      <div className="flex items-center space-x-2 text-xs">
        <Layers className="h-3 w-3 text-muted-foreground" />
        <span>{active ?? "Default"}</span>
        {missing && <span className="text-destructive">(unavailable)</span>}
      </div>
    </Button>
  );

  const row = (name: string | null, label: string, subtitle?: string) => (
    <button
      key={label}
      type="button"
      disabled={busy}
      onClick={() => void select(name)}
      className={cn(
        "flex w-full items-start justify-between rounded px-2 py-1.5 text-left text-xs",
        "hover:bg-accent disabled:opacity-50"
      )}
    >
      <span className="flex flex-col">
        <span>{label}</span>
        {subtitle && <span className="text-muted-foreground">{subtitle}</span>}
      </span>
      {active === name && <Check className="h-3 w-3 shrink-0" />}
    </button>
  );

  return (
    <div className={className}>
      <Popover
        open={open}
        onOpenChange={setOpen}
        trigger={trigger}
        content={
          <div className="w-72 space-y-1">
            <p className="px-2 pb-1 text-xs font-medium text-muted-foreground">
              Claude profile
            </p>
            {row(null, "Default", "~/.claude")}
            {profiles.map((p) => row(p.name, p.name, p.instance_path))}
            {missing && (
              <p className="px-2 pt-1 text-xs text-destructive">
                {active} is no longer reported by ccs; using the default.
              </p>
            )}
            {error && <p className="px-2 pt-1 text-xs text-destructive">{error}</p>}
          </div>
        }
      />
    </div>
  );
};
```

- [ ] **Step 3: Render it in `src/components/Topbar.tsx`**

Add the import:

```tsx
import { CcsProfileSelector } from "@/components/CcsProfileSelector";
```

In the returned JSX, beside `<StatusIndicator />`, add:

```tsx
      <CcsProfileSelector onProfileChanged={() => window.location.reload()} />
```

> A full reload is the honest way to re-scope every view at once. Sessions, usage, agents and slash commands all read from the configuration directory, and refreshing some but not others is the half-state this design exists to avoid.

- [ ] **Step 4: Type-check and build the frontend**

Run: `bun run build`
Expected: `tsc` clean, Vite writes `dist/`.

- [ ] **Step 5: Confirm the selector is desktop-only**

Run: `rg -n 'CcsProfileSelector' src/`
Expected: matches only in `CcsProfileSelector.tsx` and `Topbar.tsx`. No match in `apiAdapter.ts`.

- [ ] **Step 6: Commit**

```bash
git add src/lib/api.ts src/components/CcsProfileSelector.tsx src/components/Topbar.tsx
git commit -m "feat(ui): select the active Claude profile from the Topbar

The selector lists CCS account profiles and the default ~/.claude, and renders
nothing when ccs is not on PATH, so the app is unchanged for anyone not using
it. Switching reloads the window: sessions, usage, agents and slash commands
all read from the configuration directory, and refreshing some but not others
is exactly the half-state worth avoiding.

A stored profile that ccs no longer reports is shown marked rather than
dropped — a PATH problem should not look like the selection was lost."
```

---

### Task 8: ADR and full verification

**Files:**
- Create: `docs/adr/0004-ccs-profile-support.md`
- Modify: `CLAUDE.md`

**Interfaces:**
- Consumes: everything above.
- Produces: the PR.

- [ ] **Step 1: Write the ADR**

Create `docs/adr/0004-ccs-profile-support.md`, following the Status / Context / Decision / Consequences shape of ADR-0001:

```markdown
# ADR-0004 — CCS profile support

## Status

Accepted

## Context

CCS keeps each Claude account in its own instance directory and launches Claude
Code with `CLAUDE_CONFIG_DIR` pointing at it. opcode built `~/.claude` by hand in
twelve places and read that variable nowhere, so it could not see any profile.

Worse, it could not have inherited one. Both spawn paths filter the environment
through an allowlist that does not include `CLAUDE_CONFIG_DIR`, so launching
opcode from a shell that had already chosen a profile still gave the spawned
`claude` the default directory. A selector alone would have fixed nothing.

## Decision

One module resolves the active configuration directory, with the profile selected
in the UI beating `CLAUDE_CONFIG_DIR` beating `~/.claude`. The selection is stored
as a profile name, not a path. Both spawn paths set the variable explicitly.

Support is restricted to CCS profiles of type `account` — what `ccs auth list`
reports. API and CLIProxy profiles carry `ANTHROPIC_AUTH_TOKEN`; covering them
would mean parsing unstructured output and handling credentials inside opcode,
and account profiles need neither. `instance_path` from the JSON listing is the
whole of what is required.

**The web binary gets no selector.** It resolves from the environment and nothing
else. Letting a remote client choose a profile is letting it choose which
credentials to spend, which the threat model in ADR-0002 does not permit. Whoever
starts the server fixes the identity it runs under.

Switching is refused while a session is running, in the backend and not only in
the UI. Already-spawned processes keep the environment they were given.

## Consequences

- Anyone not using CCS sees no change: no `ccs` on `PATH` means no selector and
  the same `~/.claude` as before.
- The session namespace is now partitioned per profile as well as per project, so
  finding a conversation without knowing its profile got harder. Tracked as
  [#5](https://github.com/epoch-chrono/opcode/issues/5), which also records why a
  cross-profile finder may list across profiles but must never resume across them.
- Adding API or CLIProxy profile support later means handling credentials in
  process. The debug log in `commands::claude::create_command_with_env` no longer
  prints environment values, which is a precondition for that, not an invitation.
- This diverges from upstream. An upstream merge that touches the spawn allowlist
  or any `~/.claude` construction has to be read against this ADR.
```

- [ ] **Step 2: Record the constraint in `CLAUDE.md`**

In the "Security (non-negotiable)" section, after the `web_server.rs` bullet, add:

```markdown
- **The active Claude configuration directory comes from `claude_config::active_dir()`,
  never from `home_dir().join(".claude")`.** Project-scoped `<project>/.claude` paths
  are a different thing and stay as they are. The desktop spawn allowlist drops
  `CLAUDE_CONFIG_DIR`, so it is set explicitly — see
  [ADR-0004](docs/adr/0004-ccs-profile-support.md). The web binary resolves from the
  environment only and must never gain a profile selector.
```

- [ ] **Step 3: Full verification**

Run each and record the output for the PR body:

```bash
bun run build
cargo test --manifest-path src-tauri/Cargo.toml
cargo fmt --manifest-path src-tauri/Cargo.toml --check
pre-commit run --all-files
```

Expected: build clean; **83** tests passed; fmt clean; every hook passing.

The count is 83 rather than the 74 this plan projected because Task 4's change had
no automated guard. Each of the three `create_command_with_env` copies now carries a
`spawn_env_carries_the_config_dir` test asserting `CLAUDE_CONFIG_DIR` is on the
child command — three tests, counted once per target. The copies drifting apart is
the defect this whole task exists to fix; leaving it to code review would have been
trusting the same reading that missed the `agents.rs` copy in the first place.

- [ ] **Step 4: Manual smoke test**

With CCS installed:

1. `just run`, confirm the Topbar shows the selector with "Default".
2. Pick `epoch`. The window reloads and the project list shows the projects under `~/.ccs/instances/epoch/projects`.
3. Open a session, confirm it resumes.
4. Start a session and, while it runs, try switching — the attempt must be refused.
5. Check the usage dashboard reflects the selected profile, not `~/.claude`.

Record what was observed. If a step cannot be run, say so in the PR rather than implying it passed.

- [ ] **Step 5: Commit and open the PR**

```bash
git add docs/adr/0004-ccs-profile-support.md CLAUDE.md
git commit -m "docs: record the CCS profile decision as ADR-0004

The divergence from upstream that needs writing down is not the selector, it
is that the spawn allowlist drops CLAUDE_CONFIG_DIR and the web binary must
never gain a profile surface."

git push origin HEAD:refs/heads/feat/ccs-profile-support
```

Open the PR against `epoch-chrono/opcode`, base `main`, following
`.github/PULL_REQUEST_TEMPLATE.md`. Fill Validation with the real output from
Step 3 and Step 4 — evidence, not claims. Link ADR-0004 and issue #5.

Do not merge. Merging goes through the GitHub UI with human review.
