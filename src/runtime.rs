//! Per-engine UI labels and the `DesignRuntime` native module bridging TSX
//! `setControlDefaults`, `setUiStrings`, `ensureFonts`, and `resetTheme` into Rust.

use nsh_core::prelude::*;

use crate::defaults::{
    CardRadius, ControlDefaults, DarkSelection, FontStacks, ProgressColor, RadioIndicator,
    StatusColors, reset_theme, set_control_defaults,
};
use crate::typography::ensure_fonts;

/// Per-engine localized strings used by built-in controls (spinner, close, select).
///
/// Stored on `nsh_core::element::global::<UiLabels>()` so multiple engines stay isolated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiLabels {
    /// Accessible label for close buttons (default `"Close"`).
    pub close: SharedString,
    /// Default accessible label for busy spinners without an explicit label (default `"Loading"`).
    pub loading: SharedString,
    /// Default placeholder for select triggers (default `"Select an option"`).
    pub select: SharedString,
}

impl Default for UiLabels {
    fn default() -> Self {
        Self {
            close: SharedString::from("Close"),
            loading: SharedString::from("Loading"),
            select: SharedString::from("Select an option"),
        }
    }
}

/// Reads per-engine [`UiLabels`] reactively (or English defaults outside an active engine).
pub fn ui_labels() -> UiLabels {
    try_global::<UiLabels>()
        .map(|s| s.get())
        .unwrap_or_default()
}

/// Replaces per-engine [`UiLabels`] on the current NSH runtime.
pub fn set_ui_labels(labels: UiLabels) {
    global::<UiLabels>().set(labels);
}

/// Resets per-engine [`UiLabels`] back to English defaults.
pub fn reset_ui_labels() {
    set_ui_labels(UiLabels::default());
}

/// JS payload shape for `ControlDefaults.fontStacks`.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct JsFontStacks {
    /// Full CSS stack for `--font-sans`.
    pub sans: Option<SharedString>,
    /// Full CSS stack for `--font-mono`.
    pub mono: Option<SharedString>,
}

/// JS payload shape mirroring TSX `ControlDefaults`.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct JsControlDefaults {
    /// Optional title font class for dialogs and sheets.
    pub title_font: Option<SharedString>,
    /// Optional editable field font class.
    pub field_font: Option<SharedString>,
    /// Optional host font fallback stacks.
    pub font_stacks: Option<JsFontStacks>,
    /// Card corner radius (`"lg"` or `"xl"`).
    pub card_radius: Option<SharedString>,
    /// Radio indicator style (`"solid"` or `"ring"`).
    pub radio_indicator: Option<SharedString>,
    /// Status text token strategy (`"shared"` or `"separate-text"`).
    pub status_colors: Option<SharedString>,
    /// Progress bar fill token (`"primary"` or `"progress"`).
    pub progress_color: Option<SharedString>,
    /// Dark-mode selected button fill (`"accent"` or `"input"`).
    pub dark_selection: Option<SharedString>,
}

impl From<JsControlDefaults> for ControlDefaults {
    fn from(value: JsControlDefaults) -> Self {
        Self {
            title_font: value.title_font.map(|s| s.to_string()),
            field_font: value.field_font.map(|s| s.to_string()),
            font_stacks: value.font_stacks.map(|stacks| FontStacks {
                sans: stacks.sans.map(|s| s.to_string()),
                mono: stacks.mono.map(|s| s.to_string()),
            }),
            card_radius: match value.card_radius.as_deref() {
                Some("xl") => CardRadius::Xl,
                _ => CardRadius::Lg,
            },
            radio_indicator: match value.radio_indicator.as_deref() {
                Some("ring") => RadioIndicator::Ring,
                _ => RadioIndicator::Solid,
            },
            status_colors: match value.status_colors.as_deref() {
                Some("separate-text") => StatusColors::SeparateText,
                _ => StatusColors::Shared,
            },
            progress_color: match value.progress_color.as_deref() {
                Some("progress") => ProgressColor::Progress,
                _ => ProgressColor::Primary,
            },
            dark_selection: match value.dark_selection.as_deref() {
                Some("input") => DarkSelection::Input,
                _ => DarkSelection::Accent,
            },
        }
    }
}

/// JS payload shape mirroring the static string fields of TSX `UiStrings`.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct JsUiLabels {
    /// Accessible close button label.
    pub close: Option<SharedString>,
    /// Accessible default spinner label.
    pub loading: Option<SharedString>,
    /// Default select placeholder label.
    pub select: Option<SharedString>,
}

/// Native module bridging TSX control defaults, UI labels, font registration,
/// and theme reset into the current NSH engine runtime.
#[module]
#[derive(Debug)]
pub struct DesignRuntime;

#[module]
impl DesignRuntime {
    /// Syncs TSX `setControlDefaults(...)` into the current engine's Rust `ControlDefaults`.
    pub fn set_control_defaults(value: JsControlDefaults, _cx: &mut ModuleCx) {
        set_control_defaults(value.into());
    }

    /// Syncs TSX `setUiStrings(...)` labels into the current engine's Rust `UiLabels`.
    pub fn set_ui_strings(value: JsUiLabels, _cx: &mut ModuleCx) {
        let fallback = UiLabels::default();
        set_ui_labels(UiLabels {
            close: value.close.unwrap_or(fallback.close),
            loading: value.loading.unwrap_or(fallback.loading),
            select: value.select.unwrap_or(fallback.select),
        });
    }

    /// Registers the bundled Inter and JetBrains Mono WOFF2 faces once per engine.
    pub fn ensure_fonts(_cx: &mut ModuleCx) {
        ensure_fonts();
    }

    /// Restores the initial manifest/host theme snapshot captured before overrides.
    pub fn reset_theme(_cx: &mut ModuleCx) {
        reset_theme();
    }
}
