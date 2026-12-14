//! Per-engine runtime defaults, CJK font-stack resolution, and explicit theme reset.
//!
//! All mutable runtime state is stored on `nsh_core::element::global::<T>()` so
//! multiple NSH engines in the same process remain completely isolated (never
//! process-global mutable statics).

use std::sync::Arc;

use nsh_base::ThemeError;
use nsh_core::element::{
    FONT_MONO, FONT_SANS, Tokens, global, set_tokens, tokens as current_tokens, try_global,
    untracked,
};

use crate::generated::themes::{
    FONT_MONO_FACE, FONT_MONO_STACK, FONT_SANS_FACE, FONT_SANS_STACK, NATIVE_FONT_MONO,
    NATIVE_FONT_SANS,
};
use crate::theme::{DesignStyle, DesignTokens, design_theme, theme_from_tokens};

/// Host font fallback stacks matching TSX `ControlDefaults["fontStacks"]`.
///
/// NSH 0.9 exposes only the first family of a font token through `token()`.
/// Supplying `font_stacks` lets typography preserve CJK fallback chains while
/// that primary family stays active, and drops them automatically on brand switch.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FontStacks {
    /// Full CSS font-family stack for `--font-sans`.
    pub sans: Option<String>,
    /// Full CSS font-family stack for `--font-mono`.
    pub mono: Option<String>,
}

/// Card corner radius override matching TSX `ControlDefaults["cardRadius"]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CardRadius {
    /// Default `--radius` (`rounded-lg`).
    #[default]
    Lg,
    /// Roomier `calc(var(--radius) + 4px)` (`rounded-xl`).
    Xl,
}

/// Radio indicator style matching TSX `ControlDefaults["radioIndicator"]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RadioIndicator {
    /// Solid `primary` disc with `primary-foreground` dot.
    #[default]
    Solid,
    /// Outlined `primary` ring with `primary` dot.
    Ring,
}

/// Status text token strategy matching TSX `ControlDefaults["statusColors"]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusColors {
    /// Shared status tokens (`success`, `warning`, `destructive`, `info`, `primary`).
    #[default]
    Shared,
    /// Dedicated text-step tokens (`success-text`, `warning-text`, `danger-text`, `info-text`, `brand-text`).
    SeparateText,
}

/// Progress indicator fill token matching TSX `ControlDefaults["progressColor"]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProgressColor {
    /// Uses `primary`.
    #[default]
    Primary,
    /// Uses dedicated `progress` token.
    Progress,
}

/// Dark-mode selected button fill matching TSX `ControlDefaults["darkSelection"]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DarkSelection {
    /// Uses `accent`.
    #[default]
    Accent,
    /// Uses `input` fill for extra contrast in dark mode.
    Input,
}

/// Per-engine control defaults matching `ControlDefaults` in `src/controls.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ControlDefaults {
    /// Optional title class/font for dialogs and sheets.
    pub title_font: Option<String>,
    /// Optional class/font for editable text fields.
    pub field_font: Option<String>,
    /// Full host font fallback stacks for `sans` and `mono`.
    pub font_stacks: Option<FontStacks>,
    /// Card corner radius step (`Lg` default, `Xl` override).
    pub card_radius: CardRadius,
    /// Radio checked indicator style (`Solid` default, `Ring` override).
    pub radio_indicator: RadioIndicator,
    /// Status text token mode (`Shared` default, `SeparateText` override).
    pub status_colors: StatusColors,
    /// Progress bar fill token (`Primary` default, `Progress` override).
    pub progress_color: ProgressColor,
    /// Dark-mode selected button fill (`Accent` default, `Input` override).
    pub dark_selection: DarkSelection,
}

/// Which typography font role is being resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontKind {
    /// Prose / UI sans-serif (`font-sans`).
    Sans,
    /// Code / monospace (`font-mono`).
    Mono,
}

impl FontKind {
    /// Corresponding NSH token name (`"font-sans"` or `"font-mono"`).
    pub const fn token_name(self) -> &'static str {
        match self {
            Self::Sans => FONT_SANS,
            Self::Mono => FONT_MONO,
        }
    }

    const fn bundled_face(self) -> &'static str {
        match self {
            Self::Sans => FONT_SANS_FACE,
            Self::Mono => FONT_MONO_FACE,
        }
    }

    const fn bundled_stack(self) -> &'static str {
        match self {
            Self::Sans => FONT_SANS_STACK,
            Self::Mono => FONT_MONO_STACK,
        }
    }

    const fn native_fallback(self) -> &'static str {
        match self {
            Self::Sans => NATIVE_FONT_SANS,
            Self::Mono => NATIVE_FONT_MONO,
        }
    }
}

