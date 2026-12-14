//! Native Rust `Toaster` and `Toast` components (`sonner`) plus a per-engine imperative
//! notification store backed by `nsh_core::prelude::global::<T>()` (zero `static` or
//! `thread_local!` mutable globals).
//!
//! Supports both:
//! - Imperative notifications (`toast_show`, `toast_info`, `toast_success`, `toast_warning`,
//!   `toast_error`, `toast_loading`, `toast_dismiss`, `toast_clear`, and TSX `toast(...)`) rendered
//!   by `<Toaster />` with automatic lifecycle timing, action/cancel buttons, and per-runtime
//!   isolation; and
//! - Controlled declarative stacks (`<Toaster controlled has_toasts={...}>` + `<Toast />`) matching
//!   existing TSX `ToasterProps` and `examples/gallery/overlays.fixture.tsx`.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;
use std::time::Duration;

use nsh_base::{
    Anchor, SwipeDirection, ToastManager, ToastMotion, ToastOptions, ToastTransitionStatus,
};
use nsh_core::prelude::*;
use nsh_core::time::now;

use crate::controls::ControlDefaults;
use crate::native::button::button;
use crate::native::icon::icon;
use crate::native::spinner::spinner;
use crate::recipes::{
    ButtonSize, ButtonVariant, MOTION_POPUP, MOTION_POPUP_HIDDEN, cn,
};
use crate::runtime::{control_defaults, ui_strings};
use crate::touch::current_touch_slop;

/// Default auto-dismiss timeout for non-loading imperative toasts (`4000 ms`, Sonner default).
pub const TOAST_DEFAULT_DURATION_MS: u64 = 4_000;

/// Close button visual box size (in points) used to compute phone touch hit-slop (`24 pt`).
pub const TOAST_CLOSE_BUTTON_SIZE: f32 = 24.0;

/// Base surface classes of a single [`Toast`] card.
pub const TOAST_BOX_BASE: &str =
    "w-full max-w-90 flex-row items-start gap-3 rounded-lg border border-border bg-popover p-4 shadow-lg";

/// Width and vertical spacing classes for the [`Toaster`]'s `ToastStack` (`360 pt` desktop max,
/// full-width with 16 pt horizontal gutters on `375 pt` phones and narrow panels).
pub const TOAST_STACK_CLASS: &str = "w-full max-w-90 gap-2";

/// Semantic kind of a [`Toast`] (`info`, `success`, `warning`, `error`, or `loading`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ToastKind {
    /// Neutral informational toast (`info` icon, `text-foreground`).
    #[default]
    Info,
    /// Positive completion toast (`circle-check` icon, status success ink).
    Success,
    /// Cautionary toast (`triangle-alert` icon, status warning ink).
    Warning,
    /// Error/failure toast (`circle-x` icon, status danger ink).
    Error,
    /// In-progress loading toast (animated [`crate::native::Spinner`], persistent by default).
    Loading,
}

impl ToastKind {
    /// All 5 supported toast kinds.
    pub const ALL: [Self; 5] = [
        Self::Info,
        Self::Success,
        Self::Warning,
        Self::Error,
        Self::Loading,
    ];

    /// Returns the Lucide icon name for non-loading kinds (`"loader-circle"` for [`Self::Loading`]).
    pub const fn icon_name(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Success => "circle-check",
            Self::Warning => "triangle-alert",
            Self::Error => "circle-x",
            Self::Loading => "loader-circle",
        }
    }
}

/// Computes the outer [`Toast`] card classes (`TOAST_BOX_BASE` + [`MOTION_POPUP`]).
pub fn toast_box_classes() -> String {
    cn(&[TOAST_BOX_BASE, MOTION_POPUP])
}

/// Computes the tone color utility class for a [`ToastKind`]'s leading icon.
pub fn toast_icon_color(kind: ToastKind, defaults: &ControlDefaults) -> &'static str {
    let status = defaults.status_text();
    match kind {
        ToastKind::Info => "text-foreground",
        ToastKind::Success => status.success,
        ToastKind::Warning => status.warning,
        ToastKind::Error => status.danger,
        ToastKind::Loading => "text-muted-foreground",
    }
}

/// Computes the leading icon classes (`mt-0.5 <tone-color>`) for a [`ToastKind`].
pub fn toast_icon_classes(kind: ToastKind, defaults: &ControlDefaults) -> String {
    cn(&["mt-0.5", toast_icon_color(kind, defaults)])
}

