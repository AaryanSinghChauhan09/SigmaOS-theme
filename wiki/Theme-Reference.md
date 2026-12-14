# Theme Reference

All built-in SigmaOS themes and their settings.

## Built-in themes

| Slug | Wallpaper | GTK Theme | Icon Theme | Cursor Theme | Hyprland Colorscheme |
|---|---|---|---|---|---|
| `tokyo-night` | `tokyo-night.jpg` | `Tokyonight-Dark-BL` | `Papirus-Dark` | `Bibata-Modern-Classic` | `tokyo-night` |
| `catppuccin` | `catppuccin.jpg` | `Catppuccin-Mocha-Standard-Blue-Dark` | `Papirus-Dark` | `Catppuccin-Mocha-Dark-Cursors` | `catppuccin` |
| `gruvbox` | `gruvbox.jpg` | `Gruvbox-Dark-BL` | `Papirus-Dark` | `Bibata-Modern-Amber` | `gruvbox` |

Wallpaper paths are resolved under `$SIGMAOS_WALLPAPER_DIR`
(default: `/usr/share/sigmaos/wallpapers`).

## Theme fields

| Field | Type | Description |
|---|---|---|
| `name` | `String` | Unique slug used in CLI commands |
| `wallpaper` | `PathBuf` | Absolute path to the wallpaper image |
| `gtk_theme` | `String` | GTK 3/4 theme package name |
| `icon_theme` | `String` | Icon theme name |
| `cursor_theme` | `String` | X/Wayland cursor theme name |
| `hyprland_colorscheme` | `String` | Identifier passed to the Hyprland colorscheme hook |

## Relationship to swappable.toml

The three slugs above (`tokyo-night`, `catppuccin`, `gruvbox`) match the
`swappable.toml` entries in SigmaOS-ISO, allowing the ISO builder and the
first-boot wizard to reference theme names consistently across components.

## Adding a theme

See [Development → Adding a new theme](Development.md#adding-a-new-theme).