/// Replaces [`ControlDefaults`] for the current NSH engine runtime.
///
/// Mirrors TSX `setControlDefaults`: never installs a theme or registers fonts.
pub fn set_control_defaults(value: ControlDefaults) {
    global::<ControlDefaults>().set(value);
}

/// Reads [`ControlDefaults`] for the current NSH engine runtime.
///
/// Subscribes reactively when called inside an NSH reactive scope; returns
/// [`ControlDefaults::default()`] when invoked outside an active engine.
pub fn control_defaults() -> ControlDefaults {
    try_global::<ControlDefaults>()
        .map(|s| s.get())
        .unwrap_or_default()
}

/// Resets [`ControlDefaults`] for the current NSH engine runtime to defaults,
/// matching TSX `setControlDefaults({})`.
pub fn reset_control_defaults() {
    set_control_defaults(ControlDefaults::default());
}

fn primary_family_of_stack(stack: &str) -> &str {
    let first = stack.split(',').next().unwrap_or("").trim();
    if first.len() >= 2 {
        let bytes = first.as_bytes();
        if (bytes[0] == b'"' && bytes[first.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[first.len() - 1] == b'\'')
        {
            return &first[1..first.len() - 1];
        }
    }
    first
}

/// Resolves the effective font family stack from `tokens` and `defaults`,
/// matching `fonts.sans` / `fonts.mono` in `src/typography.tsx`.
pub fn resolve_font_family(
    tokens: &Tokens,
    defaults: &ControlDefaults,
    kind: FontKind,
) -> String {
    let active_name = tokens.font(kind.token_name()).map(|f| f.as_ref());
    let host_stack = defaults.font_stacks.as_ref().and_then(|stacks| match kind {
        FontKind::Sans => stacks.sans.as_deref(),
        FontKind::Mono => stacks.mono.as_deref(),
    });

    if let (Some(stack), Some(name)) = (host_stack, active_name)
        && primary_family_of_stack(stack) == name
    {
        return stack.to_owned();
    }
    if active_name == Some(kind.bundled_face()) {
        return kind.bundled_stack().to_owned();
    }
    match active_name {
        Some(name) if !name.is_empty() => name.to_owned(),
        _ => kind.native_fallback().to_owned(),
    }
}

/// Reactively resolves the effective font family stack for the current engine.
pub fn current_font_family(kind: FontKind) -> String {
    let tokens = current_tokens();
    let defaults = control_defaults();
    resolve_font_family(&tokens, &defaults, kind)
}

/// Per-engine snapshot of the initial manifest/host tokens taken before the first override.
#[derive(Clone, Default)]
struct ThemeSnapshot {
    initial: Option<Arc<Tokens>>,
}

/// Captures the engine's initial `tokens()` snapshot if not already recorded.
///
/// Called automatically by [`set_theme`] before applying the first override so
/// [`reset_theme`] can always restore the engine's original manifest theme.
pub fn snapshot_initial_theme() {
    let snapshot = global::<ThemeSnapshot>();
    let already_captured = snapshot.with_untracked(|s| s.initial.is_some());
    if !already_captured {
        let initial = untracked(current_tokens);
        snapshot.update(|s| {
            if s.initial.is_none() {
                s.initial = Some(initial);
            }
        });
    }
}

/// Returns whether an initial theme snapshot has been captured for this engine.
pub fn has_theme_snapshot() -> bool {
    try_global::<ThemeSnapshot>()
        .map(|s| s.with_untracked(|snap| snap.initial.is_some()))
        .unwrap_or(false)
}

/// Installs `tokens` on the current engine after snapshotting the initial theme
/// on the first override.
pub fn set_theme(tokens: impl Into<Tokens>) {
    snapshot_initial_theme();
    set_tokens(tokens);
}

/// Composes a built-in preset plus optional override layers and installs it on
/// the current engine.
pub fn apply_design_theme(
    style: DesignStyle,
    layers: &[DesignTokens],
) -> Result<(), ThemeError> {
    let theme = design_theme(style, layers)?;
    set_theme(theme);
    Ok(())
}

/// Parses raw `DesignTokens` (without implying a preset) and installs them on
/// the current engine.
pub fn apply_tokens(tokens: &DesignTokens) -> Result<(), ThemeError> {
    let theme = theme_from_tokens(tokens)?;
    set_theme(theme);
    Ok(())
}

/// Restores the initial manifest/host tokens captured before the first
/// [`set_theme`] override in this engine, matching TSX `setTheme(null)`.
///
/// If no override has been applied yet, this is a no-op.
pub fn reset_theme() {
    let initial = global::<ThemeSnapshot>().with_untracked(|s| s.initial.clone());
    if let Some(tokens) = initial {
        set_tokens((*tokens).clone());
    }
}