/// Returns the outer [`Overlay`](nsh_core::prelude::overlay) positioning and safe-area padding
/// classes for a [`Toaster`] anchored at `placement`.
pub const fn toaster_overlay_classes(placement: Anchor) -> &'static str {
    match placement {
        Anchor::BottomRight => {
            "bottom-0 left-0 right-0 items-end px-4 pt-4 pb-[calc(env(safe-area-inset-bottom)+16px)]"
        }
        Anchor::BottomCenter => {
            "bottom-0 left-0 right-0 items-center px-4 pt-4 pb-[calc(env(safe-area-inset-bottom)+16px)]"
        }
        Anchor::BottomLeft => {
            "bottom-0 left-0 right-0 items-start px-4 pt-4 pb-[calc(env(safe-area-inset-bottom)+16px)]"
        }
        Anchor::TopRight => {
            "top-0 left-0 right-0 items-end px-4 pb-4 pt-[calc(env(safe-area-inset-top)+16px)]"
        }
        Anchor::TopCenter => {
            "top-0 left-0 right-0 items-center px-4 pb-4 pt-[calc(env(safe-area-inset-top)+16px)]"
        }
        Anchor::TopLeft => {
            "top-0 left-0 right-0 items-start px-4 pb-4 pt-[calc(env(safe-area-inset-top)+16px)]"
        }
        Anchor::LeftCenter => {
            "top-0 bottom-0 left-0 right-0 items-start justify-center px-4 pt-[calc(env(safe-area-inset-top)+16px)] pb-[calc(env(safe-area-inset-bottom)+16px)]"
        }
        Anchor::RightCenter => {
            "top-0 bottom-0 left-0 right-0 items-end justify-center px-4 pt-[calc(env(safe-area-inset-top)+16px)] pb-[calc(env(safe-area-inset-bottom)+16px)]"
        }
    }
}

/// Returns the effective [`ToastMotion`] for the current runtime (zero enter/exit durations under
/// `reduce_motion()` so toasts appear and dismiss immediately without spring/fade lag).
pub fn effective_toast_motion() -> ToastMotion {
    let base = ToastMotion::sonner();
    let reduced = try_os().is_some() && reduce_motion();
    if reduced {
        ToastMotion {
            duration: Duration::ZERO,
            exit_duration: Duration::ZERO,
            ..base
        }
    } else {
        base
    }
}

/// Composable typed Rust toast recipe for pure-Rust consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ToastStyle {
    /// Semantic kind determining the leading icon and color.
    pub kind: ToastKind,
}

/// Starts a typed [`ToastStyle`] recipe builder.
pub const fn toast_style() -> ToastStyle {
    ToastStyle {
        kind: ToastKind::Info,
    }
}

impl ToastStyle {
    /// Sets the semantic [`ToastKind`].
    pub const fn kind(mut self, kind: ToastKind) -> Self {
        self.kind = kind;
        self
    }

    /// Returns the Lucide icon name for this kind.
    pub const fn icon_name(self) -> &'static str {
        self.kind.icon_name()
    }

    /// Resolves the outer toast card classes (`toast_box_classes`).
    pub fn box_class(self) -> String {
        toast_box_classes()
    }

    /// Resolves the leading icon classes using explicit [`ControlDefaults`].
    pub fn icon_class_with(self, defaults: &ControlDefaults) -> String {
        toast_icon_classes(self.kind, defaults)
    }

    /// Resolves the leading icon classes using the active runtime's [`ControlDefaults`].
    pub fn icon_class(self) -> String {
        self.icon_class_with(&control_defaults())
    }
}

// ---------------------------------------------------------------------------
// Per-engine imperative toast store (`global::<ToastStoreState>()`, ZERO statics)
// ---------------------------------------------------------------------------

/// Static or reactive copy for an imperative toast's title or description.
#[derive(Clone)]
pub enum ToastText {
    /// Static string value.
    Static(SharedString),
    /// Reactive closure evaluated when rendering (for live language switches).
    Dynamic(Rc<dyn Fn() -> SharedString>),
}

impl ToastText {
    /// Wraps a reactive closure supplying localized toast text.
    pub fn dynamic(f: impl Fn() -> SharedString + 'static) -> Self {
        Self::Dynamic(Rc::new(f))
    }

    /// Evaluates the current text value (subscribing to any reactive signals inside `Dynamic`).
    pub fn read(&self) -> SharedString {
        match self {
            Self::Static(s) => s.clone(),
            Self::Dynamic(f) => f(),
        }
    }
}

impl fmt::Debug for ToastText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Static(s) => f.debug_tuple("Static").field(s).finish(),
            Self::Dynamic(_) => f.write_str("Dynamic(<fn>)"),
        }
    }
}

impl From<&'static str> for ToastText {
    fn from(value: &'static str) -> Self {
        Self::Static(SharedString::from(value))
    }
}

impl From<String> for ToastText {
    fn from(value: String) -> Self {
        Self::Static(SharedString::from(value))
    }
}

impl From<SharedString> for ToastText {
    fn from(value: SharedString) -> Self {
        Self::Static(value)
    }
}

/// Interactive button configuration (`action` or `cancel`) attached to an imperative toast.
#[derive(Clone)]
pub struct ToastButton {
    /// Button label shown inside the toast.
    pub label: SharedString,
    /// Callback invoked once when the button is pressed (before the toast dismisses).
    on_press: Rc<dyn Fn()>,
}

impl ToastButton {
    /// Creates an imperative toast button with a Rust press handler.
    pub fn new(label: impl Into<SharedString>, on_press: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            on_press: Rc::new(on_press),
        }
    }

    fn invoke(&self) {
        (self.on_press)();
    }
}

impl fmt::Debug for ToastButton {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToastButton")
            .field("label", &self.label)
            .finish()
    }
}

