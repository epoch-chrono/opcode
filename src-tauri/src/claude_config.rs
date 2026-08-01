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
