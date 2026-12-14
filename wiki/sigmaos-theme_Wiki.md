# SigmaOS-theme Component Wiki

## Overview

SigmaOS-theme is the desktop theme manager for SigmaOS. It provides a Rust library and CLI binary that apply, list, and persist complete desktop themes across the GTK, icon, cursor, and Hyprland color-scheme layers.

A "theme" in SigmaOS-theme is a named bundle of four settings plus a wallpaper path. Applying a theme in one command changes all five things atomically: an atomic symlink at `~/.config/sigmaos/theme` points to the wallpaper, the optional `SIGMAOS_THEME_APPLY_BIN` hook receives the theme slug and reloads GTK/Hyprland, and the active name is written to a 0600 JSON state file so it survives reboots.

## Architecture

SigmaOS-theme has two crate targets sharing the same source tree:

- **`sigmaos_theme` (lib)** — `src/lib.rs`. Contains `ThemeManager`, the `Theme` struct, `ThemeError`, and `builtin_themes()`. This is the API surface consumed by SigmaOS-ISO and SigmaOS-first-boot.
- **`sigmaos-theme` (bin)** — `src/main.rs`. Thin CLI wrapper around `ThemeManager`. Initialises `tracing` from `SIGMAOS_LOG` before delegating to the library.

### Component Responsibilities

| Layer | Owner |
|---|---|
| Theme registry (compile-time built-ins) | `builtin_themes()` in `src/lib.rs` |
| Apply flow (symlink + hook + state) | `ThemeManager::apply()` |
| State persistence (atomic rename, 0600) | `ThemeManager::save_state()` / `load_state()` |
| CLI parsing | `main.rs` `run()` |

### Cross-Component Integration

SigmaOS-theme is consumed by two components:
- **SigmaOS-ISO**: reads theme slugs from `swappable.toml` to decide which wallpapers and GTK packages to include in the image.
- **SigmaOS-first-boot**: calls `sigmaos-theme apply <slug>` on first login to apply the user's chosen theme.

SigmaOS-theme itself reads from:
- **SigmaOS-config-system**: provides `$XDG_STATE_HOME` and `$SIGMAOS_WALLPAPER_DIR` via the shared SigmaOS environment contract.

## Public API

### `ThemeManager`

```rust
// Create with default state path ($XDG_STATE_HOME/sigmaos/theme.json)
let mut mgr = ThemeManager::new()?;

// Create with a custom state path (useful in tests)
let mut mgr = ThemeManager::with_state_path(PathBuf::from("/tmp/test.json"))?;

// List all registered themes
let themes: Vec<Theme> = mgr.list();

// Get the currently active theme slug (None if none applied)
let name: Option<String> = mgr.current();

// Apply a theme by slug
mgr.apply("catppuccin")?;

// Remove the active theme (deletes symlink, clears state)
mgr.reset()?;
```

### `Theme` struct fields

| Field | Type | Description |
|---|---|---|
| `name` | `String` | Unique slug, e.g. `"tokyo-night"` |
| `wallpaper` | `PathBuf` | Absolute path to the wallpaper image |
| `gtk_theme` | `String` | GTK 3/4 theme package name |
| `icon_theme` | `String` | Icon theme name |
| `cursor_theme` | `String` | X/Wayland cursor theme name |
| `hyprland_colorscheme` | `String` | Identifier passed to `SIGMAOS_THEME_APPLY_BIN` |

### `ThemeError` variants

| Variant | Trigger |
|---|---|
| `NoSuchTheme(name)` | `apply()` called with an unregistered slug |
| `Io { path, source }` | File-system operation failed |
| `Json(source)` | State file contains invalid JSON |
| `HookFailed { status, stderr }` | `SIGMAOS_THEME_APPLY_BIN` exited non-zero |

## Configuration via Environment Variables

| Variable | Default | Purpose |
|---|---|---|
| `SIGMAOS_LOG` | `warn` | Tracing log level (`error`/`warn`/`info`/`debug`/`trace`) |
| `SIGMAOS_WALLPAPER_DIR` | `/usr/share/sigmaos/wallpapers` | Directory containing wallpaper images |
| `SIGMAOS_THEME_APPLY_BIN` | *(unset = no-op)* | Hook script called as `<bin> <theme-slug>` after applying |
| `XDG_STATE_HOME` | `~/.local/state` | Base directory for the state JSON file |

## Built-in Themes

| Slug | GTK Theme | Icon Theme | Cursor Theme |
|---|---|---|---|
| `tokyo-night` | `Tokyonight-Dark-BL` | `Papirus-Dark` | `Bibata-Modern-Classic` |
| `catppuccin` | `Catppuccin-Mocha-Standard-Blue-Dark` | `Papirus-Dark` | `Catppuccin-Mocha-Dark-Cursors` |
| `gruvbox` | `Gruvbox-Dark-BL` | `Papirus-Dark` | `Bibata-Modern-Amber` |

## State File Format

```json
{ "current": "tokyo-night" }
```

Written atomically to `$XDG_STATE_HOME/sigmaos/theme.json` with permissions `0600`. The file is optional — a missing file means no active theme.

## Apply Flow

```
sigmaos-theme apply <slug>
  1. Validate slug against registry → NoSuchTheme if absent
  2. Atomically write ~/.config/sigmaos/theme → wallpaper path (tmp symlink + rename)
  3. Run $SIGMAOS_THEME_APPLY_BIN <slug> (if set) → HookFailed on non-zero exit
  4. Persist { "current": "<slug>" } to state file (atomic rename, mode 0600)
```

## Development

See [Development.md](Development.md) for contributor rules, including the AI-agent rules that govern automated changes in this repository.

To add a new theme, follow the steps in [Development.md § Adding a new theme](Development.md#adding-a-new-theme).