/// Builder specification for enqueuing an imperative toast via [`toast_show`] or [`ToastSpec::show`].
#[derive(Clone, Debug)]
pub struct ToastSpec {
    /// Optional stable toast identifier; reusing an active ID replaces that toast in place.
    pub id: Option<SharedString>,
    /// Semantic kind (`info`, `success`, `warning`, `error`, or `loading`).
    pub kind: ToastKind,
    /// Primary toast title.
    pub title: ToastText,
    /// Optional secondary description text.
    pub description: Option<ToastText>,
    /// Auto-dismiss duration while present and not hovered (`None` keeps the toast until dismissed).
    pub duration: Option<Duration>,
    /// Optional primary action button (e.g. `"Undo"`).
    pub action: Option<ToastButton>,
    /// Optional secondary cancel button (e.g. `"Cancel"`).
    pub cancel: Option<ToastButton>,
    /// Whether the close button and swipe-to-dismiss are enabled (default `true`).
    pub dismissible: bool,
    /// Optional explicit close-button screen-reader label override (defaults to
    /// `ui_strings().dismiss(&title)`).
    pub dismiss_label: Option<SharedString>,
}

impl ToastSpec {
    /// Starts an informational toast spec with the default `4000 ms` duration.
    pub fn new(title: impl Into<ToastText>) -> Self {
        Self {
            id: None,
            kind: ToastKind::Info,
            title: title.into(),
            description: None,
            duration: Some(Duration::from_millis(TOAST_DEFAULT_DURATION_MS)),
            action: None,
            cancel: None,
            dismissible: true,
            dismiss_label: None,
        }
    }

    /// Starts an [`ToastKind::Info`] toast spec.
    pub fn info(title: impl Into<ToastText>) -> Self {
        Self::new(title).kind(ToastKind::Info)
    }

    /// Starts a [`ToastKind::Success`] toast spec.
    pub fn success(title: impl Into<ToastText>) -> Self {
        Self::new(title).kind(ToastKind::Success)
    }

    /// Starts a [`ToastKind::Warning`] toast spec.
    pub fn warning(title: impl Into<ToastText>) -> Self {
        Self::new(title).kind(ToastKind::Warning)
    }

    /// Starts an [`ToastKind::Error`] toast spec.
    pub fn error(title: impl Into<ToastText>) -> Self {
        Self::new(title).kind(ToastKind::Error)
    }

    /// Starts a persistent [`ToastKind::Loading`] toast spec (`duration = None`).
    pub fn loading(title: impl Into<ToastText>) -> Self {
        Self::new(title).kind(ToastKind::Loading).persistent()
    }

    /// Sets an explicit toast identifier (replaces any active toast with the same ID).
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the semantic [`ToastKind`].
    pub fn kind(mut self, kind: ToastKind) -> Self {
        self.kind = kind;
        self
    }

