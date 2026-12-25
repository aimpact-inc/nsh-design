//! Per-runtime scoped state, font registration, icon caching, and native theme helpers.
//!
//! Runtime-wide defaults live in [`nsh_core::prelude::global`] for TSX/bridge compatibility, and
//! pure-Rust root components can call [`provide_control_defaults`] / [`provide_ui_strings`] to
//! install scoped context signals without writing a signal during a component body. Each NSH
//! engine, app instance, and headless test stays isolated with zero process-global mutable statics.

use std::cell::RefCell;
#[cfg(feature = "icons")]
use std::collections::HashMap;
use std::fmt;
#[cfg(feature = "fonts")]
use std::future::Future;
#[cfg(feature = "fonts")]
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
#[cfg(feature = "fonts")]
use std::task::{Context, Poll, Waker};

use nsh_core::Color;
use nsh_core::element::ImageSrc;
use nsh_core::prelude::{
    ModuleCx, SharedString, Signal, Tokens, dark, global, module, provide_context, set_tokens,
    signal, tokens, try_global, try_os, untracked, use_context,
};
#[cfg(feature = "fonts")]
use nsh_core::prelude::{Owner, register_font, spawn};

#[cfg(feature = "fonts")]
use crate::assets::font_by_id;
use crate::assets::icon_names;
#[cfg(feature = "icons")]
use crate::assets::icon_svg_current_color;
use crate::controls::ControlDefaults;
use crate::families::{FontKind, resolve_font_family};
use crate::themes::{DesignStyle, DesignTokens, Theme, design_theme};
use crate::tokens::{
    ColorProperty, DESTRUCTIVE_FOREGROUND_FALLBACK_CLASS, DESTRUCTIVE_FOREGROUND_TOKEN,
};

/// Kit-owned localized labels mirroring `UiStrings` in `src/utils.tsx`.
#[derive(Clone)]
pub struct UiStrings {
    pub close: SharedString,
    pub loading: SharedString,
    pub select: SharedString,
    dismiss: Arc<dyn Fn(&str) -> String + Send + Sync>,
}

impl fmt::Debug for UiStrings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UiStrings")
            .field("close", &self.close)
            .field("loading", &self.loading)
            .field("select", &self.select)
            .finish()
    }
}

impl PartialEq for UiStrings {
    fn eq(&self, other: &Self) -> bool {
        self.close == other.close
            && self.loading == other.loading
            && self.select == other.select
            && Arc::ptr_eq(&self.dismiss, &other.dismiss)
    }
}

impl Default for UiStrings {
    fn default() -> Self {
        Self::english()
    }
}

impl UiStrings {
    /// Default English strings matching `ENGLISH` in `src/utils.tsx`.
    pub fn english() -> Self {
        Self {
            close: SharedString::from("Close"),
            loading: SharedString::from("Loading"),
            select: SharedString::from("Select an option"),
            dismiss: Arc::new(|title| format!("Dismiss {title}")),
        }
    }

    /// Creates localized UI strings with a custom `dismiss` formatter.
    pub fn new(
        close: impl Into<SharedString>,
        loading: impl Into<SharedString>,
        select: impl Into<SharedString>,
        dismiss: impl Fn(&str) -> String + Send + Sync + 'static,
    ) -> Self {
        Self {
            close: close.into(),
            loading: loading.into(),
            select: select.into(),
            dismiss: Arc::new(dismiss),
        }
    }

    /// Formats the accessible dismiss label for an item named `title`.
    pub fn dismiss(&self, title: &str) -> String {
        (self.dismiss)(title)
    }
}

#[derive(Clone, Copy)]
struct ControlDefaultsCtx(Signal<ControlDefaults>);

#[derive(Clone, Copy)]
struct UiStringsCtx(Signal<UiStrings>);

fn control_defaults_signal() -> Option<Signal<ControlDefaults>> {
    // Call `try_global` first: it guards against calling `use_context` outside an entered engine
    // runtime (where `nsh-core`'s graph pointer is null) and supplies the fallback signal.
    let fallback = try_global::<ControlDefaults>()?;
    Some(use_context::<ControlDefaultsCtx>().map_or(fallback, |ctx| ctx.0))
}

