//! Scoped per-runtime control defaults and theme runtime state.
//!
//! Rust consumers own a [`RuntimeSettings`] (or [`ControlDefaults`]) value per app runtime.
//! No process-global mutable state is stored by this crate.

use nsh_core::prelude::{JsObject, PropEnum};

use crate::families::{FontKind, resolve_font_family};
use crate::generated::design::{self, StatusTextData};
use crate::themes::{ColorScheme, Theme};
use crate::tokens::{TokenMap, TokenValue, color_token};

/// Card corner radius choice for host control defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PropEnum)]
pub enum CardRadius {
    Lg,
    Xl,
}

impl CardRadius {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lg => "lg",
            Self::Xl => "xl",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "lg" => Some(Self::Lg),
            "xl" => Some(Self::Xl),
            _ => None,
        }
    }
}

impl Default for CardRadius {
    fn default() -> Self {
        Self::parse(design::DEFAULT_CARD_RADIUS).unwrap_or(Self::Lg)
    }
}

/// Radio selection dot presentation style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PropEnum)]
pub enum RadioIndicator {
    Solid,
    Ring,
}

impl RadioIndicator {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Ring => "ring",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "solid" => Some(Self::Solid),
            "ring" => Some(Self::Ring),
            _ => None,
        }
    }
}

impl Default for RadioIndicator {
    fn default() -> Self {
        Self::parse(design::DEFAULT_RADIO_INDICATOR).unwrap_or(Self::Solid)
    }
}

/// Status text token strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PropEnum)]
pub enum StatusColors {
    Shared,
    #[prop(rename = "separate-text")]
    SeparateText,
}

impl StatusColors {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Shared => "shared",
            Self::SeparateText => "separate-text",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "shared" => Some(Self::Shared),
            "separate-text" => Some(Self::SeparateText),
            _ => None,
        }
    }
}

impl Default for StatusColors {
    fn default() -> Self {
        Self::parse(design::DEFAULT_STATUS_COLORS).unwrap_or(Self::Shared)
    }
}

/// Progress indicator fill token choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PropEnum)]
pub enum ProgressColor {
    Primary,
    Progress,
}

impl ProgressColor {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Progress => "progress",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "primary" => Some(Self::Primary),
            "progress" => Some(Self::Progress),
            _ => None,
        }
    }
}

impl Default for ProgressColor {
    fn default() -> Self {
        Self::parse(design::DEFAULT_PROGRESS_COLOR).unwrap_or(Self::Primary)
    }
}

/// Dark-mode selected button fill strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PropEnum)]
pub enum DarkSelection {
    Accent,
    Input,
}

impl DarkSelection {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Accent => "accent",
            Self::Input => "input",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "accent" => Some(Self::Accent),
            "input" => Some(Self::Input),
            _ => None,
        }
    }
}

impl Default for DarkSelection {
    fn default() -> Self {
        Self::parse(design::DEFAULT_DARK_SELECTION).unwrap_or(Self::Accent)
    }
}

/// Full host font fallback stacks corresponding to `ControlDefaults["fontStacks"]`.
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct FontStacks {
    pub sans: Option<String>,
    pub mono: Option<String>,
}

impl FontStacks {
    pub fn get(&self, kind: FontKind) -> Option<&str> {
        match kind {
            FontKind::Sans => self.sans.as_deref(),
            FontKind::Mono => self.mono.as_deref(),
        }
    }
}

/// Status text utility classes mirrored from `statusText()` in `src/controls.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusTextClasses {
    pub success: &'static str,
    pub warning: &'static str,
    pub danger: &'static str,
    pub danger_muted: &'static str,
    pub info: &'static str,
    pub accent: &'static str,
}

impl From<StatusTextData> for StatusTextClasses {
    fn from(data: StatusTextData) -> Self {
        Self {
            success: data.success,
            warning: data.warning,
            danger: data.danger,
            danger_muted: data.danger_muted,
            info: data.info,
            accent: data.accent,
        }
    }
}

/// Owned per-runtime control defaults mirroring `ControlDefaults` in `src/controls.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct ControlDefaults {
    pub title_font: Option<String>,
    pub field_font: Option<String>,
    pub font_stacks: Option<FontStacks>,
    pub card_radius: Option<CardRadius>,
    pub radio_indicator: Option<RadioIndicator>,
    pub status_colors: Option<StatusColors>,
    pub progress_color: Option<ProgressColor>,
    pub dark_selection: Option<DarkSelection>,
}

impl ControlDefaults {
    pub fn effective_card_radius(&self) -> CardRadius {
        self.card_radius.unwrap_or_default()
    }

