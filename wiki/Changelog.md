# Changelog

This page mirrors [CHANGELOG.md](../CHANGELOG.md) for wiki readers.

## [Unreleased]

### Added
- `ThemeManager` struct with `new()`, `with_state_path()`, `list()`, `current()`, `apply()`, `reset()`.
- `Theme` struct: `name`, `wallpaper`, `gtk_theme`, `icon_theme`, `cursor_theme`, `hyprland_colorscheme`.
- Three built-in themes: `tokyo-night`, `catppuccin`, `gruvbox` matching `swappable.toml`.
- State persisted atomically to `$XDG_STATE_HOME/sigmaos/theme.json` (mode 0600).
- Apply mechanism: atomic symlink `~/.config/sigmaos/theme` → wallpaper + `SIGMAOS_THEME_APPLY_BIN` hook.
- `tracing` / `SIGMAOS_LOG` for structured logging.
- Typed `ThemeError` via `thiserror`.
- CLI `sigmaos-theme` with subcommands: `list`, `apply <name>`, `current`, `reset`.
- 14 unit tests, 8 integration tests, 2 property tests, 1 doc-test (23 total).
- CI pipeline: fmt → clippy → build → test.
- `COMPONENT.toml` with `consumed_by`/`consumes` cross-references.
- Wiki: Home, Architecture, Development, Theme-Reference, Changelog.
- `#![forbid(unsafe_code)]` at crate roots.

## [0.1.0] - 2026-12-02

### Added
- Initial SigmaOS-theme component (Wallust-style color engine, palette presets).