fn ui_strings_signal() -> Option<Signal<UiStrings>> {
    // Call `try_global` first so calls outside an entered engine runtime stay safe.
    let fallback = try_global::<UiStrings>()?;
    Some(use_context::<UiStringsCtx>().map_or(fallback, |ctx| ctx.0))
}

/// Provides scoped [`ControlDefaults`] to descendants without writing a signal in a component body.
///
/// Use this instead of [`set_control_defaults`] when initializing defaults inside a pure-Rust root
/// component. Event handlers inside the provided subtree can mutate the returned signal directly
/// or through [`set_control_defaults`] and [`reset_control_defaults`].
pub fn provide_control_defaults(defaults: ControlDefaults) -> Signal<ControlDefaults> {
    let sig = signal(defaults);
    provide_context(ControlDefaultsCtx(sig));
    sig
}

/// Reads the active [`ControlDefaults`] reactively (scoped context, runtime global, or `Default`
/// outside an engine).
pub fn control_defaults() -> ControlDefaults {
    control_defaults_signal()
        .map(|sig| sig.get())
        .unwrap_or_default()
}

/// Replaces the active [`ControlDefaults`] (scoped context if provided, else runtime global).
pub fn set_control_defaults(defaults: ControlDefaults) {
    if let Some(sig) = control_defaults_signal() {
        sig.set(defaults);
    }
}

/// Resets the active [`ControlDefaults`] to empty defaults.
pub fn reset_control_defaults() {
    set_control_defaults(ControlDefaults::default());
}

/// Provides scoped [`UiStrings`] to descendants without writing a signal in a component body.
///
/// Use this instead of [`set_ui_strings`] when initializing localized labels inside a pure-Rust
/// root component. Event handlers inside the provided subtree can mutate the returned signal
/// directly or through [`set_ui_strings`] and [`reset_ui_strings`].
pub fn provide_ui_strings(strings: UiStrings) -> Signal<UiStrings> {
    let sig = signal(strings);
    provide_context(UiStringsCtx(sig));
    sig
}

/// Reads the active [`UiStrings`] reactively (scoped context, runtime global, or English outside
/// an engine).
pub fn ui_strings() -> UiStrings {
    ui_strings_signal().map(|sig| sig.get()).unwrap_or_default()
}

/// Replaces the active [`UiStrings`] (scoped context if provided, else runtime global).
pub fn set_ui_strings(strings: UiStrings) {
    if let Some(sig) = ui_strings_signal() {
        sig.set(strings);
    }
}

/// Resets the active [`UiStrings`] back to English.
pub fn reset_ui_strings() {
    set_ui_strings(UiStrings::english());
}

// ---------------------------------------------------------------------------
// Per-runtime lazy font registration (never process-global)
// ---------------------------------------------------------------------------

#[cfg(feature = "fonts")]
#[derive(Default)]
struct FontRegInner {
    started: bool,
    registration_calls: usize,
    result: Option<Result<Vec<String>, String>>,
    waiters: Vec<Waker>,
}

#[cfg(feature = "fonts")]
#[derive(Default, Clone)]
struct FontRegistrationState(Rc<RefCell<FontRegInner>>);

#[cfg(feature = "fonts")]
struct WaitFonts(Rc<RefCell<FontRegInner>>);

#[cfg(feature = "fonts")]
impl Future for WaitFonts {
    type Output = Result<Vec<String>, String>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut inner = self.0.borrow_mut();
        if let Some(ref res) = inner.result {
            return Poll::Ready(res.clone());
        }
        inner.waiters.push(cx.waker().clone());
        Poll::Pending
    }
}

