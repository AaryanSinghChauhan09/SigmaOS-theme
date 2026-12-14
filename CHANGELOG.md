# Changelog

All notable changes to SigmaOS-theme are documented here.
This project follows a **rolling-release model** — no release tags are created.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed
- Wiki: replaced template filler in `sigmaos-theme_Wiki.md` and `theme_Wiki.md` with real, specific content covering API surface, configuration, apply flow, and cross-component integration.
- CI: moved `cargo-audit` install before the Cargo cache block (using `taiki-e/install-action`) and relocated the audit step before build/test so an advisory blocks CI before wasting compute on the full build.

## [0.1.0] - 2026-12-02

### Added
- `ThemeManager` struct with `new()`, `with_state_path()`, `list()`, `current()`, `apply()`, `reset()`.
- `Theme` struct with `name`, `wallpaper`, `gtk_theme`, `icon_theme`, `cursor_theme`, `hyprland_colorscheme`.
- Three built-in themes: `tokyo-night`, `catppuccin`, `gruvbox` matching `swappable.toml`.
- State persisted atomically to `$XDG_STATE_HOME/sigmaos/theme.json` with mode 0600.
- Apply mechanism: atomic symlink `~/.config/sigmaos/theme` → wallpaper + `SIGMAOS_THEME_APPLY_BIN` hook.
- `tracing`/`SIGMAOS_LOG` for structured logging.
- Typed `ThemeError` via `thiserror`.
- CLI binary `sigmaos-theme` with subcommands: `list`, `apply <name>`, `current`, `reset`.
- 14 unit tests, 8 integration tests, 2 property tests (proptest), 1 doc-test.
- CI pipeline: fmt → clippy → build → test.
- `COMPONENT.toml` with `consumed_by`/`consumes` cross-references.
- Wiki: Home, Architecture, Development, Theme-Reference, Changelog.
- `#![forbid(unsafe_code)]` at crate roots.
- `SIGMAOS_WALLPAPER_DIR` and `SIGMAOS_THEME_APPLY_BIN` env-var overrides.
- Initial SigmaOS-theme component (Wallust-style color engine, palette presets).
