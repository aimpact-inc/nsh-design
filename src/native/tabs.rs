//! Native Rust `Tabs`, `TabsList`, `TabsTrigger`, and `TabsContent` components built on
//! `nsh_base::{tabs, tab}`, sharing `default` (segmented pill track), `line`, and `chips` variants
//! plus ergonomic typed [`TabsStyle`] / [`TabStyle`] host-element `.apply(...)` recipes.

use std::rc::Rc;

use nsh_core::element::{JsHost, JsIn, JsKind, JsOwned, JsValue, PropError, TsTypes};
use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

use crate::native::foreground::provide_foreground;
use crate::native::icon_motion::plays_icons;
use crate::recipes::{FOCUS_RING, MOTION_COLOR, cn};

/// Root container classes for [`Tabs`].
pub const TABS_ROOT_CLASS: &str = "gap-2";

/// Panel container classes for [`TabsContent`].
pub const TABS_CONTENT_CLASS: &str = "flex-1";

/// Visual track and indicator preset for [`TabsList`] (shared between Rust and TSX).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum TabsListVariant {
    /// Segmented pill track (`muted` track with a raised sliding `background` thumb; also suitable
    /// for segmented switchers such as `fin-ui#88`).
    #[default]
    Default,
    /// Underline tab strip with a sliding bottom bar.
    Line,
    /// Unfilled chip tab strip for panel headers.
    Chips,
}

impl TabsListVariant {
    /// All three supported [`TabsListVariant`] presets.
    pub const ALL: [Self; 3] = [Self::Default, Self::Line, Self::Chips];

    /// Returns the canonical variant string (`"default"`, `"line"`, or `"chips"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Line => "line",
            Self::Chips => "chips",
        }
    }
}

/// Controlled or uncontrolled active tab value for [`Tabs`].
///
/// Omitting `value` (`Uncontrolled` / JS `undefined`) lets [`Tabs`] manage the active tab
/// internally starting from `default_value`; passing `Controlled(None)` (JS `null`) or
/// `Controlled(Some(v))` (JS `string`) makes the caller own selection.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum TabsValue {
    /// Uncontrolled mode: [`Tabs`] manages its active tab internally starting from `default_value`.
    #[default]
    Uncontrolled,
    /// Controlled mode: the caller owns the active tab (`None` means no tab is selected).
    Controlled(Option<SharedString>),
}

impl From<Option<SharedString>> for TabsValue {
    fn from(value: Option<SharedString>) -> Self {
        Self::Controlled(value)
    }
}

impl From<Option<String>> for TabsValue {
    fn from(value: Option<String>) -> Self {
        Self::Controlled(value.map(SharedString::from))
    }
}

impl From<Option<&'static str>> for TabsValue {
    fn from(value: Option<&'static str>) -> Self {
        Self::Controlled(value.map(SharedString::from))
    }
}

impl From<SharedString> for TabsValue {
    fn from(value: SharedString) -> Self {
        Self::Controlled(Some(value))
    }
}

impl From<String> for TabsValue {
    fn from(value: String) -> Self {
        Self::Controlled(Some(value.into()))
    }
}

impl From<&'static str> for TabsValue {
    fn from(value: &'static str) -> Self {
        Self::Controlled(Some(value.into()))
    }
}

impl JsValue for TabsValue {
    fn ts_type(_types: &mut TsTypes) -> String {
        "string | null".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined => Ok(Self::Uncontrolled),
            JsKind::Null => Ok(Self::Controlled(None)),
            _ => value
                .as_string()
                .map(|s| Self::Controlled(Some(s.into())))
                .ok_or_else(|| value.expected("a string or null")),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Uncontrolled => Ok(JsOwned::new(host, host.undefined())),
            Self::Controlled(value) => value.to_js(host),
        }
    }
}

/// Returns the tab-list container Tailwind classes for `variant`.
pub const fn tabs_list_classes(variant: TabsListVariant) -> &'static str {
    match variant {
        TabsListVariant::Default => {
            "h-9 flex-row items-center self-start rounded-lg bg-muted p-[3px]"
        }
        TabsListVariant::Line => {
            "h-9 flex-row items-center gap-1 self-start border-b border-border"
        }
        TabsListVariant::Chips => "flex-row items-center gap-1 min-w-0",
    }
}

/// Returns the sliding indicator Tailwind classes for `variant`.
pub const fn tabs_indicator_classes(variant: TabsListVariant) -> &'static str {
    match variant {
        TabsListVariant::Default => {
            "inset-y-[3px] rounded-md bg-background shadow-sm dark:border dark:border-input dark:bg-input/30"
        }
        TabsListVariant::Line => "bottom-0 h-0.5 bg-foreground",
        TabsListVariant::Chips => {
            "inset-y-0 rounded-md border border-border bg-background shadow-xs dark:border-input dark:bg-input/30"
        }
    }
}