#[cfg(feature = "fonts")]
fn start_font_registration_if_needed(shared: &Rc<RefCell<FontRegInner>>) {
    {
        let mut inner = shared.borrow_mut();
        if inner.started {
            return;
        }
        inner.started = true;
        inner.registration_calls += 1;
    }

    let sans_bytes = font_by_id("sans")
        .map(|font| font.woff2)
        .unwrap_or_default();
    let mono_bytes = font_by_id("mono")
        .map(|font| font.woff2)
        .unwrap_or_default();

    let sans_answer = register_font(sans_bytes);
    let mono_answer = register_font(mono_bytes);
    let shared_clone = Rc::clone(shared);

    // Detach from any calling render effect's Owner so re-rendering or unmounting the first
    // `Text` that triggered lazy font loading never cancels the runtime-wide registration.
    Owner::detached().run(move || {
        spawn(async move {
            let sans = sans_answer.await;
            let mono = mono_answer.await;
            let resolved = match (sans, mono) {
                (Ok(s), Ok(m)) => Ok(vec![s, m]),
                (Err(e), _) | (_, Err(e)) => Err(e),
            };
            let waiters = {
                let mut inner = shared_clone.borrow_mut();
                inner.result = Some(resolved);
                std::mem::take(&mut inner.waiters)
            };
            for waker in waiters {
                waker.wake();
            }
        });
    });
}

/// Ensures both bundled WOFF2 faces (`Inter` and `JetBrains Mono`) are registered at most once in
/// the current NSH runtime. Safe to call repeatedly across mounted controls or transitive imports.
/// Cleanly no-ops when the `fonts` Cargo feature is disabled.
pub fn ensure_fonts() {
    #[cfg(feature = "fonts")]
    {
        let Some(sig) = try_global::<FontRegistrationState>() else {
            return;
        };
        let shared = sig.with_untracked(|state| Rc::clone(&state.0));
        start_font_registration_if_needed(&shared);
    }
}

/// Registers both bundled WOFF2 faces once per runtime and resolves with their registered family
/// names (`["Inter", "JetBrains Mono"]`). Cleanly no-ops and returns an empty list when the
/// `fonts` Cargo feature is disabled.
pub async fn load_fonts() -> Result<Vec<String>, String> {
    #[cfg(feature = "fonts")]
    {
        let Some(sig) = try_global::<FontRegistrationState>() else {
            let families = crate::assets::FONTS
                .iter()
                .map(|font| font.family.to_owned())
                .collect();
            return Ok(families);
        };
        let shared = sig.with_untracked(|state| Rc::clone(&state.0));
        start_font_registration_if_needed(&shared);
        WaitFonts(shared).await
    }
    #[cfg(not(feature = "fonts"))]
    {
        Ok(Vec::new())
    }
}

/// Returns how many times bundled font registration was initiated in the current runtime (`0` or
/// `1` when deduplicated properly; always `0` when the `fonts` Cargo feature is disabled).
pub fn font_registration_count() -> usize {
    #[cfg(feature = "fonts")]
    {
        try_global::<FontRegistrationState>()
            .map(|sig| sig.with_untracked(|state| state.0.borrow().registration_calls))
            .unwrap_or(0)
    }
    #[cfg(not(feature = "fonts"))]
    {
        0
    }
}

// ---------------------------------------------------------------------------
// Per-runtime lazy SVG icon cache (never process-global)
// ---------------------------------------------------------------------------

#[cfg(feature = "icons")]
#[derive(Default, Clone)]
struct IconCache(Rc<RefCell<HashMap<String, ImageSrc>>>);

/// Returns a cached inline SVG [`ImageSrc`] with `stroke="currentColor"` for Lucide icon `name`.
///
/// The cache lives in [`global`] per runtime and builds entries lazily on first use so unused icons
/// are never materialized. When the `icons` Cargo feature is disabled, returns an empty `ImageSrc`
/// without allocating cache entries.
pub fn cached_icon_src(name: &str) -> ImageSrc {
    #[cfg(feature = "icons")]
    {
        if let Some(sig) = try_global::<IconCache>() {
            let cache = sig.with_untracked(|c| Rc::clone(&c.0));
            if let Some(existing) = cache.borrow().get(name) {
                return existing.clone();
            }
            let src = icon_svg_current_color(name)
                .map(|markup| ImageSrc::svg_markup(&markup))
                .unwrap_or_else(|| ImageSrc::from(""));
            cache.borrow_mut().insert(name.to_owned(), src.clone());
            return src;
        }
        icon_svg_current_color(name)
            .map(|markup| ImageSrc::svg_markup(&markup))
            .unwrap_or_else(|| ImageSrc::from(""))
    }
    #[cfg(not(feature = "icons"))]
    {
        let _ = name;
        ImageSrc::from("")
    }
}

