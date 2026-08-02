//! Discovery of CCS account profiles.
//!
//! CCS keeps each account profile in its own instance directory and launches
//! Claude Code with `CLAUDE_CONFIG_DIR` pointing at it. `ccs auth list --json`
//! reports those profiles, `instance_path` and all, which is everything opcode
//! needs — no secret ever crosses this boundary.
//!
//! Only `account` profiles are supported. API and CLIProxy profiles carry
//! credentials and are not reported by this command; see ADR-0004.

use crate::checkpoint::state::CheckpointState;
use crate::commands::agents::AgentDb;
use crate::process::ProcessRegistryState;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::State;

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

/// Candidate absolute locations for the `ccs` binary, in preference order.
///
/// A GUI application on macOS does not inherit the shell's `PATH`. Launched from
/// Raycast this process receives
/// `/opt/homebrew/Library/Homebrew/shims/shared:/usr/bin:/bin:/usr/sbin:/sbin:/usr/local/bin`
/// — no mise shims, no `~/.local/bin` — so a bare `Command::new("ccs")` fails and
/// the app behaves as though CCS were not installed at all: the selector does not
/// render *and* a stored profile silently resolves to `~/.claude`.
///
/// `claude_binary.rs` exists for this same reason on the `claude` side. This is the
/// equivalent for `ccs`, deliberately kept next to its only caller rather than
/// generalised — the two search different places.
fn ccs_candidates() -> Vec<PathBuf> {
    ccs_candidates_from(
        dirs::home_dir().as_deref(),
        std::env::var_os("MISE_DATA_DIR")
            .map(PathBuf::from)
            .as_deref(),
    )
}

/// Split from `ccs_candidates` so the list can be asserted without touching the
/// environment or the filesystem.
fn ccs_candidates_from(home: Option<&Path>, mise_data_dir: Option<&Path>) -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    if let Some(home) = home {
        // mise puts a shim per tool here; `MISE_DATA_DIR` overrides the location.
        match mise_data_dir {
            Some(dir) => candidates.push(dir.join("shims").join("ccs")),
            None => candidates.push(home.join(".local/share/mise/shims/ccs")),
        }
        candidates.push(home.join(".local/bin/ccs"));
        candidates.push(home.join(".bun/bin/ccs"));
        candidates.push(home.join(".npm-global/bin/ccs"));
    }

    candidates.push(PathBuf::from("/opt/homebrew/bin/ccs"));
    candidates.push(PathBuf::from("/usr/local/bin/ccs"));

    candidates
}

/// Resolve `ccs` to something runnable, or `None` if it is not installed.
///
/// `PATH` is tried first and is correct whenever the app was started from a shell;
/// the absolute candidates are the fallback for every other launcher.
fn find_ccs() -> Option<PathBuf> {
    if Command::new("ccs")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        return Some(PathBuf::from("ccs"));
    }

    for candidate in ccs_candidates() {
        if candidate.is_file() {
            log::info!("Found ccs outside PATH at {:?}", candidate);
            return Some(candidate);
        }
    }

    None
}

/// Whether a working `ccs` can be found.
pub fn is_available() -> bool {
    find_ccs().is_some()
}

/// Every CCS account profile, or an error if `ccs` could not be run.
pub fn list_profiles() -> Result<Vec<CcsProfile>, String> {
    let ccs = find_ccs().ok_or_else(|| "ccs was not found on this system".to_string())?;

    let output = Command::new(&ccs)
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
        Some(n) => {
            Some(instance_path_for(n).ok_or_else(|| format!("CCS profile '{}' was not found", n))?)
        }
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
        assert_eq!(
            parse_profiles(r#"{"profiles":[]}"#).expect("parses").len(),
            0
        );
    }

    /// The shim directory is the one Raycast's PATH omits, so it must be a
    /// candidate whenever HOME is known — this is the whole point of the fallback.
    #[test]
    fn mise_shim_is_a_candidate() {
        let home = Path::new("/home/u");
        let candidates = ccs_candidates_from(Some(home), None);
        assert!(candidates.contains(&home.join(".local/share/mise/shims/ccs")));
    }

    #[test]
    fn mise_data_dir_overrides_the_default_shim_path() {
        let home = Path::new("/home/u");
        let candidates = ccs_candidates_from(Some(home), Some(Path::new("/opt/mise")));
        assert!(candidates.contains(&PathBuf::from("/opt/mise/shims/ccs")));
        assert!(!candidates.contains(&home.join(".local/share/mise/shims/ccs")));
    }

    #[test]
    fn system_paths_are_searched_even_without_a_home() {
        let candidates = ccs_candidates_from(None, None);
        assert!(candidates.contains(&PathBuf::from("/opt/homebrew/bin/ccs")));
        assert!(candidates.contains(&PathBuf::from("/usr/local/bin/ccs")));
    }

    /// Every candidate must be absolute: a relative one would be resolved against
    /// the app's working directory, which is not where tools are installed.
    #[test]
    fn every_candidate_is_absolute() {
        for c in ccs_candidates_from(Some(Path::new("/home/u")), None) {
            assert!(c.is_absolute(), "{c:?} is not absolute");
        }
    }

    #[test]
    fn malformed_json_is_an_error() {
        assert!(parse_profiles("not json").is_err());
    }
}