/// Computes the tab trigger box Tailwind classes for `variant`.
pub fn tabs_trigger_classes(variant: TabsListVariant) -> String {
    let variant_cls = match variant {
        TabsListVariant::Default => "h-full flex-auto",
        TabsListVariant::Line => "h-full px-2",
        TabsListVariant::Chips => "h-8 gap-1 px-2 hover:bg-accent",
    };
    cn(&[
        "flex-row items-center justify-center gap-1.5 rounded-md px-2 disabled:opacity-50",
        variant_cls,
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// Returns the reactive foreground ink utility class for a [`TabsTrigger`].
pub const fn tabs_trigger_foreground(selected: bool) -> &'static str {
    if selected {
        "text-foreground"
    } else {
        "text-muted-foreground"
    }
}

/// Computes the single-line label text classes for a [`TabsTrigger`].
pub fn tabs_trigger_text_classes(selected: bool) -> String {
    cn(&[
        "min-w-0 shrink text-sm font-medium line-clamp-1",
        tabs_trigger_foreground(selected),
    ])
}

/// Composable typed Rust tab-list recipe for host-owned `nsh_base::tabs()` elements (e.g.
/// `gen-ui#64` / `fin-ui#88` segmented switchers) that want `nsh-design` track and sliding
/// indicator styling without adding a wrapper or losing ownership of `test_id`, `element_ref`,
/// or `orientation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TabsStyle {
    /// Visual track and sliding indicator preset (`Default`, `Line`, or `Chips`).
    pub variant: TabsListVariant,
}

/// Starts a typed [`TabsStyle`] recipe builder.
pub const fn tabs_style() -> TabsStyle {
    TabsStyle {
        variant: TabsListVariant::Default,
    }
}

impl TabsStyle {
    /// Sets the tab-list visual variant (`Default` segmented pill track, `Line` underline, or
    /// `Chips`).
    pub const fn variant(mut self, variant: TabsListVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Returns the tab-list track classes (`tabs_list_classes`).
    pub const fn list_class(self) -> &'static str {
        tabs_list_classes(self.variant)
    }

    /// Alias for [`Self::list_class`] matching `CardStyle::class` and `InputStyle::class`.
    pub const fn class(self) -> &'static str {
        self.list_class()
    }

    /// Returns the sliding indicator classes (`tabs_indicator_classes`).
    pub const fn indicator_class(self) -> &'static str {
        tabs_indicator_classes(self.variant)
    }

    /// Applies reactive track `.app_class(...)` and `.indicator_class(...)` directly to a
    /// host-owned `nsh_base::tabs()` element with zero wrapper.
    pub fn apply(self, element: nsh_base::TabsElement) -> nsh_base::TabsElement {
        element
            .app_class(move || Some(SharedString::from(self.list_class())))
            .indicator_class(move || Some(SharedString::from(self.indicator_class())))
    }
}

/// Composable typed Rust tab-trigger recipe for host-owned `nsh_base::tab()` elements (e.g.
/// `gen-ui#64` / `fin-ui#88`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TabStyle {
    /// Enclosing tab-list visual variant (`Default`, `Line`, or `Chips`).
    pub variant: TabsListVariant,
    /// Whether this tab is currently selected (selects `text-foreground` vs
    /// `text-muted-foreground` for [`Self::foreground_class`] and [`Self::text_class`]).
    pub selected: bool,
}

/// Starts a typed [`TabStyle`] recipe builder.
pub const fn tab_style() -> TabStyle {
    TabStyle {
        variant: TabsListVariant::Default,
        selected: false,
    }
}

impl TabStyle {
    /// Sets the enclosing tab-list variant (`Default`, `Line`, or `Chips`).
    pub const fn variant(mut self, variant: TabsListVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets whether this tab is currently selected for text and foreground helpers.
    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Resolves the tab trigger box classes (`tabs_trigger_classes`).
    pub fn box_class(self) -> String {
        tabs_trigger_classes(self.variant)
    }

    /// Alias for [`Self::box_class`] matching `CardStyle::class` and `InputStyle::class`.
    pub fn class(self) -> String {
        self.box_class()
    }

    /// Returns the reactive ink utility class (`text-foreground` when selected, else
    /// `text-muted-foreground`).
    pub const fn foreground_class(self) -> &'static str {
        tabs_trigger_foreground(self.selected)
    }

