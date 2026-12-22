//! Overlay design tokens (dark + light) and OS light/dark detection.
//! Warm neutrals (charcoal / ivory) with one desaturated slate accent;
//! flat surfaces, a whisper of shadow, small consistent radii at the
//! call sites. Text and muted text keep at least 4.5:1 on the surface.

use crate::config::{self, Config};
use crate::uifb::C4;

/// `0xRRGGBB` at `pct10` tenths of a percent opacity (960 = 96 %).
pub const fn rgba(hex: u32, pct10: u32) -> C4 {
    C4::new(
        (hex >> 16) as u8,
        (hex >> 8) as u8,
        hex as u8,
        ((pct10 * 255 + 500) / 1000) as u8,
    )
}

const fn rgb(hex: u32) -> C4 {
    rgba(hex, 1000)
}

/// Shadow layers as (y offset, spread) in logical px; index 0 is the contact
/// shadow, 3 the ambient one. Draw 3 → 0.
pub const SHADOW: [(f32, f32); 4] = [(1.0, 0.0), (2.0, 1.0), (4.0, 3.0), (7.0, 5.0)];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub dark: bool,
    pub surface: C4,
    pub border: C4,
    pub separator: C4,
    pub icon: C4,
    pub icon_hover: C4,
    pub bg_hover: C4,
    pub bg_pressed: C4,
    /// Recessed fill of input fields (text field, dropdown, shortcut box).
    pub field_bg: C4,
    pub text: C4,
    pub text_muted: C4,
    pub accent: C4,
    pub accent_bg: C4,
    pub accent_bg_hover: C4,
    pub accent_ring: C4,
    pub accent_fg: C4,
    pub tooltip_bg: C4,
    pub tooltip_text: C4,
    pub key_bg: C4,
    pub key_text: C4,
    pub danger_bg: C4,
    pub danger_fg: C4,
    pub success: C4,
    pub error: C4,
    pub dim: C4,
    pub rim: C4,
    pub sel_outer: C4,
    pub sel_inner: C4,
    pub handle_halo: C4,
    pub shadow: [C4; 4],
}

pub const DARK: Theme = Theme {
    dark: true,
    surface: rgba(0x201D1A, 960),
    border: rgba(0xFFFFFF, 80),
    separator: rgba(0xFFFFFF, 90),
    icon: rgb(0xA8A29A),
    icon_hover: rgb(0xF3EFE8),
    bg_hover: rgba(0xFFFFFF, 55),
    bg_pressed: rgba(0xFFFFFF, 100),
    field_bg: rgba(0x000000, 200),
    text: rgb(0xF3EFE8),
    text_muted: rgb(0xA39C92),
    accent: rgb(0x93A5C4),
    accent_bg: rgba(0x93A5C4, 180),
    accent_bg_hover: rgba(0x93A5C4, 240),
    accent_ring: rgba(0x93A5C4, 300),
    accent_fg: rgb(0xB9C6DE),
    tooltip_bg: rgba(0x171410, 970),
    tooltip_text: rgb(0xF3EFE8),
    key_bg: rgba(0xFFFFFF, 130),
    key_text: rgb(0xCFC9BE),
    danger_bg: rgba(0xE5736B, 150),
    danger_fg: rgb(0xFF9D94),
    success: rgb(0x6FBF92),
    error: rgb(0xF08A80),
    dim: rgba(0x0D0B09, 580),
    rim: rgba(0xFFFFFF, 200),
    sel_outer: rgba(0x000000, 400),
    sel_inner: rgba(0x000000, 280),
    handle_halo: rgba(0x000000, 450),
    shadow: [
        rgba(0x000000, 200),
        rgba(0x000000, 100),
        rgba(0x000000, 50),
        rgba(0x000000, 25),
    ],
};

