# SigmaOS-theme Wiki

SigmaOS-theme is the desktop theme manager for SigmaOS. It applies, lists, and persists themes that control the wallpaper, GTK style, icon set, cursor, and Hyprland color scheme.

## Contents

- [Architecture](Architecture.md) — component structure and cross-component diagram
- [Development](Development.md) — AI-agent rules and contribution guidelines
- [Theme-Reference](Theme-Reference.md) — all built-in themes and their settings
- [Changelog](Changelog.md) — rolling-release change history

## Quick start

```bash
# List available themes
sigmaos-theme list

# Apply a theme
sigmaos-theme apply tokyo-night

# Check the active theme
sigmaos-theme current

# Remove the active theme
sigmaos-theme reset
```

## Env-var overrides

| Variable | Purpose | Default |
|---|---|---|
| `SIGMAOS_LOG` | Tracing log level (`error`/`warn`/`info`/`debug`/`trace`) | `warn` |
| `SIGMAOS_WALLPAPER_DIR` | Directory containing wallpaper images | `/usr/share/sigmaos/wallpapers` |
| `SIGMAOS_THEME_APPLY_BIN` | Hook script called with the theme name after applying | *(none)* |
| `XDG_STATE_HOME` | Base directory for state files | `~/.local/state` |

## State file

Active theme is persisted atomically to `$XDG_STATE_HOME/sigmaos/theme.json` with
permissions `0600`.  Format:

```json
{
  "current": "tokyo-night"
}
```