    /// Resolves the single-line label text classes (`min-w-0 shrink text-sm font-medium
    /// line-clamp-1` plus [`Self::foreground_class`]).
    pub fn text_class(self) -> String {
        tabs_trigger_text_classes(self.selected)
    }

    /// Applies reactive trigger `.app_class(...)` directly to any host-owned element (such as
    /// `nsh_base::tab()`) with zero wrapper.
    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(self.box_class())))
    }
}

fn edge_insets_from_opt(slop: Option<f32>) -> EdgeInsets {
    match slop.filter(|v| v.is_finite() && *v > 0.0) {
        Some(v) => EdgeInsets::all(px(v)),
        None => EdgeInsets::default(),
    }
}

#[derive(Clone)]
struct TabsStateCtx {
    value: Memo<Option<SharedString>>,
    select: Rc<dyn Fn(SharedString)>,
}

/// Reactive [`TabsListVariant`] context provided by [`TabsList`] and read by [`TabsTrigger`].
#[derive(Clone, Copy)]
pub struct TabsListVariantCtx(Memo<TabsListVariant>);

impl TabsListVariantCtx {
    /// Reads the enclosing [`TabsList`]'s active variant reactively.
    pub fn get(self) -> TabsListVariant {
        self.0.get()
    }
}

/// Reads the nearest ancestor [`TabsList`]'s [`TabsListVariant`], defaulting to
/// [`TabsListVariant::Default`].
pub fn use_tabs_list_variant() -> TabsListVariant {
    use_context::<TabsListVariantCtx>()
        .map(TabsListVariantCtx::get)
        .unwrap_or_default()
}

/// Props of [`Tabs`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsProps {
    /// Controlled active tab value (`Controlled(None)` / JS `null` for none selected; omit /
    /// `Uncontrolled` to let [`Tabs`] manage its own active tab from `default_value`).
    #[prop(default)]
    pub value: Prop<TabsValue>,
    /// Initial active tab value when operating in uncontrolled mode.
    pub default_value: Prop<Option<SharedString>>,
    /// [`TabsList`] and [`TabsContent`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`Tabs`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabsEvent {
    /// Emitted once whenever the selected tab changes (pointer press or roving keyboard focus),
    /// carrying the newly selected tab's `value`. Pressing an already-selected tab does not emit
    /// a duplicate event.
    #[args(value)]
    ValueChange(SharedString),
}

/// Tab set root coordinating the selected tab across [`TabsList`], [`TabsTrigger`], and
/// [`TabsContent`] with controlled/uncontrolled selection and single-event-per-change delivery.
#[component]
pub fn Tabs(props: TabsProps, cx: Scope<TabsEvent>) -> impl IntoElement {
    let internal = signal(props.default_value.get_untracked());
    let value_prop = props.value;

    let current = computed(move || match value_prop.get() {
        TabsValue::Controlled(v) => v,
        TabsValue::Uncontrolled => internal.get(),
    });

    let select: Rc<dyn Fn(SharedString)> = Rc::new(move |next: SharedString| {
        if current.get_untracked().as_deref() == Some(next.as_ref()) {
            return;
        }
        if matches!(value_prop.get_untracked(), TabsValue::Uncontrolled) {
            internal.set(Some(next.clone()));
        }
        cx.emit(TabsEvent::ValueChange(next));
    });

    provide_context(TabsStateCtx {
        value: current,
        select,
    });

    view().app_class(TABS_ROOT_CLASS).child(props.children)
}

/// Props of [`TabsList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsListProps {
    /// Visual track and sliding indicator variant (`"default"`, `"line"`, or `"chips"`).
    #[prop(default)]
    pub variant: Prop<TabsListVariant>,
    /// Roving arrow-key orientation (`horizontal` by default; read when the list mounts).
    pub orientation: Prop<Option<Axis>>,
    /// Screen-reader name announced when entering the tab list.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`TabsTrigger`] children (and optional layout wrappers around them).
    pub children: Prop<Children>,
}

/// WAI-ARIA tab list built on `nsh_base::tabs()` with roving arrow/Home/End keyboard navigation,
/// animated sliding indicator (`View::follow`, instant under reduced motion), and inherited
/// [`TabsListVariantCtx`].
#[component]
pub fn TabsList(props: TabsListProps) -> impl IntoElement {
    let variant = computed(move || props.variant.get());
    provide_context(TabsListVariantCtx(variant));

    nsh_base::tabs()
        .orientation(move || Some(props.orientation.get().unwrap_or(Axis::Horizontal)))
        .accessibility_label(props.accessibility_label)
        .indicator_class(move || Some(SharedString::from(tabs_indicator_classes(variant.get()))))
        .app_class(move || Some(SharedString::from(tabs_list_classes(variant.get()))))
        .child(props.children)
}