pub const LIGHT: Theme = Theme {
    dark: false,
    surface: rgba(0xFBF8F2, 970),
    border: rgba(0x000000, 75),
    separator: rgba(0x000000, 90),
    icon: rgb(0x5F5A52),
    icon_hover: rgb(0x211D18),
    bg_hover: rgba(0x000000, 50),
    bg_pressed: rgba(0x000000, 90),
    field_bg: rgb(0xFFFFFF),
    text: rgb(0x211D18),
    text_muted: rgb(0x6E675D),
    accent: rgb(0x4E6390),
    accent_bg: rgba(0x4E6390, 110),
    accent_bg_hover: rgba(0x4E6390, 170),
    accent_ring: rgba(0x4E6390, 320),
    accent_fg: rgb(0x3E5178),
    tooltip_bg: rgba(0x211D18, 970),
    tooltip_text: rgb(0xF3EFE8),
    key_bg: rgba(0xFFFFFF, 140),
    key_text: rgb(0xCFC9BE),
    danger_bg: rgba(0xC0392B, 90),
    danger_fg: rgb(0xB3261E),
    success: rgb(0x2E7D52),
    error: rgb(0xC0392B),
    dim: rgba(0x0D0B09, 460),
    rim: rgba(0x000000, 170),
    sel_outer: rgba(0xFFFFFF, 550),
    sel_inner: rgba(0xFFFFFF, 350),
    handle_halo: rgba(0x000000, 450),
    shadow: [
        rgba(0x000000, 100),
        rgba(0x000000, 60),
        rgba(0x000000, 30),
        rgba(0x000000, 15),
    ],
};

impl Theme {
    /// Replace the accent and re-derive its tints (spec: 18/24/30 % dark,
    /// 12/18/32 % light).
    pub fn with_accent(mut self, c: C4) -> Self {
        let (bg, hover, ring) = if self.dark { (180, 240, 300) } else { (120, 180, 320) };
        let tint = |pct10: u32| C4 {
            a: ((pct10 * 255 + 500) / 1000) as u8,
            ..c
        };
        self.accent = c;
        self.accent_bg = tint(bg);
        self.accent_bg_hover = tint(hover);
        self.accent_ring = tint(ring);
        self.accent_fg = c;
        self
    }

    /// Dim opacity for the configured `contrast_opacity` (default 148 = 58 %);
    /// the light theme dims 46/58 as much so the light bar still floats.
    pub fn dim_alpha(&self, cfg_opacity: u8) -> u8 {
        if self.dark {
            cfg_opacity
        } else {
            (cfg_opacity as u32 * 46 / 58) as u8
        }
    }
}

/// Theme for this capture: config `theme` first, then the OS setting.
pub fn resolve(cfg: &Config) -> Theme {
    resolve_with(cfg, os_prefers_dark)
}

pub fn resolve_with(cfg: &Config, probe: impl FnOnce() -> Option<bool>) -> Theme {
    let dark = match cfg.theme.trim().to_ascii_lowercase().as_str() {
        "dark" => true,
        "light" => false,
        _ => probe().unwrap_or(true),
    };
    let base = if dark { DARK } else { LIGHT };
    match config::parse_color(&cfg.ui_color) {
        Some((r, g, b, _)) => {
            let c = C4::rgb(r, g, b);
            // The Settings swatches have their own light-theme shade.
            let c = match ACCENTS.iter().find(|a| a.1 == c) {
                Some(a) if !dark => a.2,
                _ => c,
            };
            base.with_accent(c)
        }
        None => base,
    }
}

/// The accent swatches of Settings → General: (name, `ui_color` / dark
/// shade, light-theme shade), kept desaturated like the theme's own
/// slate accent (`ui_color` empty).
pub const ACCENTS: [(&str, C4, C4); 2] = [("Teal", rgb(0x7FB3AC), rgb(0x2F7A72)), ("Amber", rgb(0xD9A05B), rgb(0x9A621F))]; // (the names are ids)

#[cfg(windows)]
fn os_prefers_dark() -> Option<bool> {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::w;
    let mut val: u32 = 1;
    let mut len = std::mem::size_of::<u32>() as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut val).cast()),
            Some(&raw mut len),
        )
    };
    rc.is_ok().then_some(val == 0)
}

#[cfg(target_os = "macos")]
fn os_prefers_dark() -> Option<bool> {
    use crate::wind::{msg0, msg1, ns_string, objc_cls, objc_sel};
    use std::ffi::{CStr, c_char, c_void};
    // NSUserDefaults (not the `defaults` tool) so this works in the App Sandbox.
    unsafe {
        let defaults: *mut c_void =
            msg0(objc_cls(c"NSUserDefaults"), objc_sel(c"standardUserDefaults"));
        if defaults.is_null() {
            return None;
        }
        let v: *mut c_void = msg1(
            defaults,
            objc_sel(c"stringForKey:"),
            ns_string("AppleInterfaceStyle"),
        );
        if v.is_null() {
            return Some(false); // key absent = light mode
        }
        let p: *const c_char = msg0(v, objc_sel(c"UTF8String"));
        if p.is_null() {
            return Some(false);
        }
        Some(parse_macos_style(true, &CStr::from_ptr(p).to_string_lossy()))
    }
}

