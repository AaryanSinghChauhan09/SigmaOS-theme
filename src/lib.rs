#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-theme — theme management library.
//!
//! # Quick start
//! ```no_run
//! use sigmaos_theme::ThemeManager;
//!
//! let mut mgr = ThemeManager::new().unwrap();
//! mgr.apply("tokyo-night").unwrap();
//! println!("{:?}", mgr.current());
//! ```

use std::fs;
use std::io::Write;
use std::os::unix;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing::{debug, info, warn};

// ─── Error ────────────────────────────────────────────────────────────────────

/// All errors produced by this crate.
#[derive(Debug, Error)]
pub enum ThemeError {
    #[error("no such theme: {0}")]
    NoSuchTheme(String),

    #[error("I/O error on {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("apply hook failed with status {status}: {stderr}")]
    HookFailed { status: i32, stderr: String },
}

impl ThemeError {
    fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}

// ─── Theme ────────────────────────────────────────────────────────────────────

/// A fully-specified desktop theme.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    /// Unique slug, e.g. `"tokyo-night"`.
    pub name: String,
    /// Absolute path to the wallpaper image.
    pub wallpaper: PathBuf,
    /// GTK theme package name, e.g. `"Catppuccin-Mocha-Standard-Blue-Dark"`.
    pub gtk_theme: String,
    /// Icon theme name, e.g. `"Papirus-Dark"`.
    pub icon_theme: String,
    /// Cursor theme name, e.g. `"Bibata-Modern-Classic"`.
    pub cursor_theme: String,
    /// Hyprland `col.*` color-scheme identifier, e.g. `"tokyo-night"`.
    pub hyprland_colorscheme: String,
}

// ─── Persisted state ──────────────────────────────────────────────────────────

/// What we write to `theme.json`.
#[derive(Debug, Serialize, Deserialize)]
struct State {
    current: Option<String>,
}

// ─── ThemeManager ─────────────────────────────────────────────────────────────

/// Central theme registry and applicator.
pub struct ThemeManager {
    themes: Vec<Theme>,
    current: Option<String>,
    state_path: PathBuf,
}

impl ThemeManager {
    /// Create a manager with built-in themes and load any persisted state.
    ///
    /// State is stored at `$XDG_STATE_HOME/sigmaos/theme.json`
    /// (default: `~/.local/state/sigmaos/theme.json`).
    pub fn new() -> Result<Self, ThemeError> {
        Self::with_state_path(Self::default_state_path())
    }

    /// Create a manager with a custom state-file path.
    /// Useful for testing or non-standard installations.
    pub fn with_state_path(state_path: PathBuf) -> Result<Self, ThemeError> {
        debug!(path = %state_path.display(), "state path resolved");
        let mut mgr = Self {
            themes: builtin_themes(),
            current: None,
            state_path,
        };
        mgr.load_state()?;
        Ok(mgr)
    }