    /// Sets an optional secondary description line.
    pub fn description(mut self, description: impl Into<ToastText>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets an explicit auto-dismiss timeout (`None` makes the toast persistent).
    pub fn duration(mut self, duration: Option<Duration>) -> Self {
        self.duration = duration;
        self
    }

    /// Keeps the toast visible until dismissed manually or via [`toast_dismiss`].
    pub fn persistent(mut self) -> Self {
        self.duration = None;
        self
    }

    /// Attaches a primary action button to the toast.
    pub fn action(mut self, label: impl Into<SharedString>, on_press: impl Fn() + 'static) -> Self {
        self.action = Some(ToastButton::new(label, on_press));
        self
    }

    /// Attaches a secondary cancel button to the toast.
    pub fn cancel(mut self, label: impl Into<SharedString>, on_press: impl Fn() + 'static) -> Self {
        self.cancel = Some(ToastButton::new(label, on_press));
        self
    }

    /// Sets whether the close button and swipe-to-dismiss are enabled (default `true`).
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Overrides the close button's screen-reader label (defaults to `ui_strings().dismiss(&title)`).
    pub fn dismiss_label(mut self, label: impl Into<SharedString>) -> Self {
        self.dismiss_label = Some(label.into());
        self
    }

    /// Enqueues this toast into the current runtime's imperative toast store and returns its ID.
    pub fn show(self) -> SharedString {
        toast_show(self)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LiveCopyState {
    revision: u64,
    title: SharedString,
    description: Option<SharedString>,
    dismiss_label: Option<SharedString>,
}

#[derive(Clone)]
struct StoredToast {
    revision: u64,
    kind: ToastKind,
    title: ToastText,
    description: Option<ToastText>,
    action: Option<ToastButton>,
    cancel: Option<ToastButton>,
    dismissible: bool,
    dismiss_label: Option<SharedString>,
    live_copy: Option<Rc<RefCell<LiveCopyState>>>,
}

/// Snapshot of a mounted imperative toast returned by [`active_toasts`].
#[derive(Clone)]
pub struct ToastRecord {
    /// Unique toast identifier.
    pub id: SharedString,
    /// Monotonic revision bumped whenever a toast is pushed or replaced.
    pub revision: u64,
    /// Semantic kind.
    pub kind: ToastKind,
    /// Title text source.
    pub title: ToastText,
    /// Optional description text source.
    pub description: Option<ToastText>,
    /// Current lifecycle phase (`Starting`, `Present`, or `Ending`).
    pub status: ToastTransitionStatus,
    /// Optional action button.
    pub action: Option<ToastButton>,
    /// Optional cancel button.
    pub cancel: Option<ToastButton>,
    /// Whether the close button / swipe dismiss are enabled.
    pub dismissible: bool,
    /// Optional explicit close-button screen-reader label override.
    pub dismiss_label: Option<SharedString>,
}

impl PartialEq for ToastRecord {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.revision == other.revision
            && self.kind == other.kind
            && self.status == other.status
            && self.dismissible == other.dismissible
            && self.dismiss_label == other.dismiss_label
            && self.action.as_ref().map(|a| &a.label) == other.action.as_ref().map(|a| &a.label)
            && self.cancel.as_ref().map(|c| &c.label) == other.cancel.as_ref().map(|c| &c.label)
    }
}

struct ToastStoreInner {
    next_id: u64,
    next_revision: u64,
    manager: ToastManager<SharedString, StoredToast>,
}

impl Default for ToastStoreInner {
    fn default() -> Self {
        Self {
            next_id: 0,
            next_revision: 0,
            manager: ToastManager::new(effective_toast_motion()),
        }
    }
}

impl ToastStoreInner {
    fn allocate_id(&mut self) -> SharedString {
        self.next_id = self.next_id.wrapping_add(1);
        SharedString::from(format!("toast-{}", self.next_id))
    }

    fn allocate_revision(&mut self) -> u64 {
        self.next_revision = self.next_revision.wrapping_add(1);
        self.next_revision
    }
}

/// Per-runtime reactive toast store stored strictly in `nsh_core::prelude::global::<T>()`.
#[derive(Default, Clone)]
struct ToastStoreState {
    version: u64,
    inner: Rc<RefCell<ToastStoreInner>>,
}

fn bump_store(sig: Signal<ToastStoreState>, inner: &Rc<RefCell<ToastStoreInner>>) {
    let next_version = sig.with_untracked(|s| s.version.wrapping_add(1));
    sig.try_set(ToastStoreState {
        version: next_version,
        inner: Rc::clone(inner),
    });
}

fn record_from_entry((id, entry, status): (&SharedString, &StoredToast, ToastTransitionStatus)) -> ToastRecord {
    let (revision, dismiss_label) = match &entry.live_copy {
        Some(live) => {
            let live = live.borrow();
            (
                entry.revision.wrapping_add(live.revision),
                live.dismiss_label.clone(),
            )
        }
        None => (entry.revision, entry.dismiss_label.clone()),
    };
    ToastRecord {
        id: id.clone(),
        revision,
        kind: entry.kind,
        title: entry.title.clone(),
        description: entry.description.clone(),
        status,
        action: entry.action.clone(),
        cancel: entry.cancel.clone(),
        dismissible: entry.dismissible,
        dismiss_label,
    }
}

fn push_stored_toast(
    spec: ToastSpec,
    live_copy: Option<Rc<RefCell<LiveCopyState>>>,
) -> SharedString {
    let Some(sig) = try_global::<ToastStoreState>() else {
        return spec.id.unwrap_or_else(|| SharedString::from("toast-0"));
    };
    let inner_rc = sig.with_untracked(|s| Rc::clone(&s.inner));
    let id = {
        let mut inner = inner_rc.borrow_mut();
        if inner.manager.is_empty() {
            inner.manager = ToastManager::new(effective_toast_motion());
        }
        let id = spec
            .id
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| inner.allocate_id());
        let revision = inner.allocate_revision();
        let stored = StoredToast {
            revision,
            kind: spec.kind,
            title: spec.title,
            description: spec.description,
            action: spec.action,
            cancel: spec.cancel,
            dismissible: spec.dismissible,
            dismiss_label: spec.dismiss_label,
            live_copy,
        };
        let t = now();
        inner
            .manager
            .push(id.clone(), stored, ToastOptions::timeout(spec.duration), t);
        if try_os().is_some() && reduce_motion() {
            // Zero-duration manager promotes Starting -> Present at exact timestamp `t` with zero clock skew.
            inner.manager.advance(t, false);
        }
        id
    };
    bump_store(sig, &inner_rc);
    id
}

/// Enqueues an imperative toast into the current NSH runtime and returns its assigned ID.
///
/// Outside an entered runtime, returns the caller's ID (or `"toast-0"`) without side effects.
pub fn toast_show(spec: ToastSpec) -> SharedString {
    push_stored_toast(spec, None)
}

/// Shows an informational imperative toast with default `4000 ms` duration and returns its ID.
pub fn toast_info(title: impl Into<ToastText>) -> SharedString {
    ToastSpec::info(title).show()
}

/// Shows a success imperative toast with default `4000 ms` duration and returns its ID.
pub fn toast_success(title: impl Into<ToastText>) -> SharedString {
    ToastSpec::success(title).show()
}

/// Shows a warning imperative toast with default `4000 ms` duration and returns its ID.
pub fn toast_warning(title: impl Into<ToastText>) -> SharedString {
    ToastSpec::warning(title).show()
}

/// Shows an error imperative toast with default `4000 ms` duration and returns its ID.
pub fn toast_error(title: impl Into<ToastText>) -> SharedString {
    ToastSpec::error(title).show()
}

/// Shows a persistent loading imperative toast (`duration = None`) and returns its ID.
pub fn toast_loading(title: impl Into<ToastText>) -> SharedString {
    ToastSpec::loading(title).show()
}

/// Dismisses one imperative toast by `id`, or all active toasts when `id` is `None`.
///
/// Under `reduce_motion()`, dismissed toasts are removed immediately without waiting for exit
/// animations.
pub fn toast_dismiss(id: Option<&str>) {
    let Some(sig) = try_global::<ToastStoreState>() else {
        return;
    };
    let inner_rc = sig.with_untracked(|s| Rc::clone(&s.inner));
    let changed = {
        let mut inner = inner_rc.borrow_mut();
        let t = now();
        let did_change = match id {
            Some(target) => inner.manager.dismiss(&SharedString::from(target.to_owned()), t),
            None => !inner.manager.dismiss_all(t).is_empty(),
        };
        if did_change && try_os().is_some() && reduce_motion() {
            inner.manager.advance(t, false);
        }
        did_change
    };
    if changed {
        bump_store(sig, &inner_rc);
    }
}

/// Dismisses all active imperative toasts in the current runtime.
pub fn toast_clear() {
    toast_dismiss(None);
}

/// Advances the current runtime's imperative toast lifecycle (called periodically by [`Toaster`]).
fn advance_toast_store(paused: bool) {
    let Some(sig) = try_global::<ToastStoreState>() else {
        return;
    };
    let inner_rc = sig.with_untracked(|s| Rc::clone(&s.inner));
    let changed = {
        let mut inner = inner_rc.borrow_mut();
        if inner.manager.is_empty() {
            return;
        }
        inner.manager.advance(now(), paused).changed
    };
    if changed {
        bump_store(sig, &inner_rc);
    }
}

/// Returns all currently mounted imperative toasts in the current runtime reactively (oldest first).
pub fn active_toasts() -> Vec<ToastRecord> {
    let Some(sig) = try_global::<ToastStoreState>() else {
        return Vec::new();
    };
    sig.with(|state| {
        state
            .inner
            .borrow()
            .manager
            .iter()
            .map(record_from_entry)
            .collect()
    })
}

/// Returns up to `limit` visible non-ending imperative toasts plus any ending toasts reactively.
pub fn visible_toasts(limit: usize) -> Vec<ToastRecord> {
    let Some(sig) = try_global::<ToastStoreState>() else {
        return Vec::new();
    };
    sig.with(|state| {
        state
            .inner
            .borrow()
            .manager
            .visible(limit.max(1))
            .map(record_from_entry)
            .collect()
    })
}

/// Returns the number of currently mounted imperative toasts in the current runtime reactively.
pub fn active_toast_count() -> usize {
    let Some(sig) = try_global::<ToastStoreState>() else {
        return 0;
    };
    sig.with(|state| state.inner.borrow().manager.len())
}

// ---------------------------------------------------------------------------
// Native JS bridge module (`ToastStore`) — per-runtime imperative bridge for TSX
// ---------------------------------------------------------------------------

/// Per-runtime imperative toast store exported to TSX (`src/sonner.tsx`) so `toast(...)` calls
/// share the exact same isolated `global::<ToastStoreState>()` state as Rust callers.
#[module]
pub struct ToastStore;

#[module]
impl ToastStore {
    /// Enqueues or replaces an imperative toast in the current runtime's toast store and returns
    /// its assigned ID (allocated from the shared per-runtime counter when `id` is omitted or
    /// empty so Rust and TSX notifications never collide).
    ///
    /// Pass a negative duration or `Infinity` (or `null` for `loading`) to keep the toast visible
    /// until dismissed. Pass `null` for non-loading kinds to use the default `4000 ms` timeout.
    #[allow(clippy::too_many_arguments)]
    pub fn push(
        id: Option<String>,
        kind: ToastKind,
        title: String,
        description: Option<String>,
        duration_ms: Option<f64>,
        dismissible: Option<bool>,
        dismiss_label: Option<String>,
        action_label: Option<String>,
        on_action: Option<Callback<()>>,
        cancel_label: Option<String>,
        on_cancel: Option<Callback<()>>,
        _cx: &mut ModuleCx,
    ) -> String {
        let duration = match duration_ms {
            Some(ms) if ms.is_finite() && ms >= 0.0 => Some(Duration::from_secs_f64(ms / 1000.0)),
            Some(_) => None,
            None if kind == ToastKind::Loading => None,
            None => Some(Duration::from_millis(TOAST_DEFAULT_DURATION_MS)),
        };

        let live = Rc::new(RefCell::new(LiveCopyState {
            revision: 0,
            title: SharedString::from(title),
            description: description
                .filter(|s| !s.is_empty())
                .map(SharedString::from),
            dismiss_label: dismiss_label
                .filter(|s| !s.is_empty())
                .map(SharedString::from),
        }));
        let live_title = Rc::clone(&live);
        let live_desc = Rc::clone(&live);

        let mut spec = ToastSpec::new(ToastText::dynamic(move || live_title.borrow().title.clone()))
            .kind(kind)
            .duration(duration)
            .dismissible(dismissible.unwrap_or(true))
            .description(ToastText::dynamic(move || {
                live_desc.borrow().description.clone().unwrap_or_default()
            }));
        if let Some(id) = id.filter(|s| !s.is_empty()) {
            spec = spec.id(id);
        }
        if let Some(label) = action_label.filter(|s| !s.is_empty()) {
            let cb = on_action;
            spec = spec.action(label, move || {
                if let Some(ref callback) = cb {
                    callback.post(());
                }
            });
        }
        if let Some(label) = cancel_label.filter(|s| !s.is_empty()) {
            let cb = on_cancel;
            spec = spec.cancel(label, move || {
                if let Some(ref callback) = cb {
                    callback.post(());
                }
            });
        }
        push_stored_toast(spec, Some(live)).to_string()
    }

