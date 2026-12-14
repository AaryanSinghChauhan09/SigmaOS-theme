# Architecture

## Component responsibility

SigmaOS-theme owns the theme selection lifecycle:

1. **Registry** — built-in themes are compiled in; custom ones can be added via `ThemeManager::register` (future).
2. **Apply** — writes an atomic symlink at `~/.config/sigmaos/theme` pointing to the wallpaper, then runs the optional `SIGMAOS_THEME_APPLY_BIN` hook.
3. **State** — persists the active theme name to `$XDG_STATE_HOME/sigmaos/theme.json` (mode 0600, written atomically via rename).

## Module layout

```
sigmaos-theme/
├── src/
│   ├── lib.rs      ThemeManager, Theme, ThemeError, builtin_themes()
│   └── main.rs     CLI binary (list / apply / current / reset)
├── tests/
│   └── integration_test.rs
├── wiki/           (this directory)
├── .github/workflows/ci.yml
├── COMPONENT.toml
├── CHANGELOG.md
└── Cargo.toml
```

## Cross-component diagram

```mermaid
graph TD
    ISO["SigmaOS-ISO"] -->|"consumes theme names"| THEME["SigmaOS-theme"]
    FIRSTBOOT["SigmaOS-first-boot"] -->|"calls apply on first run"| THEME
    THEME -->|"reads/writes config"| CONFIG["SigmaOS-config-system"]
    THEME -->|"writes symlink"| FS["~/.config/sigmaos/theme"]
    THEME -->|"calls hook"| HOOK["SIGMAOS_THEME_APPLY_BIN"]
    HOOK -->|"reloads"| HYPRLAND["Hyprland / GTK / Cursors"]
```

## Apply flow

```
sigmaos-theme apply <name>
        │
        ▼
  validate name exists
        │
        ▼
  write ~/.config/sigmaos/theme  (atomic symlink → wallpaper)
        │
        ▼
  run $SIGMAOS_THEME_APPLY_BIN <name>  (if set)
        │
        ▼
  persist $XDG_STATE_HOME/sigmaos/theme.json  (atomic rename, mode 0600)
```

## Error handling

All errors are expressed as `ThemeError`, a `thiserror`-derived enum:

| Variant | Meaning |
|---|---|
| `NoSuchTheme(name)` | Theme name not in registry |
| `Io { path, source }` | File-system operation failed |
| `Json(source)` | State file is not valid JSON |
| `HookFailed { status, stderr }` | Hook exited non-zero |