    /// Compute `$XDG_STATE_HOME/sigmaos/theme.json`.
    fn default_state_path() -> PathBuf {
        let base = std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_owned());
                PathBuf::from(home).join(".local/state")
            });
        base.join("sigmaos/theme.json")
    }

    // ── Public API ────────────────────────────────────────────────────────────

    /// All registered themes.
    pub fn list(&self) -> Vec<Theme> {
        self.themes.clone()
    }

    /// Name of the currently active theme, if any.
    pub fn current(&self) -> Option<String> {
        self.current.clone()
    }

    /// Apply `theme` by name.
    ///
    /// Steps:
    /// 1. Validate the name exists.
    /// 2. Write `~/.config/sigmaos/theme` as a symlink to the wallpaper path.
    /// 3. Run the apply-hook binary (env `SIGMAOS_THEME_APPLY_BIN`).
    /// 4. Persist state atomically to `state_path` (mode 0600).
    pub fn apply(&mut self, theme: &str) -> Result<(), ThemeError> {
        let t = self
            .themes
            .iter()
            .find(|t| t.name == theme)
            .ok_or_else(|| ThemeError::NoSuchTheme(theme.to_owned()))?
            .clone();
        info!(theme = %t.name, "applying theme");

        self.write_symlink(&t)?;
        self.run_hook(&t)?;
        self.current = Some(t.name.clone());
        self.save_state()?;
        info!(theme = %t.name, "theme applied");
        Ok(())
    }

    /// Reset to no active theme: remove the symlink and clear persisted state.
    pub fn reset(&mut self) -> Result<(), ThemeError> {
        info!("resetting theme");
        let link = Self::theme_link_path();
        if link.exists() || link.symlink_metadata().is_ok() {
            fs::remove_file(&link).map_err(|e| ThemeError::io(&link, e))?;
            debug!(path = %link.display(), "symlink removed");
        }
        self.current = None;
        self.save_state()?;
        info!("theme reset");
        Ok(())
    }

    // ── Internal helpers ──────────────────────────────────────────────────────

    /// Path of the active-theme pointer file/symlink.
    fn theme_link_path() -> PathBuf {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_owned());
        PathBuf::from(home).join(".config/sigmaos/theme")
    }

    /// Write `~/.config/sigmaos/theme` → `theme.wallpaper` as an atomic
    /// replace: create a sibling temp symlink then `rename` over the target.
    fn write_symlink(&self, theme: &Theme) -> Result<(), ThemeError> {
        let link = Self::theme_link_path();
        if let Some(parent) = link.parent() {
            fs::create_dir_all(parent).map_err(|e| ThemeError::io(parent, e))?;
        }
        // Atomically replace: write to a temp path, then rename.
        let tmp = link.with_extension("tmp");
        // Remove old temp if any.
        let _ = fs::remove_file(&tmp);
        unix::fs::symlink(&theme.wallpaper, &tmp).map_err(|e| ThemeError::io(&tmp, e))?;
        fs::rename(&tmp, &link).map_err(|e| ThemeError::io(&link, e))?;
        debug!(link = %link.display(), target = %theme.wallpaper.display(), "symlink written");
        Ok(())
    }

    /// Run the apply-hook script if one is configured.
    ///
    /// The hook binary is taken from env `SIGMAOS_THEME_APPLY_BIN` and
    /// called as `<bin> <theme-name>`. A missing/empty env var means no-op.
    fn run_hook(&self, theme: &Theme) -> Result<(), ThemeError> {
        let bin = match std::env::var("SIGMAOS_THEME_APPLY_BIN") {
            Ok(b) if !b.trim().is_empty() => b,
            _ => {
                debug!("SIGMAOS_THEME_APPLY_BIN not set, skipping hook");
                return Ok(());
            }
        };
        info!(bin = %bin, theme = %theme.name, "running apply hook");
        let out = std::process::Command::new(&bin)
            .arg(&theme.name)
            .output()
            .map_err(|e| ThemeError::Io {
                path: PathBuf::from(&bin),
                source: e,
            })?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
            warn!(bin = %bin, ?stderr, "apply hook failed");
            return Err(ThemeError::HookFailed {
                status: out.status.code().unwrap_or(-1),
                stderr,
            });
        }
        debug!("apply hook succeeded");
        Ok(())
    }

    /// Atomically write state to `state_path` with mode 0600.
    fn save_state(&self) -> Result<(), ThemeError> {
        let p = &self.state_path;
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).map_err(|e| ThemeError::io(parent, e))?;
        }
        let tmp = p.with_extension("json.tmp");
        let state = State {
            current: self.current.clone(),
        };
        let json = serde_json::to_string_pretty(&state)?;
        {
            let mut f = fs::File::create(&tmp).map_err(|e| ThemeError::io(&tmp, e))?;
            use std::os::unix::fs::PermissionsExt;
            f.set_permissions(fs::Permissions::from_mode(0o600))
                .map_err(|e| ThemeError::io(&tmp, e))?;
            f.write_all(json.as_bytes())
                .map_err(|e| ThemeError::io(&tmp, e))?;
        }
        fs::rename(&tmp, p).map_err(|e| ThemeError::io(p, e))?;
        debug!(path = %p.display(), "state saved");
        Ok(())
    }

    /// Load state from `state_path`; missing file is not an error.
    fn load_state(&mut self) -> Result<(), ThemeError> {
        let p = &self.state_path;
        match fs::read_to_string(p) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                debug!(path = %p.display(), "no state file, starting fresh");
                Ok(())
            }
            Err(e) => Err(ThemeError::io(p, e)),
            Ok(raw) => {
                let state: State = serde_json::from_str(&raw)?;
                if let Some(name) = &state.current {
                    if self.themes.iter().any(|t| &t.name == name) {
                        debug!(theme = %name, "restored current theme");
                        self.current = state.current;
                    } else {
                        warn!(theme = %name, "saved theme not found, ignoring");
                    }
                }
                Ok(())
            }
        }
    }
}

// ─── Built-in themes ──────────────────────────────────────────────────────────

