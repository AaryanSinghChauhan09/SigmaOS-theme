#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-theme — Wallust-style dynamic theme engine.
//!
//! Color model, built-in presets (Catppuccin/Tokyo Night/Nord/…), palette
//! application that renders CSS variables + hyprland colors, and theme
//! registry/cycling. Deterministic; a wallpaper-sampling backend (Wallust)
//! can replace preset selection later.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Parse "#rrggbb" or "rrggbb".
    pub fn from_hex(s: &str) -> Result<Self, ThemeError> {
        let h = s.trim().trim_start_matches('#');
        if h.len() != 6 {
            return Err(ThemeError::BadHex(s.into()));
        }
        let v = u32::from_str_radix(h, 16).map_err(|_| ThemeError::BadHex(s.into()))?;
        Ok(Self::rgb(
            ((v >> 16) & 0xff) as u8,
            ((v >> 8) & 0xff) as u8,
            (v & 0xff) as u8,
        ))
    }

    pub fn hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// Approximate xterm-256 color index (6x6x6 cube + grayscale fallback).
    pub fn ansi256(&self) -> u8 {
        let ri = (self.r as u16 * 5 / 255) as u8;
        let gi = (self.g as u16 * 5 / 255) as u8;
        let bi = (self.b as u16 * 5 / 255) as u8;
        16 + 36 * ri + 6 * gi + bi
    }

    /// Relative luminance 0.0–1.0 (for contrast decisions).
    pub fn luminance(&self) -> f32 {
        let f = |c: u8| {
            let c = c as f32 / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(self.r) + 0.7152 * f(self.g) + 0.0722 * f(self.b)
    }
    pub fn is_light(&self) -> bool {
        self.luminance() > 0.5
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.hex())
    }
}

/// Named palette slots every theme must provide.
pub const PALETTE_KEYS: &[&str] = &[
    "background",
    "foreground",
    "cursor",
    "selection",
    "primary",
    "secondary",
    "accent",
    "error",
    "warning",
    "success",
    "info",
    "surface0",
    "surface1",
    "surface2",
    "overlay0",
];

#[derive(Debug, Clone)]
pub struct Theme {
    pub name: String,
    pub variant: Variant,
    pub palette: BTreeMap<String, Color>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Dark,
    Light,
}

impl Variant {
    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
}

impl Theme {
    pub fn get(&self, key: &str) -> Option<Color> {
        self.palette.get(key).copied()
    }
    pub fn is_complete(&self) -> bool {
        PALETTE_KEYS.iter().all(|k| self.palette.contains_key(*k))
    }

    /// Render CSS custom properties (for waybar/rofi/gtk CSS).
    pub fn css_vars(&self) -> String {
        let mut s = String::from(":root {\n");
        for (k, c) in &self.palette {
            s.push_str(&format!("  --{k}: {};\n", c.hex()));
        }
        s.push_str("}\n");
        s
    }

    /// Render hyprland `col.*` color env lines.
    pub fn hyprland_colors(&self) -> String {
        let mut s = String::new();
        for (k, c) in &self.palette {
            s.push_str(&format!("col.{k} = {}\n", c.hex()));
        }
        s
    }

    /// 16-color terminal ANSI palette derived from theme slots.
    pub fn terminal_colors(&self) -> Vec<u8> {
        let pick = |k: &str, fb: Color| self.get(k).unwrap_or(fb);
        [
            pick("background", Color::rgb(0, 0, 0)),
            pick("surface0", Color::rgb(30, 30, 30)),
            pick("success", Color::rgb(80, 200, 120)),
            pick("warning", Color::rgb(220, 180, 60)),
            pick("error", Color::rgb(220, 80, 80)),
            pick("accent", Color::rgb(100, 140, 255)),
            pick("info", Color::rgb(80, 180, 220)),
            pick("overlay0", Color::rgb(120, 120, 120)),
            pick("foreground", Color::rgb(200, 200, 200)),
            pick("surface1", Color::rgb(60, 60, 60)),
            pick("surface2", Color::rgb(90, 90, 90)),
            pick("secondary", Color::rgb(140, 140, 140)),
            pick("primary", Color::rgb(180, 180, 180)),
            pick("selection", Color::rgb(60, 60, 120)),
            pick("cursor", Color::rgb(255, 255, 255)),
            pick("background", Color::rgb(0, 0, 0)),
        ]
        .iter()
        .map(|c| c.ansi256())
        .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThemeError {
    BadHex(String),
    EmptyName,
    DuplicateTheme(String),
    NoSuchTheme(String),
    IncompletePalette(String),
}

impl fmt::Display for ThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadHex(h) => write!(f, "bad hex color {h}"),
            Self::EmptyName => write!(f, "theme name must not be empty"),
            Self::DuplicateTheme(n) => write!(f, "duplicate theme {n}"),
            Self::NoSuchTheme(n) => write!(f, "no such theme {n}"),
            Self::IncompletePalette(n) => write!(f, "theme {n} missing palette keys"),
        }
    }
}
impl std::error::Error for ThemeError {}