/// Returns the number of cached icon SVGs materialized in the current runtime (`0` when the
/// `icons` Cargo feature is disabled).
pub fn cached_icon_count() -> usize {
    #[cfg(feature = "icons")]
    {
        try_global::<IconCache>()
            .map(|sig| sig.with_untracked(|c| c.0.borrow().len()))
            .unwrap_or(0)
    }
    #[cfg(not(feature = "icons"))]
    {
        0
    }
}

// ---------------------------------------------------------------------------
// Active token readers & native theme apply/reset helpers
// ---------------------------------------------------------------------------

#[derive(Default, Clone)]
struct ManifestTokensState(Rc<RefCell<Option<Arc<Tokens>>>>);

/// Explicitly records the host's original manifest [`Tokens`] for [`reset_theme`].
pub fn set_manifest_tokens(manifest: Tokens) {
    if let Some(sig) = try_global::<ManifestTokensState>() {
        sig.with_untracked(|state| {
            *state.0.borrow_mut() = Some(Arc::new(manifest));
        });
    }
}

fn capture_manifest_tokens_once() {
    if try_os().is_none() {
        return;
    }
    let Some(sig) = try_global::<ManifestTokensState>() else {
        return;
    };
    let should_capture = sig.with_untracked(|state| state.0.borrow().is_none());
    if should_capture {
        let current = untracked(tokens);
        sig.with_untracked(|state| {
            *state.0.borrow_mut() = Some(current);
        });
    }
}

/// Converts a composed [`Theme`] into NSH [`Tokens`] using `nsh_base::Theme::from_json_lenient`,
/// rejecting any unreadable token values for strict parity with TSX `setTheme(...)`.
pub fn theme_to_tokens(theme: &Theme) -> Result<Tokens, String> {
    let (parsed, ignored) =
        nsh_base::Theme::from_json_lenient(&theme.to_json()).map_err(|err| err.to_string())?;
    if !ignored.is_empty() {
        return Err(ignored.join("; "));
    }
    Ok(parsed.into_tokens())
}

/// Applies a composed [`Theme`] to the active NSH runtime, saving the original manifest tokens on
/// first switch so [`reset_theme`] can restore them without remounting controls.
pub fn apply_theme(theme: &Theme) -> Result<(), String> {
    let next = theme_to_tokens(theme)?;
    if try_os().is_some() {
        capture_manifest_tokens_once();
        set_tokens(next);
    }
    Ok(())
}

/// Composes `design_theme(style, layers)` and applies it to the active NSH runtime.
pub fn apply_design_theme<I, T>(style: DesignStyle, layers: I) -> Result<(), String>
where
    I: IntoIterator<Item = T>,
    T: std::borrow::Borrow<DesignTokens>,
{
    let theme = design_theme(style, layers);
    apply_theme(&theme)
}

/// Restores the host's original manifest tokens captured before the first [`apply_theme`] /
/// [`apply_design_theme`] call. No-op when no theme override has been applied yet or outside an
/// engine, preserving host manifest tokens.
pub fn reset_theme() {
    if try_os().is_none() {
        return;
    }
    let saved = try_global::<ManifestTokensState>()
        .and_then(|sig| sig.with_untracked(|state| state.0.borrow().clone()));
    if let Some(manifest) = saved {
        set_tokens((*manifest).clone());
    }
}

/// Returns the active NSH runtime's [`Tokens`] reactively, or `None` outside an engine.
pub fn active_tokens() -> Option<Arc<Tokens>> {
    try_os()?;
    Some(tokens())
}

/// Returns whether the active NSH runtime is currently in dark mode (reactive; `false` outside an
/// engine).
pub fn is_dark_runtime() -> bool {
    if try_os().is_none() {
        return false;
    }
    dark()
}

/// Reads an active color token as `#rrggbbaa` for the current appearance (`light` or `dark`).
pub fn active_color_hex(name: &str) -> Option<String> {
    let tok = active_tokens()?;
    let adaptive = tok.color(name)?;
    let hsla = if is_dark_runtime() {
        adaptive.dark
    } else {
        adaptive.light
    };
    Some(format!("#{:08x}", Color::from(hsla).0))
}