    /// Updates a mounted imperative toast's title, description, and dismiss label in place without
    /// resetting its timer or lifecycle phase. Returns `false` once the toast is no longer active.
    pub fn update_copy(
        id: String,
        title: String,
        description: Option<String>,
        dismiss_label: Option<String>,
        _cx: &mut ModuleCx,
    ) -> bool {
        let Some(sig) = try_global::<ToastStoreState>() else {
            return false;
        };
        let inner_rc = sig.with_untracked(|s| Rc::clone(&s.inner));
        let key = SharedString::from(id);
        let (alive, changed) = {
            let inner = inner_rc.borrow();
            match inner.manager.get(&key) {
                None => (false, false),
                Some(stored) => match &stored.live_copy {
                    None => (true, false),
                    Some(live) => {
                        let next_title = SharedString::from(title);
                        let next_desc = description
                            .filter(|s| !s.is_empty())
                            .map(SharedString::from);
                        let next_dismiss = dismiss_label
                            .filter(|s| !s.is_empty())
                            .map(SharedString::from);
                        let mut state = live.borrow_mut();
                        if state.title == next_title
                            && state.description == next_desc
                            && state.dismiss_label == next_dismiss
                        {
                            (true, false)
                        } else {
                            state.revision = state.revision.wrapping_add(1);
                            state.title = next_title;
                            state.description = next_desc;
                            state.dismiss_label = next_dismiss;
                            (true, true)
                        }
                    }
                },
            }
        };
        if changed {
            bump_store(sig, &inner_rc);
        }
        alive
    }

