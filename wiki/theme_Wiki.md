# SigmaOS Theme System — Technical Reference

## What is SigmaOS-theme?

SigmaOS-theme is a Rust component that manages the full desktop theme lifecycle on SigmaOS. A single CLI command applies a consistent visual identity across five layers simultaneously: wallpaper, GTK3/4 application style, icon set, cursor, and Hyprland window-manager color scheme.

The component is designed for SigmaOS's rolling-release model — no release tags, deterministic state, and a hook protocol that lets the compositor and session manager react to theme changes without hard-coded coupling.

## How It Works

### Registry

Built-in themes are compiled directly into the library via `builtin_themes()` in `src/lib.rs`. Each entry is a `Theme` struct with five string fields plus a wallpaper `PathBuf`. There is no runtime config file to parse; the registry is immutable at run-time and tested for completeness by `all_builtin_themes_have_nonempty_fields`.

### Apply Sequence

When `sigmaos-theme apply tokyo-night` runs:

1. The slug `"tokyo-night"` is looked up in the in-memory registry. If absent, `ThemeError::NoSuchTheme` is returned immediately.
2. `~/.config/sigmaos/theme` is updated to a symlink pointing at the wallpaper path. The update is atomic: a sibling temp symlink is created, then `rename(2)` moves it over the target path.
3. If `SIGMAOS_THEME_APPLY_BIN` is set, that binary is called with the slug as the first argument. It is responsible for reloading GTK, the icon cache, the cursor, and signalling Hyprland. A non-zero exit raises `ThemeError::HookFailed`.
4. The active slug is written to `$XDG_STATE_HOME/sigmaos/theme.json` with mode 0600. The write uses the same atomic tmp-then-rename pattern.

### State Persistence

```
$XDG_STATE_HOME/sigmaos/theme.json   (default: ~/.local/state/sigmaos/theme.json)
```

Format: `{ "current": "<slug>" }` or `{ "current": null }`.

On startup `ThemeManager::new()` reads this file. If the recorded slug is not in the current registry (e.g. the theme was removed), the stale value is silently ignored — the manager starts with no active theme rather than failing.

### Logging

All internal operations emit `tracing` events. Set `SIGMAOS_LOG=debug` to see symlink writes, hook invocations, and state saves. The subscriber is initialised in `main.rs` using `tracing_subscriber::EnvFilter::from_env("SIGMAOS_LOG")` with a `warn` fallback when the variable is absent.

## API Surface

### Library (`sigmaos_theme`)

```rust
// ThemeManager — central struct
ThemeManager::new() -> Result<ThemeManager, ThemeError>
ThemeManager::with_state_path(PathBuf) -> Result<ThemeManager, ThemeError>
ThemeManager::list(&self) -> Vec<Theme>
ThemeManager::current(&self) -> Option<String>
ThemeManager::apply(&mut self, name: &str) -> Result<(), ThemeError>
ThemeManager::reset(&mut self) -> Result<(), ThemeError>

// Theme — data type (Serialize + Deserialize + Clone)
Theme { name, wallpaper, gtk_theme, icon_theme, cursor_theme, hyprland_colorscheme }

// ThemeError — typed error (thiserror-derived)
ThemeError::NoSuchTheme(String)
ThemeError::Io { path: PathBuf, source: io::Error }
ThemeError::Json(serde_json::Error)
ThemeError::HookFailed { status: i32, stderr: String }
```

### CLI (`sigmaos-theme`)

```
sigmaos-theme list
sigmaos-theme current
sigmaos-theme apply <slug>
sigmaos-theme reset
```

Exit codes: `0` on success, `1` on any error (message printed to stderr).

## Configuration Reference

| Environment variable | Default | Description |
|---|---|---|
| `SIGMAOS_LOG` | `warn` | Tracing filter string passed to `EnvFilter` |
| `SIGMAOS_WALLPAPER_DIR` | `/usr/share/sigmaos/wallpapers` | Base directory for wallpaper image paths |
| `SIGMAOS_THEME_APPLY_BIN` | *(none)* | Hook binary invoked after every `apply()` call |
| `XDG_STATE_HOME` | `~/.local/state` | XDG base dir for `sigmaos/theme.json` |

## Safety and Security

- `#![forbid(unsafe_code)]` is declared at both crate roots (`src/lib.rs` and `src/main.rs`).
- The state file is written with mode `0600` before the atomic rename, so other users on the same machine cannot read the active theme name.
- The hook binary path comes exclusively from an environment variable, never from user input or the state file, limiting injection surface.

## Testing

Tests live in `src/lib.rs` (unit + property) and `tests/integration_test.rs`. All tests use `tempfile::tempdir()` for isolation — no test reads or writes to `$HOME` or `$XDG_STATE_HOME`.

Coverage includes:
- All built-in theme names and non-empty fields
- `apply()` sets `current()` and writes valid state JSON
- State file is written with mode 0600
- `reset()` clears `current()` and writes `null` to state
- `load_state()` restores a known theme and silently ignores unknown ones
- Error display strings include the relevant name/status/message
- Property test: random lowercase strings that are not built-in names always return `NoSuchTheme`
- Property test: `Theme` round-trips through JSON without data loss

Run the full suite: `cargo test`

## Related Wiki Pages

- [Home](Home.md) — quick-start and env-var table
- [Architecture](Architecture.md) — module layout and cross-component Mermaid diagram
- [Theme-Reference](Theme-Reference.md) — all built-in themes and their field values
- [Development](Development.md) — contributor rules, AI-agent rules, and how to add a theme