/// Return the three built-in SigmaOS themes.
///
/// Wallpaper paths follow `/usr/share/sigmaos/wallpapers/<name>.jpg`.
/// If `SIGMAOS_WALLPAPER_DIR` is set, that directory is used instead.
pub fn builtin_themes() -> Vec<Theme> {
    let wallpaper_dir = std::env::var("SIGMAOS_WALLPAPER_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/usr/share/sigmaos/wallpapers"));

    vec![
        Theme {
            name: "tokyo-night".to_owned(),
            wallpaper: wallpaper_dir.join("tokyo-night.jpg"),
            gtk_theme: "Tokyonight-Dark-BL".to_owned(),
            icon_theme: "Papirus-Dark".to_owned(),
            cursor_theme: "Bibata-Modern-Classic".to_owned(),
            hyprland_colorscheme: "tokyo-night".to_owned(),
        },
        Theme {
            name: "catppuccin".to_owned(),
            wallpaper: wallpaper_dir.join("catppuccin.jpg"),
            gtk_theme: "Catppuccin-Mocha-Standard-Blue-Dark".to_owned(),
            icon_theme: "Papirus-Dark".to_owned(),
            cursor_theme: "Catppuccin-Mocha-Dark-Cursors".to_owned(),
            hyprland_colorscheme: "catppuccin".to_owned(),
        },
        Theme {
            name: "gruvbox".to_owned(),
            wallpaper: wallpaper_dir.join("gruvbox.jpg"),
            gtk_theme: "Gruvbox-Dark-BL".to_owned(),
            icon_theme: "Papirus-Dark".to_owned(),
            cursor_theme: "Bibata-Modern-Amber".to_owned(),
            hyprland_colorscheme: "gruvbox".to_owned(),
        },
    ]
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::path::Path;

    use std::sync::Mutex;

    // Tests mutate process env vars; serialize them.
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    // Helper: create a ThemeManager backed by a temp directory so tests are
    // isolated from $HOME and $XDG_STATE_HOME.
    fn manager_in(dir: &Path) -> ThemeManager {
        let state_path = dir.join("state/theme.json");
        ThemeManager {
            themes: builtin_themes(),
            current: None,
            state_path,
        }
    }

    #[test]
    fn builtin_themes_names() {
        let themes = builtin_themes();
        let names: BTreeSet<_> = themes.iter().map(|t| t.name.as_str()).collect();
        assert!(names.contains("tokyo-night"));
        assert!(names.contains("catppuccin"));
        assert!(names.contains("gruvbox"));
    }

    #[test]
    fn list_returns_all_builtins() {
        let dir = tempfile::tempdir().unwrap();
        let mgr = manager_in(dir.path());
        assert_eq!(mgr.list().len(), 3);
    }

    #[test]
    fn current_starts_none() {
        let dir = tempfile::tempdir().unwrap();
        let mgr = manager_in(dir.path());
        assert!(mgr.current().is_none());
    }

    #[test]
    fn apply_unknown_theme_errors() {
        let dir = tempfile::tempdir().unwrap();
        let mut mgr = manager_in(dir.path());
        let err = mgr.apply("does-not-exist").unwrap_err();
        assert!(matches!(err, ThemeError::NoSuchTheme(_)));
        assert!(err.to_string().contains("does-not-exist"));
    }

    #[test]
    fn apply_sets_current_and_persists() {
        let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        // Override HOME so the symlink write lands in temp dir.
        let home_dir = dir.path().join("home");
        std::fs::create_dir_all(&home_dir).unwrap();
        // We only need the state path and current tracking; skip symlink by
        // pointing wallpaper into temp (symlink target doesn't have to exist
        // for unix::fs::symlink to succeed).
        std::env::set_var("SIGMAOS_WALLPAPER_DIR", dir.path().to_str().unwrap());
        std::env::set_var("HOME", home_dir.to_str().unwrap());
        // Unset hook so apply doesn't try to run a binary.
        std::env::remove_var("SIGMAOS_THEME_APPLY_BIN");

        let mut mgr = ThemeManager {
            themes: builtin_themes(),
            current: None,
            state_path: dir.path().join("state/theme.json"),
        };
        mgr.apply("catppuccin").unwrap();
        assert_eq!(mgr.current().as_deref(), Some("catppuccin"));

        // State file must exist and be valid JSON.
        let raw = std::fs::read_to_string(dir.path().join("state/theme.json")).unwrap();
        let state: State = serde_json::from_str(&raw).unwrap();
        assert_eq!(state.current.as_deref(), Some("catppuccin"));
    }

    #[test]
    fn state_file_mode_is_0600() {
        let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let home_dir = dir.path().join("home");
        std::fs::create_dir_all(&home_dir).unwrap();
        std::env::set_var("SIGMAOS_WALLPAPER_DIR", dir.path().to_str().unwrap());
        std::env::set_var("HOME", home_dir.to_str().unwrap());
        std::env::remove_var("SIGMAOS_THEME_APPLY_BIN");

        let mut mgr = ThemeManager {
            themes: builtin_themes(),
            current: None,
            state_path: dir.path().join("state/theme.json"),
        };
        mgr.apply("gruvbox").unwrap();

        let meta = std::fs::metadata(dir.path().join("state/theme.json")).unwrap();
        let mode = meta.permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "state file mode must be 0600, got {mode:o}");
    }

    #[test]
    fn reset_clears_current_and_state() {
        let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        let home_dir = dir.path().join("home");
        std::fs::create_dir_all(&home_dir).unwrap();
        std::env::set_var("SIGMAOS_WALLPAPER_DIR", dir.path().to_str().unwrap());
        std::env::set_var("HOME", home_dir.to_str().unwrap());
        std::env::remove_var("SIGMAOS_THEME_APPLY_BIN");

        let mut mgr = ThemeManager {
            themes: builtin_themes(),
            current: None,
            state_path: dir.path().join("state/theme.json"),
        };
        mgr.apply("tokyo-night").unwrap();
        assert!(mgr.current().is_some());
        mgr.reset().unwrap();
        assert!(mgr.current().is_none());

        let raw = std::fs::read_to_string(dir.path().join("state/theme.json")).unwrap();
        let state: State = serde_json::from_str(&raw).unwrap();
        assert!(state.current.is_none());
    }

    #[test]
    fn load_state_restores_known_theme() {
        let dir = tempfile::tempdir().unwrap();
        let state_path = dir.path().join("state/theme.json");
        std::fs::create_dir_all(state_path.parent().unwrap()).unwrap();
        let json = r#"{"current":"gruvbox"}"#;
        std::fs::write(&state_path, json).unwrap();

        let mut mgr = ThemeManager {
            themes: builtin_themes(),
            current: None,
            state_path: state_path.clone(),
        };
        mgr.load_state().unwrap();
        assert_eq!(mgr.current().as_deref(), Some("gruvbox"));
    }

    #[test]
    fn load_state_ignores_unknown_theme() {
        let dir = tempfile::tempdir().unwrap();
        let state_path = dir.path().join("state/theme.json");
        std::fs::create_dir_all(state_path.parent().unwrap()).unwrap();
        let json = r#"{"current":"nonexistent"}"#;
        std::fs::write(&state_path, json).unwrap();

        let mut mgr = ThemeManager {
            themes: builtin_themes(),
            current: None,
            state_path: state_path.clone(),
        };
        mgr.load_state().unwrap();
        assert!(mgr.current().is_none());
    }

    #[test]
    fn load_state_missing_file_is_ok() {
        let dir = tempfile::tempdir().unwrap();
        let mut mgr = ThemeManager {
            themes: builtin_themes(),
            current: None,
            state_path: dir.path().join("does/not/exist.json"),
        };
        // Must not error.
        mgr.load_state().unwrap();
        assert!(mgr.current().is_none());
    }

    #[test]
    fn theme_error_display() {
        let e = ThemeError::NoSuchTheme("foo".into());
        assert!(e.to_string().contains("foo"));
        let e2 = ThemeError::HookFailed {
            status: 1,
            stderr: "boom".into(),
        };
        assert!(e2.to_string().contains("1"));
        assert!(e2.to_string().contains("boom"));
    }

    #[test]
    fn all_builtin_themes_have_nonempty_fields() {
        for t in builtin_themes() {
            assert!(!t.name.is_empty(), "name empty for {:?}", t);
            assert!(!t.gtk_theme.is_empty());
            assert!(!t.icon_theme.is_empty());
            assert!(!t.cursor_theme.is_empty());
            assert!(!t.hyprland_colorscheme.is_empty());
        }
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn apply_unknown_always_errors(name in "[a-z]{1,20}") {
            // Built-in names are well-known; a random lowercase string will
            // almost certainly not match, but we explicitly filter to be sure.
            let dir = tempfile::tempdir().unwrap();
            let mut mgr = ThemeManager {
                themes: builtin_themes(),
                current: None,
                state_path: dir.path().join("state/theme.json"),
            };
            let known: std::collections::HashSet<_> =
                mgr.list().into_iter().map(|t| t.name).collect();
            if !known.contains(&name) {
                prop_assert!(matches!(
                    mgr.apply(&name),
                    Err(ThemeError::NoSuchTheme(_))
                ));
            }
        }

        #[test]
        fn builtin_theme_names_roundtrip_json(idx in 0usize..3usize) {
            let themes = builtin_themes();
            let t = &themes[idx];
            let json = serde_json::to_string(t).unwrap();
            let t2: Theme = serde_json::from_str(&json).unwrap();
            prop_assert_eq!(&t.name, &t2.name);
            prop_assert_eq!(&t.gtk_theme, &t2.gtk_theme);
        }
    }
}