    /// Dismisses a single imperative toast by `id`, or all active toasts when `id` is `null`.
    pub fn dismiss(id: Option<String>, _cx: &mut ModuleCx) {
        toast_dismiss(id.as_deref());
    }

    /// Dismisses all active imperative toasts in the current runtime.
    pub fn clear(_cx: &mut ModuleCx) {
        toast_clear();
    }

    /// Returns the number of currently mounted imperative toasts in the current runtime.
    pub fn count(_cx: &mut ModuleCx) -> u32 {
        u32::try_from(active_toast_count()).unwrap_or(u32::MAX)
    }
}

// ---------------------------------------------------------------------------
// Native `Toast` and `Toaster` components
// ---------------------------------------------------------------------------

/// Props of [`Toast`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToastProps {
    /// Semantic kind (`info`, `success`, `warning`, `error`, or `loading`).
    #[prop(default)]
    pub kind: Prop<ToastKind>,
    /// Primary visible title (and default live-region `accessibility_label`).
    pub title: Prop<SharedString>,
    /// Optional secondary muted description beneath `title`.
    pub description: Prop<Option<SharedString>>,
    /// Lifecycle transition phase driving enter/exit motion (default `Present`).
    #[prop(default = ToastTransitionStatus::Present)]
    pub transition_status: Prop<ToastTransitionStatus>,
    /// Direction a swipe dismisses the toast toward (default `Some(SwipeDirection::Right)`).
    #[prop(default = Some(SwipeDirection::Right))]
    pub swipe_direction: Prop<Option<SwipeDirection>>,
    /// Swipe distance threshold in points before dismissal (default `50 pt`).
    #[prop(default = Points(50.0))]
    pub swipe_threshold: Prop<Points>,
    /// Whether the close button and swipe-to-dismiss are enabled (default `true`).
    #[prop(default = true)]
    pub dismissible: Prop<bool>,
    /// Optional screen-reader label override for the close button (defaults to
    /// `ui_strings().dismiss(&title)`).
    pub dismiss_label: Prop<Option<SharedString>>,
    /// Optional primary action button label (e.g. `"Undo"`).
    pub action_label: Prop<Option<SharedString>>,
    /// Optional secondary cancel button label (e.g. `"Cancel"`).
    pub cancel_label: Prop<Option<SharedString>>,
    /// Optional test ID for the primary action button.
    pub action_test_id: Prop<Option<SharedString>>,
    /// Optional test ID for the secondary cancel button.
    pub cancel_test_id: Prop<Option<SharedString>>,
    /// Optional test ID for the close button.
    pub close_test_id: Prop<Option<SharedString>>,
    /// Optional screen-reader announcement override; defaults to `title`.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Toast`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToastEvent {
    /// Fired when the user presses the close button or swipes the toast away.
    Dismiss,
    /// Fired when the user presses the optional primary action button.
    Action,
    /// Fired when the user presses the optional secondary cancel button.
    Cancel,
}

