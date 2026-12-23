// Integration tests for sigmaos-theme.
// Each test creates its own temp directory to avoid state cross-contamination.
// We use `with_state_path` so tests are isolated from $XDG_STATE_HOME.
// Env-var mutation (HOME, SIGMAOS_WALLPAPER_DIR) is intentionally avoided
// here; apply behaviour that touches the filesystem is covered in lib unit
// tests which run in-process and can coordinate more easily.

use sigmaos_theme::{builtin_themes, ThemeError, ThemeManager};

// Tests mutate process env vars; serialize them.
static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn list_contains_three_builtin_themes() {
    let dir = tempfile::tempdir().unwrap();
    let mgr = ThemeManager::with_state_path(dir.path().join("theme.json")).unwrap();
    let themes = mgr.list();
    assert_eq!(themes.len(), 3);
    let names: Vec<_> = themes.iter().map(|t| t.name.as_str()).collect();
    assert!(names.contains(&"tokyo-night"));
    assert!(names.contains(&"catppuccin"));
    assert!(names.contains(&"gruvbox"));
}

#[test]
fn current_returns_none_before_apply() {
    let dir = tempfile::tempdir().unwrap();
    let mgr = ThemeManager::with_state_path(dir.path().join("theme.json")).unwrap();
    assert!(mgr.current().is_none());
}

#[test]
fn apply_unknown_returns_no_such_theme() {
    let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let home_dir = dir.path().join("home");
    std::fs::create_dir_all(&home_dir).unwrap();
    std::env::set_var("HOME", home_dir.to_str().unwrap());
    std::env::set_var("SIGMAOS_WALLPAPER_DIR", dir.path().to_str().unwrap());
    std::env::remove_var("SIGMAOS_THEME_APPLY_BIN");

    let mut mgr = ThemeManager::with_state_path(dir.path().join("theme.json")).unwrap();
    let err = mgr.apply("unknown-theme").unwrap_err();
    assert!(matches!(err, ThemeError::NoSuchTheme(_)));
}

#[test]
fn builtin_themes_all_have_gtk_theme() {
    for t in builtin_themes() {
        assert!(!t.gtk_theme.is_empty(), "gtk_theme empty for {}", t.name);
    }
}

#[test]
fn builtin_themes_all_have_hyprland_colorscheme() {
    for t in builtin_themes() {
        assert!(
            !t.hyprland_colorscheme.is_empty(),
            "hyprland_colorscheme empty for {}",
            t.name
        );
    }
}

#[test]
fn builtin_theme_names_match_swappable_toml() {
    // These three names are what the brief requires to match SigmaOS-ISO
    // swappable.toml.
    let names: std::collections::HashSet<_> =
        builtin_themes().into_iter().map(|t| t.name).collect();
    assert!(names.contains("tokyo-night"));
    assert!(names.contains("catppuccin"));
    assert!(names.contains("gruvbox"));
}

#[test]
fn state_is_written_as_json() {
    let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let home_dir = dir.path().join("home");
    std::fs::create_dir_all(&home_dir).unwrap();
    std::env::set_var("HOME", home_dir.to_str().unwrap());
    std::env::set_var("SIGMAOS_WALLPAPER_DIR", dir.path().to_str().unwrap());
    std::env::remove_var("SIGMAOS_THEME_APPLY_BIN");

    let state_path = dir.path().join("theme.json");
    let mut mgr = ThemeManager::with_state_path(state_path.clone()).unwrap();
    mgr.apply("catppuccin").unwrap();

    let raw = std::fs::read_to_string(&state_path).unwrap();
    // Must be valid JSON.
    let v: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(v["current"], "catppuccin");
}

#[test]
fn reset_after_apply_clears_current() {
    let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let home_dir = dir.path().join("home");
    std::fs::create_dir_all(&home_dir).unwrap();
    std::env::set_var("HOME", home_dir.to_str().unwrap());
    std::env::set_var("SIGMAOS_WALLPAPER_DIR", dir.path().to_str().unwrap());
    std::env::remove_var("SIGMAOS_THEME_APPLY_BIN");

    let state_path = dir.path().join("theme.json");
    let mut mgr = ThemeManager::with_state_path(state_path).unwrap();
    mgr.apply("gruvbox").unwrap();
    assert_eq!(mgr.current().as_deref(), Some("gruvbox"));
    mgr.reset().unwrap();
    assert!(mgr.current().is_none());
}