/// Built-in presets (SigmaOS/Wallust defaults).
pub fn presets() -> Vec<Theme> {
    vec![
        Theme {
            name: "catppuccin-mocha".into(),
            variant: Variant::Dark,
            palette: [
                ("background", Color::rgb(30, 30, 46)),
                ("foreground", Color::rgb(205, 214, 244)),
                ("cursor", Color::rgb(245, 224, 220)),
                ("selection", Color::rgb(88, 91, 112)),
                ("primary", Color::rgb(137, 180, 250)),
                ("secondary", Color::rgb(203, 166, 247)),
                ("accent", Color::rgb(245, 194, 231)),
                ("error", Color::rgb(243, 139, 168)),
                ("warning", Color::rgb(250, 179, 135)),
                ("success", Color::rgb(166, 227, 161)),
                ("info", Color::rgb(137, 220, 235)),
                ("surface0", Color::rgb(49, 50, 68)),
                ("surface1", Color::rgb(69, 71, 90)),
                ("surface2", Color::rgb(88, 91, 112)),
                ("overlay0", Color::rgb(108, 112, 134)),
            ]
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect(),
        },
        Theme {
            name: "tokyo-night".into(),
            variant: Variant::Dark,
            palette: [
                ("background", Color::rgb(26, 27, 38)),
                ("foreground", Color::rgb(192, 202, 245)),
                ("cursor", Color::rgb(192, 202, 245)),
                ("selection", Color::rgb(40, 52, 87)),
                ("primary", Color::rgb(122, 162, 247)),
                ("secondary", Color::rgb(187, 154, 247)),
                ("accent", Color::rgb(125, 207, 255)),
                ("error", Color::rgb(247, 118, 142)),
                ("warning", Color::rgb(224, 175, 104)),
                ("success", Color::rgb(158, 206, 106)),
                ("info", Color::rgb(125, 207, 255)),
                ("surface0", Color::rgb(36, 40, 59)),
                ("surface1", Color::rgb(65, 72, 104)),
                ("surface2", Color::rgb(79, 87, 121)),
                ("overlay0", Color::rgb(86, 95, 137)),
            ]
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect(),
        },
        Theme {
            name: "nord".into(),
            variant: Variant::Dark,
            palette: [
                ("background", Color::rgb(46, 52, 64)),
                ("foreground", Color::rgb(216, 222, 233)),
                ("cursor", Color::rgb(216, 222, 233)),
                ("selection", Color::rgb(67, 76, 94)),
                ("primary", Color::rgb(136, 192, 208)),
                ("secondary", Color::rgb(129, 161, 193)),
                ("accent", Color::rgb(143, 188, 187)),
                ("error", Color::rgb(191, 97, 106)),
                ("warning", Color::rgb(208, 135, 112)),
                ("success", Color::rgb(163, 190, 140)),
                ("info", Color::rgb(94, 129, 172)),
                ("surface0", Color::rgb(59, 66, 82)),
                ("surface1", Color::rgb(67, 76, 94)),
                ("surface2", Color::rgb(76, 86, 106)),
                ("overlay0", Color::rgb(76, 86, 106)),
            ]
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect(),
        },
        Theme {
            name: "gruvbox-dark".into(),
            variant: Variant::Dark,
            palette: [
                ("background", Color::rgb(40, 40, 40)),
                ("foreground", Color::rgb(235, 219, 178)),
                ("cursor", Color::rgb(235, 219, 178)),
                ("selection", Color::rgb(80, 73, 69)),
                ("primary", Color::rgb(131, 165, 152)),
                ("secondary", Color::rgb(142, 192, 124)),
                ("accent", Color::rgb(211, 134, 155)),
                ("error", Color::rgb(251, 73, 52)),
                ("warning", Color::rgb(250, 189, 47)),
                ("success", Color::rgb(184, 187, 38)),
                ("info", Color::rgb(254, 128, 25)),
                ("surface0", Color::rgb(60, 56, 54)),
                ("surface1", Color::rgb(80, 73, 69)),
                ("surface2", Color::rgb(102, 92, 84)),
                ("overlay0", Color::rgb(124, 111, 100)),
            ]
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect(),
        },
        Theme {
            name: "catppuccin-latte".into(),
            variant: Variant::Light,
            palette: [
                ("background", Color::rgb(239, 241, 245)),
                ("foreground", Color::rgb(76, 79, 105)),
                ("cursor", Color::rgb(220, 138, 120)),
                ("selection", Color::rgb(172, 176, 190)),
                ("primary", Color::rgb(30, 102, 245)),
                ("secondary", Color::rgb(136, 57, 239)),
                ("accent", Color::rgb(234, 118, 203)),
                ("error", Color::rgb(210, 15, 57)),
                ("warning", Color::rgb(254, 100, 11)),
                ("success", Color::rgb(64, 160, 43)),
                ("info", Color::rgb(4, 165, 229)),
                ("surface0", Color::rgb(204, 208, 218)),
                ("surface1", Color::rgb(188, 192, 204)),
                ("surface2", Color::rgb(172, 176, 190)),
                ("overlay0", Color::rgb(156, 160, 176)),
            ]
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect(),
        },
    ]
}