/// Single notification card built on `nsh_base::toast()` with live `role="alert"` screen-reader
/// announcement, semantic icon or [`crate::native::Spinner`], title, optional description,
/// optional action/cancel buttons, swipe-to-dismiss, and accessible close button with phone touch
/// slop (`touch_slop(24.0)`).
#[component]
pub fn Toast(props: ToastProps, cx: Scope<ToastEvent>) -> impl IntoElement {
    let kind = props.kind;
    let title = props.title;
    let description = props.description;
    let action_label = props.action_label;
    let cancel_label = props.cancel_label;

    let has_description = move || description.get().is_some_and(|s| !s.is_empty());
    let has_action = move || action_label.get().is_some_and(|s| !s.is_empty());
    let has_cancel = move || cancel_label.get().is_some_and(|s| !s.is_empty());
    let has_buttons = move || has_action() || has_cancel();

    let action_tid = props
        .action_test_id
        .get_untracked()
        .filter(|s| !s.is_empty());
    let cancel_tid = props
        .cancel_test_id
        .get_untracked()
        .filter(|s| !s.is_empty());
    let close_tid = props
        .close_test_id
        .get_untracked()
        .filter(|s| !s.is_empty());

    nsh_base::toast()
        .transition_status(props.transition_status)
        .swipe_direction(move || {
            if props.dismissible.get() {
                props.swipe_direction.get()
            } else {
                None
            }
        })
        .swipe_threshold(props.swipe_threshold)
        .accessibility_label(move || {
            props
                .accessibility_label
                .get()
                .filter(|s| !s.is_empty())
                .or_else(|| {
                    let t = title.get();
                    (!t.is_empty()).then_some(t)
                })
        })
        .app_class(toast_box_classes())
        .starting_class(MOTION_POPUP_HIDDEN)
        .ending_class(MOTION_POPUP_HIDDEN)
        .swiping_class("transition-none")
        .on_dismiss_request(move |_: &()| {
            if props.dismissible.get_untracked() {
                cx.emit(ToastEvent::Dismiss);
            }
        })
        .child(dynamic(move || {
            if kind.get() == ToastKind::Loading {
                spinner()
                    .app_class("mt-0.5")
                    .icon_class("text-muted-foreground")
                    .into_element()
            } else {
                icon()
                    .name(move || SharedString::from(kind.get().icon_name()))
                    .icon_class(move || {
                        Some(SharedString::from(toast_icon_classes(
                            kind.get(),
                            &control_defaults(),
                        )))
                    })
                    .into_element()
            }
        }))
        .child(
            view()
                .app_class("min-w-0 flex-1 gap-1")
                .child(text(title).app_class("text-sm font-medium text-popover-foreground"))
                .child(when(has_description, move || {
                    text(move || description.get().unwrap_or_default())
                        .app_class("text-sm text-muted-foreground")
                }))
                .child(when(has_buttons, move || {
                    let action_tid_inner = action_tid.clone();
                    let cancel_tid_inner = cancel_tid.clone();
                    view()
                        .app_class("mt-1.5 flex-row flex-wrap items-center gap-2")
                        .child(when(has_action, move || {
                            let tid = action_tid_inner.clone();
                            button()
                                .when_some(tid, |b, id| b.test_id(&id))
                                .variant(ButtonVariant::Default)
                                .size(ButtonSize::Xs)
                                .on_press(move |_: &()| cx.emit(ToastEvent::Action))
                                .child(text(move || action_label.get().unwrap_or_default()))
                        }))
                        .child(when(has_cancel, move || {
                            let tid = cancel_tid_inner.clone();
                            button()
                                .when_some(tid, |b, id| b.test_id(&id))
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Xs)
                                .on_press(move |_: &()| cx.emit(ToastEvent::Cancel))
                                .child(text(move || cancel_label.get().unwrap_or_default()))
                        }))
                })),
        )
        .child(when(move || props.dismissible.get(), move || {
            let tid = close_tid.clone();
            button()
                .when_some(tid, |b, id| b.test_id(&id))
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconXs)
                .hit_slop(move || current_touch_slop(TOAST_CLOSE_BUTTON_SIZE))
                .accessibility_label(move || {
                    props
                        .dismiss_label
                        .get()
                        .filter(|s| !s.is_empty())
                        .or_else(|| {
                            let t = title.get();
                            Some(SharedString::from(ui_strings().dismiss(&t)))
                        })
                })
                .on_press(move |_: &()| cx.emit(ToastEvent::Dismiss))
                .child(icon().name("x").icon_class("text-muted-foreground"))
        }))
}

/// Props of [`Toaster`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToasterProps {
    /// Viewport edge where the toast stack anchors (default `Anchor::BottomRight`).
    #[prop(default = Anchor::BottomRight)]
    pub placement: Prop<Anchor>,
    /// Whether Escape dismisses the stack (default `false`, keeping Escape for dialogs and menus).
    #[prop(default)]
    pub close_on_escape: Prop<bool>,
    /// Maximum number of non-ending imperative toasts visible at once (default `3`).
    #[prop(default = 3)]
    pub visible_toasts: Prop<usize>,
    /// When `true`, renders the caller's controlled `children` instead of reading the per-runtime
    /// imperative toast store.
    #[prop(default)]
    pub controlled: Prop<bool>,
    /// In `controlled` mode, whether at least one toast is present (controls overlay mounting).
    #[prop(default)]
    pub has_toasts: Prop<bool>,
    /// Optional test ID for the outer overlay (defaults to `"toast-overlay"`).
    pub overlay_test_id: Prop<Option<SharedString>>,
    /// Optional test ID for the inner `ToastStack` (defaults to `"toast-stack"`).
    pub stack_test_id: Prop<Option<SharedString>>,
    /// Controlled [`Toast`] children rendered lazily while `controlled` and `has_toasts` are true.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`Toaster`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToasterEvent {
    /// Fired when the user hovers or touches the stack to expand or collapse it.
    #[args(expanded)]
    ExpandedChange(bool),
    /// Fired when the stack requests clearing all toasts (when `close_on_escape` is enabled).
    ClearAll,
}