    pub fn effective_radio_indicator(&self) -> RadioIndicator {
        self.radio_indicator.unwrap_or_default()
    }

    pub fn effective_status_colors(&self) -> StatusColors {
        self.status_colors.unwrap_or_default()
    }

    pub fn effective_progress_color(&self) -> ProgressColor {
        self.progress_color.unwrap_or_default()
    }

    pub fn effective_dark_selection(&self) -> DarkSelection {
        self.dark_selection.unwrap_or_default()
    }

    /// Returns the active status text utility class set for these control defaults.
    pub fn status_text(&self) -> StatusTextClasses {
        match self.effective_status_colors() {
            StatusColors::Shared => StatusTextClasses::from(design::STATUS_TEXT_SHARED),
            StatusColors::SeparateText => StatusTextClasses::from(design::STATUS_TEXT_SEPARATE_TEXT),
        }
    }
}

/// Owned per-runtime design settings holding the host manifest theme, optional runtime override
/// theme, active color scheme, and scoped [`ControlDefaults`].
#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeSettings {
    manifest_theme: Theme,
    active_theme: Option<Theme>,
    color_scheme: ColorScheme,
    control_defaults: ControlDefaults,
}

impl RuntimeSettings {
    /// Creates a new scoped runtime starting on the host's manifest theme.
    pub fn new(manifest_theme: Theme, color_scheme: ColorScheme) -> Self {
        Self {
            manifest_theme,
            active_theme: None,
            color_scheme,
            control_defaults: ControlDefaults::default(),
        }
    }

    /// Creates a new scoped runtime with explicit initial [`ControlDefaults`].
    pub fn with_defaults(
        manifest_theme: Theme,
        color_scheme: ColorScheme,
        control_defaults: ControlDefaults,
    ) -> Self {
        Self {
            manifest_theme,
            active_theme: None,
            color_scheme,
            control_defaults,
        }
    }

    pub fn color_scheme(&self) -> ColorScheme {
        self.color_scheme
    }

    pub fn set_color_scheme(&mut self, color_scheme: ColorScheme) {
        self.color_scheme = color_scheme;
    }

    /// Returns the original host manifest theme preserved for runtime resets.
    pub fn manifest_theme(&self) -> &Theme {
        &self.manifest_theme
    }

    /// Returns the active theme override if set, or falls back to the manifest theme.
    pub fn active_theme(&self) -> &Theme {
        self.active_theme.as_ref().unwrap_or(&self.manifest_theme)
    }

    /// Replaces the active runtime theme, or restores the host manifest theme when `None`.
    ///
    /// Mirrors NSH's `setTheme(theme)` and `setTheme(null)`.
    pub fn set_theme(&mut self, theme: Option<Theme>) {
        self.active_theme = theme;
    }

    /// Restores the host manifest theme (`set_theme(None)`).
    pub fn reset_theme(&mut self) {
        self.active_theme = None;
    }

    pub fn control_defaults(&self) -> &ControlDefaults {
        &self.control_defaults
    }

    /// Replaces the scoped control defaults in this runtime without mutating any other runtime.
    pub fn set_control_defaults(&mut self, defaults: ControlDefaults) {
        self.control_defaults = defaults;
    }

    /// Resets the scoped control defaults to their empty defaults.
    pub fn reset_control_defaults(&mut self) {
        self.control_defaults = ControlDefaults::default();
    }

    /// Flattens the active theme's tokens for the active color scheme.
    pub fn resolved_tokens(&self) -> TokenMap {
        self.active_theme().resolve(self.color_scheme)
    }

    /// Looks up a single token in the active theme and color scheme.
    pub fn token(&self, name: &str) -> Option<&TokenValue> {
        self.active_theme().resolve_token(self.color_scheme, name)
    }

    /// Reads a hex color token from the active theme (following `var(--...)` aliases) or returns
    /// `fallback`.
    pub fn color_token(&self, name: &str, fallback: &str) -> String {
        let resolved = self.resolved_tokens();
        color_token(&resolved, name, fallback)
    }

    /// Resolves the active sans or mono font stack using the active theme token and scoped
    /// `control_defaults.font_stacks`.
    pub fn font_family(&self, kind: FontKind) -> String {
        let active_token = self.token(kind.token_name()).and_then(TokenValue::as_str);
        let host_stack = self
            .control_defaults
            .font_stacks
            .as_ref()
            .and_then(|stacks| stacks.get(kind));
        resolve_font_family(active_token, host_stack, kind)
    }

    /// Returns the active status text utility class set for this runtime.
    pub fn status_text(&self) -> StatusTextClasses {
        self.control_defaults.status_text()
    }
}