pub struct SigmaOSTheme {
    themes: BTreeMap<String, Theme>,
    current: Option<String>,
}

impl SigmaOSTheme {
    pub fn new() -> Self {
        let mut themes = BTreeMap::new();
        for t in presets() {
            themes.insert(t.name.clone(), t);
        }
        Self {
            themes,
            current: None,
        }
    }

    pub fn register(&mut self, theme: Theme) -> Result<(), ThemeError> {
        if theme.name.trim().is_empty() {
            return Err(ThemeError::EmptyName);
        }
        if !theme.is_complete() {
            return Err(ThemeError::IncompletePalette(theme.name.clone()));
        }
        if self.themes.contains_key(&theme.name) {
            return Err(ThemeError::DuplicateTheme(theme.name));
        }
        self.themes.insert(theme.name.clone(), theme);
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&Theme> {
        self.themes.get(name)
    }
    pub fn themes(&self) -> impl Iterator<Item = &Theme> {
        self.themes.values()
    }
    pub fn current(&self) -> Option<&Theme> {
        self.current.as_ref().and_then(|n| self.themes.get(n))
    }

    /// Apply a theme by name; returns the rendered CSS for callers to write.
    pub fn apply(&mut self, name: &str) -> Result<String, ThemeError> {
        let t = self
            .themes
            .get(name)
            .ok_or_else(|| ThemeError::NoSuchTheme(name.into()))?;
        self.current = Some(name.into());
        Ok(t.css_vars())
    }

    /// Cycle to next theme (sorted order); returns new current name.
    pub fn cycle(&mut self) -> Option<String> {
        if self.themes.is_empty() {
            return None;
        }
        let names: Vec<&String> = self.themes.keys().collect();
        let next = match &self.current {
            None => names[0].clone(),
            Some(cur) => {
                let i = names.iter().position(|n| *n == cur).unwrap_or(0);
                names[(i + 1) % names.len()].clone()
            }
        };
        self.current = Some(next.clone());
        Some(next)
    }

    /// Persist the current theme name to a state file.
    pub fn save_state(&self, path: &std::path::Path) -> Result<(), String> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        match &self.current {
            Some(n) => std::fs::write(path, format!("{n}\n")).map_err(|e| e.to_string()),
            None => std::fs::write(path, "").map_err(|e| e.to_string()),
        }
    }

    /// Restore current theme from a state file (no-op if missing/unknown).
    pub fn load_state(&mut self, path: &std::path::Path) {
        if let Ok(txt) = std::fs::read_to_string(path) {
            let name = txt.trim();
            if self.themes.contains_key(name) {
                self.current = Some(name.to_string());
            }
        }
    }

    /// Default state path.
    pub fn state_path() -> std::path::PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_THEME_FILE") {
            return std::path::PathBuf::from(p);
        }
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
        std::path::PathBuf::from(home).join(".config/sigmaos/theme")
    }

    pub fn status_line(&self) -> String {
        match self.current() {
            Some(t) => format!(
                "theme={} variant={} colors={}",
                t.name,
                t.variant.label(),
                t.palette.len()
            ),
            None => "theme=<none>".into(),
        }
    }
}