/// Toast viewport overlay and stack (`sonner`) built on `nsh_core::prelude::overlay()` and
/// `nsh_base::toast_stack()`.
///
/// Honors safe-area insets on `375 pt` phones (`pb-[calc(env(safe-area-inset-bottom)+16px)]`),
/// fits narrow panels smoothly (`w-full max-w-90` -> `360 pt` max on desktop), supports both
/// imperative per-runtime toasts (`toast_show` / `toast_success` / `toast_dismiss`) and controlled
/// declarative stacks, and never registers with `overlay_open()`.
#[component]
pub fn Toaster(props: ToasterProps, cx: Scope<ToasterEvent>) -> impl IntoElement {
    let controlled = props.controlled;
    let visible_limit = props.visible_toasts;
    let imperative_items = computed(move || {
        if controlled.get() {
            Vec::new()
        } else {
            visible_toasts(visible_limit.get())
        }
    });
    let show_overlay = computed(move || {
        if controlled.get() {
            props.has_toasts.get()
        } else {
            !imperative_items.with(Vec::is_empty)
        }
    });

    let overlay_tid = props
        .overlay_test_id
        .get_untracked()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| SharedString::from("toast-overlay"));
    let stack_tid = props
        .stack_test_id
        .get_untracked()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| SharedString::from("toast-stack"));

    when(show_overlay, move || {
        let expanded = signal(false);
        if !controlled.get_untracked() {
            // Advance imperative lifecycle only while the overlay is mounted; automatically
            // cancelled when the last toast disappears and this `when` branch unmounts.
            let _timer = set_interval(Duration::from_millis(50), move || {
                advance_toast_store(expanded.get_untracked());
            });
        }

        let overlay_id = overlay_tid.clone();
        let stack_id = stack_tid.clone();
        let is_controlled = controlled.get_untracked();

        overlay()
            .test_id(&overlay_id)
            .app_class(move || Some(SharedString::from(toaster_overlay_classes(props.placement.get()))))
            .pointer_events(PointerEvents::BoxNone)
            .child(
                nsh_base::toast_stack()
                    .test_id(&stack_id)
                    .placement(props.placement)
                    .close_on_escape(props.close_on_escape)
                    .motion(effective_toast_motion)
                    .app_class(TOAST_STACK_CLASS)
                    .pointer_events(PointerEvents::Auto)
                    .on_expanded_change(move |&is_expanded: &bool| {
                        expanded.set(is_expanded);
                        cx.emit(ToasterEvent::ExpandedChange(is_expanded));
                    })
                    .on_cancel(move |_: &()| {
                        if !controlled.get_untracked() {
                            toast_clear();
                        }
                        cx.emit(ToasterEvent::ClearAll);
                    })
                    .when(is_controlled, |stack| stack.child(props.children))
                    .when(!is_controlled, |stack| {
                        stack.child(each(
                            imperative_items,
                            |item| item.id.clone(),
                            move |item, _| {
                                let id = item.with_untracked(|entry| entry.id.clone());
                                let dismiss_id = id.clone();
                                let action_id = id.clone();
                                let cancel_id = id.clone();
                                let root_tid = format!("toast-item-{id}");
                                let close_tid = format!("toast-item-{id}-close");
                                let action_tid = format!("toast-item-{id}-action");
                                let cancel_tid = format!("toast-item-{id}-cancel");

                                toast()
                                    .test_id(&root_tid)
                                    .kind(move || item.get().kind)
                                    .title(move || item.with(|entry| entry.title.read()))
                                    .description(move || {
                                        item.with(|entry| {
                                            entry.description.as_ref().map(ToastText::read)
                                        })
                                    })
                                    .transition_status(move || item.get().status)
                                    .dismissible(move || item.get().dismissible)
                                    .dismiss_label(move || {
                                        item.with(|entry| entry.dismiss_label.clone())
                                    })
                                    .action_label(move || {
                                        item.with(|entry| {
                                            entry.action.as_ref().map(|a| a.label.clone())
                                        })
                                    })
                                    .cancel_label(move || {
                                        item.with(|entry| {
                                            entry.cancel.as_ref().map(|c| c.label.clone())
                                        })
                                    })
                                    .close_test_id(close_tid)
                                    .action_test_id(action_tid)
                                    .cancel_test_id(cancel_tid)
                                    .on_dismiss(move |_: &()| {
                                        toast_dismiss(Some(&dismiss_id));
                                    })
                                    .on_action(move |_: &()| {
                                        let btn = item.with_untracked(|entry| entry.action.clone());
                                        if let Some(action) = btn {
                                            action.invoke();
                                        }
                                        toast_dismiss(Some(&action_id));
                                    })
                                    .on_cancel(move |_: &()| {
                                        let btn = item.with_untracked(|entry| entry.cancel.clone());
                                        if let Some(cancel) = btn {
                                            cancel.invoke();
                                        }
                                        toast_dismiss(Some(&cancel_id));
                                    })
                            },
                        ))
                    }),
            )
    })
}
