//! Platform glass material selection and floating surface class recipes.

use nsh_core::{
    platform::Idiom,
    prelude::{PropEnum, idiom, os_version, platform_name, try_os},
};

use crate::runtime::{active_color_class, active_glass_blur};
use crate::tokens::ColorProperty;

/// Surface material selected for `Button(variant = "floating")`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum GlassMaterial {
    /// Apple system Liquid Glass (iOS 26+ / macOS 26+).
    Native,
    /// Platform backdrop blur (Android 12+, earlier Apple, Windows, Web).
    Blur,
    /// Opaque `bg-card` fallback (Linux, terminals, Android <= API 30, or `glass-blur <= 0`).
    #[default]
    Solid,
}

impl GlassMaterial {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::Blur => "blur",
            Self::Solid => "solid",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "native" => Some(Self::Native),
            "blur" => Some(Self::Blur),
            "solid" => Some(Self::Solid),
            _ => None,
        }
    }
}

/// Returns `true` when `value` is a finite positive number.
pub fn is_positive_blur(value: Option<f64>) -> bool {
    matches!(value, Some(v) if v.is_finite() && v > 0.0)
}

/// Parses the leading integer version number from a platform version string (e.g. `"26.1"` -> `Some(26)`).
pub fn parse_major_version(version: &str) -> Option<u16> {
    let trimmed = version.trim();
    let digits_len = trimmed
        .bytes()
        .take_while(|b| b.is_ascii_digit())
        .count();
    if digits_len == 0 {
        return None;
    }
    trimmed[..digits_len].parse::<u16>().ok()
}

/// Selects the floating glass material for an explicit platform target and `glass-blur` value.
pub fn glass_material_for(
    platform: &str,
    version_major: Option<u16>,
    is_terminal: bool,
    blur: Option<f64>,
) -> GlassMaterial {
    if !is_positive_blur(blur) || is_terminal {
        return GlassMaterial::Solid;
    }
    match platform {
        "ios" | "macos" => {
            if version_major.is_some_and(|major| major >= 26) {
                GlassMaterial::Native
            } else {
                GlassMaterial::Blur
            }
        }
        "android" => {
            if version_major.is_some_and(|major| major >= 31) {
                GlassMaterial::Blur
            } else {
                GlassMaterial::Solid
            }
        }
        "web" | "windows" => GlassMaterial::Blur,
        _ => GlassMaterial::Solid,
    }
}

/// Selects the floating glass material for the currently running NSH runtime and active theme.
pub fn current_glass_material() -> GlassMaterial {
    if try_os().is_none() {
        return GlassMaterial::Solid;
    }
    let name = platform_name();
    let (major, _) = os_version();
    let is_terminal = idiom() == Idiom::Terminal;
    let blur = active_glass_blur().map(f64::from);
    glass_material_for(name, Some(major), is_terminal, blur)
}

fn format_blur_px(blur: f64) -> String {
    if blur.fract() == 0.0 && blur.abs() < 1_000_000.0 {
        format!("{}", blur as i64)
    } else {
        format!("{blur}")
    }
}

/// Computes the floating button surface classes for an explicit material, blur radius, and glass color classes.
pub fn floating_surface_class(
    material: GlassMaterial,
    blur: Option<f64>,
    glass_edge_class: &str,
    glass_tint_class: &str,
) -> String {
    match material {
        GlassMaterial::Solid => "border-border bg-card shadow-sm".to_owned(),
        GlassMaterial::Native => "glass".to_owned(),
        GlassMaterial::Blur => {
            let radius = blur.filter(|v| v.is_finite() && *v > 0.0).unwrap_or(12.0);
            format!(
                "backdrop-blur-[{}px] {} {} shadow-sm",
                format_blur_px(radius),
                glass_edge_class,
                glass_tint_class
            )
        }
    }
}

/// Computes the floating button surface classes for the active NSH runtime and theme.
pub fn current_floating_surface() -> String {
    let blur = active_glass_blur().map(f64::from);
    let material = current_glass_material();
    if material == GlassMaterial::Solid {
        return "border-border bg-card shadow-sm".to_owned();
    }
    if material == GlassMaterial::Native {
        return "glass".to_owned();
    }
    let edge = active_color_class(ColorProperty::Border, "glass-edge", "border-border");
    let fill = active_color_class(ColorProperty::Bg, "glass-tint", "bg-card/80");
    floating_surface_class(material, blur, &edge, &fill)
}