impl Default for SigmaOSTheme {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_parse_and_hex() {
        let c = Color::from_hex("#89b4fa").unwrap();
        assert_eq!(c.hex(), "#89b4fa");
        assert_eq!(Color::from_hex("ff0000").unwrap().r, 255);
        assert!(Color::from_hex("xyz").is_err());
        assert!(Color::from_hex("#12345").is_err());
    }

    #[test]
    fn luminance_and_ansi() {
        assert!(Color::rgb(255, 255, 255).is_light());
        assert!(!Color::rgb(0, 0, 0).is_light());
        assert!(Color::rgb(255, 0, 0).ansi256() <= 231);
    }

    #[test]
    fn presets_complete() {
        let p = presets();
        assert!(p.len() >= 4);
        for t in &p {
            assert!(t.is_complete(), "{} incomplete", t.name);
        }
    }

    #[test]
    fn registry_apply_cycle() {
        let mut m = SigmaOSTheme::new();
        assert!(m.apply("catppuccin-mocha").is_ok());
        assert_eq!(m.current().unwrap().name, "catppuccin-mocha");
        assert!(m.status_line().contains("catppuccin-mocha"));
        let next = m.cycle().unwrap();
        assert_ne!(next, "catppuccin-mocha");
        assert!(m.apply("nope").is_err());
    }

    #[test]
    fn css_and_hyprland_render() {
        let m = SigmaOSTheme::new();
        let t = m.get("nord").unwrap();
        let css = t.css_vars();
        assert!(css.contains("--background: #2e3440;"));
        let hyp = t.hyprland_colors();
        assert!(hyp.contains("col.background = #2e3440"));
        assert_eq!(t.terminal_colors().len(), 16);
    }

    #[test]
    fn register_validation() {
        let mut m = SigmaOSTheme::new();
        assert!(m
            .register(Theme {
                name: " ".into(),
                variant: Variant::Dark,
                palette: BTreeMap::new()
            })
            .is_err());
        // duplicate of built-in
        let dup = presets()[0].clone();
        assert!(m.register(dup).is_err());
        // incomplete palette
        let inc = Theme {
            name: "bad".into(),
            variant: Variant::Dark,
            palette: BTreeMap::new(),
        };
        assert!(m.register(inc).is_err());
    }

    #[test]
    fn custom_theme_register() {
        let mut m = SigmaOSTheme::new();
        let mut pal = BTreeMap::new();
        for k in PALETTE_KEYS {
            pal.insert(k.to_string(), Color::rgb(10, 20, 30));
        }
        let t = Theme {
            name: "custom".into(),
            variant: Variant::Dark,
            palette: pal,
        };
        m.register(t).unwrap();
        assert!(m.get("custom").is_some());
        assert_eq!(m.themes().count(), presets().len() + 1);
    }

    #[test]
    fn state_save_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("sigmaos-theme-test-{}", std::process::id()));
        let path = dir.join("theme");
        let mut m = SigmaOSTheme::new();
        m.apply("nord").unwrap();
        m.save_state(&path).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap().trim(), "nord");

        let mut m2 = SigmaOSTheme::new();
        m2.load_state(&path);
        assert_eq!(m2.current().unwrap().name, "nord");

        // Unknown theme name in state file is ignored.
        std::fs::write(&path, "does-not-exist\n").unwrap();
        let mut m3 = SigmaOSTheme::new();
        m3.load_state(&path);
        assert!(m3.current().is_none());

        // Missing file is a no-op.
        m3.load_state(&dir.join("missing"));
        assert!(m3.current().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cycle_wraps_around() {
        let mut m = SigmaOSTheme::new();
        let n = m.themes().count();
        // Cycle through all themes; the last cycle must return to the first.
        let first = m.cycle().unwrap();
        for _ in 1..n {
            m.cycle();
        }
        assert_eq!(m.cycle().unwrap(), first);
    }

    #[test]
    fn terminal_colors_use_fallbacks() {
        // An empty palette exercises every unwrap_or fallback branch.
        let t = Theme {
            name: "min".into(),
            variant: Variant::Dark,
            palette: BTreeMap::new(),
        };
        assert_eq!(t.terminal_colors().len(), 16);
    }
}