/// Props of [`TabsTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsTriggerProps {
    /// Tab value matched against the enclosing [`Tabs`]'s active value.
    pub value: Prop<SharedString>,
    /// Optional explicit selected override (used by thin TSX adapters or standalone tabs; defaults
    /// to matching `value` against the enclosing [`Tabs`]).
    pub selected: Prop<Option<bool>>,
    /// Optional explicit variant override (defaults to the enclosing [`TabsList`]'s variant).
    pub variant: Prop<Option<TabsListVariant>>,
    /// Disables presses, skips the tab in roving arrow navigation, and applies `disabled:` styles.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional screen-reader name override when children carry no readable text (e.g. icon-only).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional supplementary screen-reader description read after the tab's name.
    pub accessibility_description: Prop<Option<SharedString>>,
    /// Optional hit-slop expansion in points around a compact trigger.
    pub hit_slop: Prop<Option<f32>>,
    /// Single-line tab label, optionally paired with a Lucide [`crate::native::Icon`] or
    /// [`crate::native::Badge`].
    pub children: Prop<Children>,
}

/// Events emitted by [`TabsTrigger`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabsTriggerEvent {
    /// Emitted when this tab is activated by pointer press or roving keyboard focus.
    Press,
}

/// Individual tab button built on `nsh_base::tab()` with variant sizing (`default`/`line`/`chips`),
/// reactive `ForegroundCtx` (`text-foreground` when selected, `text-muted-foreground` otherwise),
/// automatic text child styling, and single-delivery selection via the enclosing [`Tabs`].
#[component]
pub fn TabsTrigger(props: TabsTriggerProps, cx: Scope<TabsTriggerEvent>) -> impl IntoElement {
    let tabs = use_context::<TabsStateCtx>();
    let tabs_for_selected = tabs.clone();
    let value = props.value;

    let is_selected = computed(move || {
        props.selected.get().unwrap_or_else(|| {
            tabs_for_selected
                .as_ref()
                .and_then(|ctx| ctx.value.get())
                .is_some_and(|active| active == value.get())
        })
    });

    let effective_variant =
        computed(move || props.variant.get().unwrap_or_else(use_tabs_list_variant));

    provide_foreground(move || SharedString::from(tabs_trigger_foreground(is_selected.get())));

    plays_icons(nsh_base::tab(), move || props.disabled.get())
        .selected(is_selected)
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .accessibility_description(props.accessibility_description)
        .hit_slop(move || edge_insets_from_opt(props.hit_slop.get()))
        .app_class(move || {
            // Put only inheritable typography on the tab container (keeping `min-w-0 shrink
            // line-clamp-1` on text nodes only so the tab button's own flex sizing stays intact).
            Some(SharedString::from(cn(&[
                &tabs_trigger_classes(effective_variant.get()),
                "text-sm font-medium",
                tabs_trigger_foreground(is_selected.get()),
            ])))
        })
        .on_press(move |_: &()| {
            if let Some(ref ctx) = tabs {
                (ctx.select)(value.get_untracked());
            }
            cx.emit(TabsTriggerEvent::Press);
        })
        .children_each(props.children, move |child, _| {
            if child.__is_string() {
                text("")
                    .app_class(move || {
                        Some(SharedString::from(tabs_trigger_text_classes(
                            is_selected.get(),
                        )))
                    })
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
}

/// Props of [`TabsContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsContentProps {
    /// Tab value matched against the enclosing [`Tabs`]'s active value.
    pub value: Prop<SharedString>,
    /// Optional explicit visibility override (used by thin TSX adapters; defaults to matching
    /// `value` against the enclosing [`Tabs`]).
    pub active: Prop<Option<bool>>,
    /// Panel contents displayed while this tab is active.
    pub children: Prop<Children>,
}

/// Tab panel shown while its matching [`TabsTrigger`] (`value`) is selected inside an enclosing
/// [`Tabs`]. Inactive panels take no layout space (`hidden`) and are hidden from screen readers.
#[component]
pub fn TabsContent(props: TabsContentProps) -> impl IntoElement {
    let tabs = use_context::<TabsStateCtx>();
    let value = props.value;

    let active = computed(move || {
        props.active.get().unwrap_or_else(|| {
            tabs.as_ref()
                .and_then(|ctx| ctx.value.get())
                .is_some_and(|current| current == value.get())
        })
    });

    view()
        .app_class(TABS_CONTENT_CLASS)
        .style_when(move || !active.get(), |s| s.hidden())
        .accessibility_elements_hidden(move || !active.get())
        .child(when(active, move || props.children))
}