/// Reads an active hex color token (`#rrggbbaa`) or returns `fallback`.
pub fn active_color_token(name: &str, fallback: &str) -> String {
    active_color_hex(name).unwrap_or_else(|| fallback.to_owned())
}

/// Resolves an active color token to an arbitrary-color class (`bg-[#...]`, `text-[#...]`,
/// `border-[#...]`) or falls back to `fallback`.
pub fn active_color_class(property: ColorProperty, name: &str, fallback: &str) -> String {
    match active_color_hex(name) {
        Some(hex) => format!("{}-[{}]", property.prefix(), hex),
        None => fallback.to_owned(),
    }
}

/// Resolves the active `destructive-foreground` text utility class for the current runtime theme.
pub fn active_destructive_text() -> String {
    active_color_class(
        ColorProperty::Text,
        DESTRUCTIVE_FOREGROUND_TOKEN,
        DESTRUCTIVE_FOREGROUND_FALLBACK_CLASS,
    )
}

/// Resolves the active `font-sans` or `font-mono` family stack against the active theme token and
/// scoped [`ControlDefaults::font_stacks`].
pub fn active_font_family(kind: FontKind) -> String {
    let active_tok = active_tokens();
    let token_font = active_tok
        .as_ref()
        .and_then(|t| t.font(kind.token_name()))
        .map(|s| s.as_ref());
    let defaults = control_defaults();
    let host_stack = defaults
        .font_stacks
        .as_ref()
        .and_then(|stacks| stacks.get(kind));
    resolve_font_family(token_font, host_stack, kind)
}

/// Reads the active `tracking-body` numeric token in points, if set.
pub fn active_tracking_body() -> Option<f32> {
    active_tokens().and_then(|t| t.number("tracking-body"))
}

/// Reads the active `glass-blur` numeric token in points, if set.
pub fn active_glass_blur() -> Option<f32> {
    active_tokens().and_then(|t| t.number("glass-blur"))
}

// ---------------------------------------------------------------------------
// Native JS bridge module (`DesignRuntime`)
// ---------------------------------------------------------------------------

/// Per-runtime bridge synchronizing TSX helpers (`setControlDefaults`, `setUiStrings`,
/// `loadFonts`, `ensureFonts`, `iconNames`) with Rust's scoped `global::<T>()` state.
#[module]
pub struct DesignRuntime;

#[module]
impl DesignRuntime {
    /// Replaces the current runtime's scoped [`ControlDefaults`] in op order before subsequent UI
    /// updates.
    pub fn set_control_defaults(value: ControlDefaults, _cx: &mut ModuleCx) {
        global::<ControlDefaults>().set(value);
    }

    /// Updates the current runtime's localized `close`, `loading`, and `select` labels in op order.
    pub fn set_ui_strings(close: String, loading: String, select: String, _cx: &mut ModuleCx) {
        let current = global::<UiStrings>().get_untracked();
        global::<UiStrings>().set(UiStrings {
            close: SharedString::from(close),
            loading: SharedString::from(loading),
            select: SharedString::from(select),
            dismiss: current.dismiss,
        });
    }

    /// Registers both bundled WOFF2 faces (`Inter` and `JetBrains Mono`) once per runtime and
    /// resolves with their registered family names.
    pub async fn load_fonts() -> Result<Vec<String>, String> {
        load_fonts().await
    }

    /// Lazily triggers bundled font registration once per runtime without blocking.
    pub fn ensure_fonts(_cx: &mut ModuleCx) {
        ensure_fonts();
    }

    /// Returns all bundled Lucide icon names in sorted order.
    pub fn icon_names() -> Vec<String> {
        icon_names().map(str::to_owned).collect()
    }

    /// Returns how many times bundled WOFF2 font registration ran in the current runtime (`0` or `1`).
    pub fn font_registration_count(_cx: &mut ModuleCx) -> u32 {
        u32::try_from(font_registration_count()).unwrap_or(u32::MAX)
    }

    /// Returns the number of distinct Lucide SVG icons currently cached in the current runtime.
    pub fn cached_icon_count(_cx: &mut ModuleCx) -> u32 {
        u32::try_from(cached_icon_count()).unwrap_or(u32::MAX)
    }
}