#[cfg(target_os = "linux")]
fn os_prefers_dark() -> Option<bool> {
    let out = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "color-scheme"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_gsettings(&String::from_utf8_lossy(&out.stdout))
}

/// `AppleInterfaceStyle` is "Dark" in dark mode and absent in light mode.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn parse_macos_style(present: bool, value: &str) -> bool {
    present && value.trim() == "Dark"
}

/// `gsettings get org.gnome.desktop.interface color-scheme` output.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn parse_gsettings(stdout: &str) -> Option<bool> {
    match stdout.trim().trim_matches('\'') {
        "prefer-dark" => Some(true),
        "default" | "prefer-light" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::uifb::C4;

    fn cfg(theme: &str, ui: &str) -> Config {
        Config {
            theme: theme.into(),
            ui_color: ui.into(),
            ..Config::default()
        }
    }

    #[test]
    fn percent_alpha_rounds() {
        assert_eq!(rgba(0x201D1A, 960).a, 245);
        assert_eq!(rgba(0, 25).a, 6);
        assert_eq!(rgba(0xABCDEF, 1000), C4::rgb(0xAB, 0xCD, 0xEF));
    }

    #[test]
    fn explicit_mode_beats_os() {
        assert!(!resolve_with(&cfg("light", ""), || Some(true)).dark);
        assert!(resolve_with(&cfg("dark", ""), || Some(false)).dark);
    }

    #[test]
    fn auto_follows_os_and_defaults_dark() {
        assert!(!resolve_with(&cfg("auto", ""), || Some(false)).dark);
        assert!(resolve_with(&cfg("auto", ""), || None).dark);
        assert!(resolve_with(&cfg("bogus", ""), || None).dark);
    }

    #[test]
    fn default_accent_is_desaturated_slate() {
        assert_eq!(resolve_with(&cfg("dark", ""), || None).accent, C4::rgb(0x93, 0xA5, 0xC4));
        assert_eq!(resolve_with(&cfg("light", ""), || None).accent, C4::rgb(0x4E, 0x63, 0x90));
    }

    #[test]
    fn accent_swatches_have_a_light_shade() {
        let teal = Config { ui_color: "#7fb3ac".into(), theme: "dark".into(), ..Config::default() };
        assert_eq!(resolve(&teal).accent, C4::rgb(0x7F, 0xB3, 0xAC));
        let light = Config { theme: "light".into(), ..teal.clone() };
        assert_eq!(resolve(&light).accent, C4::rgb(0x2F, 0x7A, 0x72));
        let other = Config { ui_color: "#123456".into(), theme: "light".into(), ..Config::default() };
        assert_eq!(resolve(&other).accent, C4::rgb(0x12, 0x34, 0x56), "a custom color is used as is");
    }

    #[test]
    fn ui_color_overrides_accent_and_tints() {
        let t = resolve_with(&cfg("dark", "#00ff00"), || None);
        assert_eq!(t.accent, C4::rgb(0, 255, 0));
        assert_eq!(t.accent_fg, C4::rgb(0, 255, 0));
        assert_eq!(t.accent_bg, C4::new(0, 255, 0, 46));
        assert_eq!(t.accent_ring, C4::new(0, 255, 0, 77));
    }

    #[test]
    fn light_dim_is_lighter() {
        assert_eq!(DARK.dim_alpha(148), 148);
        assert_eq!(LIGHT.dim_alpha(148), 117);
    }

    #[test]
    fn os_output_parsing() {
        assert_eq!(parse_gsettings("'prefer-dark'\n"), Some(true));
        assert_eq!(parse_gsettings("'default'"), Some(false));
        assert_eq!(parse_gsettings("weird"), None);
        assert!(parse_macos_style(true, "Dark"));
        assert!(!parse_macos_style(false, ""));
    }
}
