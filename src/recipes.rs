//! Single-authority class recipes, typed Rust style builders, and the `Recipes` native module.
//!
//! Every D1 control (`Card`, `Badge`, `StatusIcon`, `Button`, `IconButton`, `Icon`) derives its
//! Tailwind classes from the pure functions in this module — used directly by Rust controls
//! (`.app_class(...)`), by pure-Rust consumers via typed builders ([`card_style`], [`badge_style`],
//! [`button_style`]), and by TSX helpers (`cardVariants`, `buttonVariants`, `buttonText`) via
//! [`Recipes`].

use nsh_core::prelude::{Element, PropEnum, SharedString, module};

use crate::controls::{CardRadius, ControlDefaults, DarkSelection, StatusColors};
use crate::material::{
    GlassMaterial, current_floating_surface, current_glass_material, floating_surface_class,
    glass_material_for, parse_major_version,
};
use crate::runtime::{active_color_class, active_destructive_text, control_defaults};
use crate::tokens::ColorProperty;

/// Focus ring shared by interactive controls.
pub const FOCUS_RING: &str =
    "focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50";

/// Focus-within ring shared by composite field containers.
pub const FOCUS_WITHIN_RING: &str =
    "focus-within:border-ring focus-within:ring-[3px] focus-within:ring-ring/50";

/// Shared color transition (disabled under reduced motion).
pub const MOTION_COLOR: &str = "transition-colors duration-100 ease-out motion-reduce:transition-none";

/// Shared press scale transition (disabled under reduced motion).
pub const MOTION_PRESS: &str = "transition-all duration-150 ease-out active:scale-[0.98] motion-reduce:transition-none motion-reduce:active:scale-100";

/// Shared switch thumb transform transition (disabled under reduced motion).
pub const MOTION_THUMB: &str = "transition-transform duration-200 ease-in-out motion-reduce:transition-none";

/// Shared popup transition (disabled under reduced motion).
pub const MOTION_POPUP: &str = "transition-all duration-150 ease-out motion-reduce:transition-none";

/// Shared popup hidden transition state.
pub const MOTION_POPUP_HIDDEN: &str = "opacity-0 scale-95";

/// Layout classes for `CardHeader` without a trailing action slot.
pub const CARD_HEADER_CLASS: &str = "relative gap-1.5";
/// Layout classes for `CardHeader` when an `action` slot is supplied.
pub const CARD_HEADER_WITH_ACTION_CLASS: &str = "flex-row items-start gap-2";
/// Typography classes for `CardDescription`.
pub const CARD_DESCRIPTION_CLASS: &str = "text-sm text-muted-foreground";
/// Layout classes for `CardAction`.
pub const CARD_ACTION_CLASS: &str = "absolute right-0 top-0";
/// Layout classes for `CardContent`.
pub const CARD_CONTENT_CLASS: &str = "gap-3";
/// Layout classes for `CardFooter`.
pub const CARD_FOOTER_CLASS: &str = "flex-row items-center gap-2";

/// Joins non-empty class slices with single spaces (matching `cn()` in `src/utils.tsx`).
pub fn cn(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(trimmed);
    }
    out
}

// ---------------------------------------------------------------------------
// Card recipes & typed builder
// ---------------------------------------------------------------------------

/// Padding and heading scale of a [`crate::native::Card`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum CardSize {
    /// 24 pt padding and `text-base` titles.
    #[default]
    Default,
    /// 16 pt padding and `text-sm` titles.
    Sm,
    /// 12 pt padding and `text-sm` titles.
    Xs,
}

impl CardSize {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Xs => "xs",
        }
    }
}

/// Visual surface of a [`crate::native::Card`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum CardVariant {
    #[default]
    Default,
    Muted,
    Warning,
}

impl CardVariant {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Muted => "muted",
            Self::Warning => "warning",
        }
    }
}

/// Computes the exact Tailwind surface classes for a card given explicit [`ControlDefaults`].
pub fn card_variants(variant: CardVariant, size: CardSize, defaults: &ControlDefaults) -> String {
    let radius = match defaults.effective_card_radius() {
        CardRadius::Xl => "rounded-xl",
        CardRadius::Lg => "rounded-lg",
    };
    let variant_cls = match variant {
        CardVariant::Default => "border-border bg-card shadow-sm",
        CardVariant::Muted => "border-transparent bg-muted",
        CardVariant::Warning => "border-warning/60 bg-card shadow-sm",
    };
    let size_cls = match size {
        CardSize::Default => "gap-6 p-6",
        CardSize::Sm => "gap-4 p-4",
        CardSize::Xs => "gap-2 p-3",
    };
    cn(&["border", radius, variant_cls, size_cls])
}

/// Computes the card surface classes using the current runtime's scoped [`ControlDefaults`].
pub fn card_class(variant: CardVariant, size: CardSize) -> String {
    card_variants(variant, size, &control_defaults())
}

/// Computes the typography classes for `CardTitle` at the given inherited [`CardSize`].
pub const fn card_title_classes(size: CardSize) -> &'static str {
    match size {
        CardSize::Default => "text-base font-semibold leading-snug text-card-foreground",
        CardSize::Sm | CardSize::Xs => "text-sm font-semibold leading-snug text-card-foreground",
    }
}

/// Composable typed Rust card recipe for host-owned views (e.g. `gen-ui#64` / `fin-ui#88`) that
/// want `nsh-design` card styling without adding a wrapper view or losing their own `test_id`,
/// `element_ref`, or `role`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CardStyle {
    pub variant: CardVariant,
    pub size: CardSize,
}

/// Starts a typed [`CardStyle`] recipe builder.
pub const fn card_style() -> CardStyle {
    CardStyle {
        variant: CardVariant::Default,
        size: CardSize::Default,
    }
}

impl CardStyle {
    pub const fn variant(mut self, variant: CardVariant) -> Self {
        self.variant = variant;
        self
    }

    pub const fn size(mut self, size: CardSize) -> Self {
        self.size = size;
        self
    }

    /// Resolves the Tailwind class string using explicit [`ControlDefaults`].
    pub fn class_with(self, defaults: &ControlDefaults) -> String {
        card_variants(self.variant, self.size, defaults)
    }

    /// Resolves the Tailwind class string using the active runtime's [`ControlDefaults`].
    pub fn class(self) -> String {
        card_class(self.variant, self.size)
    }

    /// Applies reactive `.app_class(...)` directly to any host-owned element with zero wrapper.
    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(card_class(self.variant, self.size))))
    }
}

// ---------------------------------------------------------------------------
// Badge & StatusIcon recipes & typed builder
// ---------------------------------------------------------------------------

/// Visual tone of a [`crate::native::Badge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Success,
    Warning,
    Danger,
    Info,
}

impl BadgeVariant {
    pub const ALL: [Self; 9] = [
        Self::Default,
        Self::Secondary,
        Self::Destructive,
        Self::Outline,
        Self::Ghost,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Info,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Secondary => "secondary",
            Self::Destructive => "destructive",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Info => "info",
        }
    }
}

/// Computes the outer pill classes of a badge.
pub fn badge_box(variant: BadgeVariant) -> String {
    let variant_cls = match variant {
        BadgeVariant::Default => "border-transparent bg-primary",
        BadgeVariant::Secondary => "border-transparent bg-secondary",
        BadgeVariant::Destructive => "border-transparent bg-destructive dark:bg-destructive/60",
        BadgeVariant::Outline => "border-border",
        BadgeVariant::Ghost => "border-transparent px-0",
        BadgeVariant::Success => "border-transparent bg-success/15",
        BadgeVariant::Warning => "border-transparent bg-warning/15",
        BadgeVariant::Danger => "border-transparent bg-destructive/15",
        BadgeVariant::Info => "border-transparent bg-info/15",
    };
    cn(&[
        "h-5 w-fit shrink-0 flex-row items-center justify-center gap-1 rounded-full border px-2",
        variant_cls,
    ])
}

/// Opaque card underlay classes used when `Badge` has `over_picture = true`.
pub const fn badge_underlay_box() -> &'static str {
    "w-fit rounded-full bg-card"
}

/// Computes the foreground color utility class for a badge variant.
pub fn badge_foreground(
    variant: BadgeVariant,
    defaults: &ControlDefaults,
    destructive_fg: &str,
) -> String {
    let status = defaults.status_text();
    match variant {
        BadgeVariant::Default => "text-primary-foreground".to_owned(),
        BadgeVariant::Secondary => "text-secondary-foreground".to_owned(),
        BadgeVariant::Destructive => destructive_fg.to_owned(),
        BadgeVariant::Outline => "text-foreground".to_owned(),
        BadgeVariant::Ghost => "text-muted-foreground".to_owned(),
        BadgeVariant::Success => status.success.to_owned(),
        BadgeVariant::Warning => status.warning.to_owned(),
        BadgeVariant::Danger => status.danger.to_owned(),
        BadgeVariant::Info => status.info.to_owned(),
    }
}

/// Computes the inherited foreground classes (`size-3 <color>`) passed to icons inside a badge.
pub fn badge_icon_foreground(
    variant: BadgeVariant,
    defaults: &ControlDefaults,
    destructive_fg: &str,
) -> String {
    let fg = badge_foreground(variant, defaults, destructive_fg);
    cn(&["size-3", &fg])
}

/// Computes the text label classes (`text-xs font-medium leading-snug <color>`) inside a badge.
pub fn badge_text(
    variant: BadgeVariant,
    defaults: &ControlDefaults,
    destructive_fg: &str,
) -> String {
    let fg = badge_foreground(variant, defaults, destructive_fg);
    cn(&["text-xs font-medium leading-snug", &fg])
}

/// Composable typed Rust badge recipe for pure-Rust consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BadgeStyle {
    pub variant: BadgeVariant,
}

/// Starts a typed [`BadgeStyle`] recipe builder.
pub const fn badge_style() -> BadgeStyle {
    BadgeStyle {
        variant: BadgeVariant::Default,
    }
}

impl BadgeStyle {
    pub const fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn box_class(self) -> String {
        badge_box(self.variant)
    }

    pub fn text_class(self) -> String {
        badge_text(self.variant, &control_defaults(), &active_destructive_text())
    }

    pub fn icon_foreground_class(self) -> String {
        badge_icon_foreground(self.variant, &control_defaults(), &active_destructive_text())
    }

    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(badge_box(self.variant))))
    }
}

/// Semantic tone of a [`crate::native::StatusIcon`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum StatusTone {
    Success,
    Warning,
    Destructive,
    Info,
    Accent,
    Muted,
    #[default]
    Unknown,
}

impl StatusTone {
    pub const ALL: [Self; 7] = [
        Self::Success,
        Self::Warning,
        Self::Destructive,
        Self::Info,
        Self::Accent,
        Self::Muted,
        Self::Unknown,
    ];
}

/// Lucide icon name paired with each [`StatusTone`].
pub const fn status_icon_name(tone: StatusTone) -> &'static str {
    match tone {
        StatusTone::Success => "circle-check",
        StatusTone::Warning => "triangle-alert",
        StatusTone::Destructive => "circle-x",
        StatusTone::Info => "circle-dot",
        StatusTone::Accent => "circle-alert",
        StatusTone::Muted => "circle",
        StatusTone::Unknown => "circle-dashed",
    }
}

/// Computes the `size-3.5 <status-color>` classes for a [`StatusTone`].
pub fn status_icon_classes(tone: StatusTone, defaults: &ControlDefaults) -> String {
    let status = defaults.status_text();
    let color = match tone {
        StatusTone::Success => status.success,
        StatusTone::Warning => status.warning,
        StatusTone::Destructive => status.danger,
        StatusTone::Info => status.info,
        StatusTone::Accent => status.accent,
        StatusTone::Muted | StatusTone::Unknown => "text-muted-foreground",
    };
    cn(&["size-3.5", color])
}

// ---------------------------------------------------------------------------
// Button & IconButton recipes & typed builder
// ---------------------------------------------------------------------------

/// Visual style of a [`crate::native::Button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ButtonVariant {
    #[default]
    Default,
    Destructive,
    Outline,
    Secondary,
    Ghost,
    Link,
    Overlay,
    Floating,
}

impl ButtonVariant {
    pub const ALL: [Self; 8] = [
        Self::Default,
        Self::Destructive,
        Self::Outline,
        Self::Secondary,
        Self::Ghost,
        Self::Link,
        Self::Overlay,
        Self::Floating,
    ];
}

/// Size scale of a [`crate::native::Button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ButtonSize {
    #[default]
    Default,
    Xs,
    Sm,
    Lg,
    Icon,
    #[prop(rename = "icon-xs")]
    IconXs,
    #[prop(rename = "icon-sm")]
    IconSm,
    #[prop(rename = "icon-lg")]
    IconLg,
}

impl ButtonSize {
    pub const ALL: [Self; 8] = [
        Self::Default,
        Self::Xs,
        Self::Sm,
        Self::Lg,
        Self::Icon,
        Self::IconXs,
        Self::IconSm,
        Self::IconLg,
    ];
}

/// Effective surface finish of a button (normal variant or active opt-in refraction lens).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ButtonFinish {
    Variant(ButtonVariant),
    Lens,
}

impl ButtonFinish {
    pub const fn for_button(variant: ButtonVariant, lens_active: bool) -> Self {
        if lens_active && matches!(variant, ButtonVariant::Floating) {
            Self::Lens
        } else {
            Self::Variant(variant)
        }
    }
}

/// Computes the box Tailwind classes for a button with explicit finish, defaults, and floating
/// surface string.
pub fn button_box(
    finish: ButtonFinish,
    size: ButtonSize,
    defaults: &ControlDefaults,
    floating_surface: &str,
) -> String {
    let is_link = matches!(finish, ButtonFinish::Variant(ButtonVariant::Link));
    let is_overlay = matches!(finish, ButtonFinish::Variant(ButtonVariant::Overlay));

    let size_cls = match size {
        ButtonSize::Default => "h-9 px-4 gap-2",
        ButtonSize::Xs => "h-6 px-2 gap-1",
        ButtonSize::Sm => "h-8 px-3 gap-1.5",
        ButtonSize::Lg => "h-10 px-6 gap-2",
        ButtonSize::Icon => "size-9",
        ButtonSize::IconXs => "size-6",
        ButtonSize::IconSm => "size-8",
        ButtonSize::IconLg => "size-10",
    };

    let floating_cls;
    let finish_cls: &str = match finish {
        // Mixing toward `foreground` would leave a near-black or near-white primary unchanged.
        ButtonFinish::Variant(ButtonVariant::Default) => {
            "bg-primary shadow-xs hover:bg-[color-mix(in_srgb,var(--primary)_70%,var(--muted-foreground))] selected:hover:bg-accent dark:selected:hover:bg-accent"
        }
        ButtonFinish::Variant(ButtonVariant::Destructive) => {
            "bg-destructive shadow-xs hover:bg-destructive/90 selected:hover:bg-accent dark:selected:hover:bg-accent focus-visible:ring-destructive/20 dark:bg-destructive/60 dark:hover:bg-destructive/50 dark:focus-visible:ring-destructive/40"
        }
        ButtonFinish::Variant(ButtonVariant::Outline) => {
            "border border-border bg-background shadow-xs hover:bg-accent dark:border-input dark:bg-input/30 dark:hover:bg-input/50"
        }
        ButtonFinish::Variant(ButtonVariant::Secondary) => {
            "bg-secondary shadow-xs hover:bg-secondary/80"
        }
        ButtonFinish::Variant(ButtonVariant::Ghost) => "hover:bg-accent dark:hover:bg-accent/50",
        ButtonFinish::Variant(ButtonVariant::Link) => "",
        ButtonFinish::Variant(ButtonVariant::Overlay) => {
            "border-2 hover:border-foreground hover:ring-2 hover:ring-card selected:border-primary"
        }
        ButtonFinish::Variant(ButtonVariant::Floating) => {
            floating_cls = cn(&["rounded-full hover:border-ring", floating_surface]);
            &floating_cls
        }
        ButtonFinish::Lens => "rounded-full hover:border-ring shadow-sm",
    };

    let press_cls = if is_link || is_overlay { "" } else { MOTION_PRESS };
    let selected_cls = if is_overlay { "" } else { "selected:bg-accent" };
    let dark_selected_cls = if !is_link
        && !is_overlay
        && defaults.effective_dark_selection() == DarkSelection::Input
    {
        "dark:selected:bg-input"
    } else {
        ""
    };

    cn(&[
        "flex-row shrink-0 items-center justify-center rounded-md border border-transparent",
        press_cls,
        MOTION_COLOR,
        FOCUS_RING,
        size_cls,
        finish_cls,
        selected_cls,
        "disabled:opacity-50",
        dark_selected_cls,
    ])
}

/// Computes `buttonVariants({ variant, size })` with explicit defaults and floating surface.
pub fn button_variants(
    variant: ButtonVariant,
    size: ButtonSize,
    defaults: &ControlDefaults,
    floating_surface: &str,
) -> String {
    button_box(ButtonFinish::Variant(variant), size, defaults, floating_surface)
}

/// Computes the active foreground color class for a button's text and icons.
pub fn button_foreground(
    finish: ButtonFinish,
    selected: bool,
    material: GlassMaterial,
    glass_fg: &str,
    destructive_fg: &str,
) -> String {
    if selected
        && matches!(
            finish,
            ButtonFinish::Variant(
                ButtonVariant::Default | ButtonVariant::Destructive | ButtonVariant::Floating
            )
        )
    {
        return "text-accent-foreground".to_owned();
    }
    match finish {
        ButtonFinish::Variant(ButtonVariant::Default) => "text-primary-foreground".to_owned(),
        ButtonFinish::Variant(ButtonVariant::Destructive) => destructive_fg.to_owned(),
        ButtonFinish::Variant(
            ButtonVariant::Outline | ButtonVariant::Ghost | ButtonVariant::Overlay,
        ) => "text-foreground".to_owned(),
        ButtonFinish::Variant(ButtonVariant::Secondary) => "text-secondary-foreground".to_owned(),
        ButtonFinish::Variant(ButtonVariant::Link) => "text-link underline".to_owned(),
        ButtonFinish::Variant(ButtonVariant::Floating) => {
            if material == GlassMaterial::Solid {
                "text-card-foreground".to_owned()
            } else {
                glass_fg.to_owned()
            }
        }
        ButtonFinish::Lens => glass_fg.to_owned(),
    }
}

/// Computes the label text classes for an explicit [`ButtonFinish`].
pub fn button_text_for_finish(
    finish: ButtonFinish,
    size: ButtonSize,
    selected: bool,
    material: GlassMaterial,
    glass_fg: &str,
    destructive_fg: &str,
) -> String {
    let fg = button_foreground(finish, selected, material, glass_fg, destructive_fg);
    let text_size = if size == ButtonSize::Xs {
        "text-xs"
    } else {
        "text-sm"
    };
    cn(&[text_size, "font-medium", &fg])
}

/// Computes `buttonText({ variant, size, selected })` with explicit material and token classes.
pub fn button_text(
    variant: ButtonVariant,
    size: ButtonSize,
    selected: bool,
    material: GlassMaterial,
    glass_fg: &str,
    destructive_fg: &str,
) -> String {
    button_text_for_finish(
        ButtonFinish::Variant(variant),
        size,
        selected,
        material,
        glass_fg,
        destructive_fg,
    )
}

/// Computes the box classes for [`crate::native::IconButton`].
pub fn icon_button_box(compact: bool) -> String {
    cn(&[
        "items-center justify-center rounded-lg hover:bg-muted disabled:opacity-40 selected:bg-primary/10",
        if compact { "size-9" } else { "size-11" },
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// Composable typed Rust button recipe for pure-Rust consumers (e.g. `gen-ui#64` / `fin-ui#88`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ButtonStyle {
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    pub selected: bool,
}

/// Starts a typed [`ButtonStyle`] recipe builder.
pub const fn button_style() -> ButtonStyle {
    ButtonStyle {
        variant: ButtonVariant::Default,
        size: ButtonSize::Default,
        selected: false,
    }
}

impl ButtonStyle {
    pub const fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub const fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn box_class(self) -> String {
        let defaults = control_defaults();
        let floating = current_floating_surface();
        button_variants(self.variant, self.size, &defaults, &floating)
    }

    pub fn text_class(self) -> String {
        let material = current_glass_material();
        let glass_fg =
            active_color_class(ColorProperty::Text, "glass-foreground", "text-card-foreground");
        let dest_fg = active_destructive_text();
        button_text(
            self.variant,
            self.size,
            self.selected,
            material,
            &glass_fg,
            &dest_fg,
        )
    }

    pub fn foreground_class(self) -> String {
        let material = current_glass_material();
        let glass_fg =
            active_color_class(ColorProperty::Text, "glass-foreground", "text-card-foreground");
        let dest_fg = active_destructive_text();
        button_foreground(
            ButtonFinish::Variant(self.variant),
            self.selected,
            material,
            &glass_fg,
            &dest_fg,
        )
    }

    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(self.box_class())))
    }
}

// ---------------------------------------------------------------------------
// Icon class merging (text-* / tint-* normalized for svg currentColor)
// ---------------------------------------------------------------------------

fn is_color_utility(token: &str) -> bool {
    let base = token.rsplit(':').next().unwrap_or(token);
    base.starts_with("text-") || base.starts_with("tint-")
}

fn is_dimension_utility(token: &str) -> bool {
    token.starts_with("size-") || token.starts_with("w-") || token.starts_with("h-")
}

fn normalize_icon_token(token: &str) -> String {
    if let Some((prefix, rest)) = token.rsplit_once(':') {
        if let Some(color) = rest.strip_prefix("tint-") {
            return format!("{prefix}:text-{color}");
        }
        return token.to_owned();
    }
    if let Some(color) = token.strip_prefix("tint-") {
        return format!("text-{color}");
    }
    token.to_owned()
}

/// Computes the effective Tailwind classes for an `svg()`-backed [`crate::native::Icon`], merging
/// inherited `Foreground` classes with caller overrides and normalizing `tint-*` to `text-*` so
/// `stroke="currentColor"` follows either prefix.
pub fn icon_classes(own: &str, inherited: &str, has_explicit_size: bool) -> String {
    let own_tokens: Vec<&str> = own.split_whitespace().collect();
    let inherits_color = !own_tokens.iter().any(|c| is_color_utility(c));
    let inherits_size =
        !has_explicit_size && !own_tokens.iter().any(|c| is_dimension_utility(c));

    let mut out = vec!["shrink-0".to_owned()];
    let mut inherited_tokens = Vec::new();
    let mut inherited_has_size = false;
    for tok in inherited.split_whitespace() {
        if is_dimension_utility(tok) {
            if inherits_size {
                inherited_has_size = true;
                inherited_tokens.push(normalize_icon_token(tok));
            }
        } else if !is_color_utility(tok) || inherits_color {
            inherited_tokens.push(normalize_icon_token(tok));
        }
    }

    if inherits_size && !inherited_has_size {
        out.push("size-4".to_owned());
    }
    out.extend(inherited_tokens);
    out.extend(own_tokens.into_iter().map(normalize_icon_token));
    out.join(" ")
}

/// The width in points that the classes of [`icon_classes`] give an icon: its last unprefixed
/// `size-*` or `w-*`, on the 4 pt scale or as `[14px]`. `size-4` when none says.
#[cfg(feature = "kubai")]
pub(crate) fn icon_points(classes: &str) -> f32 {
    classes
        .split_whitespace()
        .rev()
        .filter_map(|token| token.strip_prefix("size-").or_else(|| token.strip_prefix("w-")))
        .find_map(|width| {
            match width.strip_prefix('[').and_then(|w| w.strip_suffix("px]")) {
                Some(points) => points.parse().ok(),
                None => width.parse::<f32>().ok().map(|steps| steps * 4.0),
            }
        })
        .unwrap_or(16.0)
}

// ---------------------------------------------------------------------------
// D2 Field, Input, Textarea, InputGroup, and Label recipes & typed builders
// ---------------------------------------------------------------------------

/// Height scale of a [`crate::native::Input`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum InputSize {
    /// Standard 36 pt field height (`h-9`).
    #[default]
    Default,
    /// Dense 32 pt field height (`h-8`), for toolbars and compact rows.
    Sm,
}

impl InputSize {
    /// Returns the string name of this input size (`"default"` or `"sm"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

/// Entry mode of a [`crate::native::Input`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum InputType {
    /// Plain visible text entry (`"text"`).
    #[default]
    Text,
    /// Masked password entry (`"password"`).
    Password,
}

impl InputType {
    /// Returns the string name of this input type (`"text"` or `"password"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Password => "password",
        }
    }
}

/// Stacking orientation of a [`crate::native::Field`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum FieldOrientation {
    /// Label stacked above the control (`"vertical"`, default).
    #[default]
    Vertical,
    /// Control placed beside its label and description (`"horizontal"`).
    Horizontal,
}

impl FieldOrientation {
    /// Returns the string name of this field orientation (`"vertical"` or `"horizontal"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
        }
    }
}

/// Placement of an [`crate::native::InputGroupAddon`] relative to its input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum InputGroupAddonAlign {
    /// Bottom toolbar row under a multi-line composer (`"block-end"`, default).
    #[default]
    #[prop(rename = "block-end")]
    BlockEnd,
    /// Leading inline slot before a single-line input (`"inline-start"`).
    #[prop(rename = "inline-start")]
    InlineStart,
    /// Trailing inline slot after a single-line input (`"inline-end"`).
    #[prop(rename = "inline-end")]
    InlineEnd,
}

impl InputGroupAddonAlign {
    /// Returns the string name of this addon alignment.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BlockEnd => "block-end",
            Self::InlineStart => "inline-start",
            Self::InlineEnd => "inline-end",
        }
    }
}

/// Borderless single-line input frame classes inside an [`crate::native::InputGroup`].
pub const INPUT_GROUP_INPUT_FRAME: &str = "flex-1 self-stretch min-w-0 bg-transparent px-2";
/// Borderless multi-line textarea frame classes inside an [`crate::native::InputGroup`].
pub const INPUT_GROUP_TEXTAREA_FRAME: &str =
    "min-h-12 max-h-60 self-stretch bg-transparent px-3 pt-3 pb-1";
/// Layout classes for [`crate::native::FieldSet`].
pub const FIELD_SET_CLASS: &str = "gap-4";
/// Typography classes for [`crate::native::FieldLegend`].
pub const FIELD_LEGEND_CLASS: &str = "text-base font-medium text-foreground";
/// Layout classes for [`crate::native::FieldGroup`].
pub const FIELD_GROUP_CLASS: &str = "gap-5";
/// Layout classes for [`crate::native::FieldContent`].
pub const FIELD_CONTENT_CLASS: &str = "min-w-0 flex-1 gap-1";
/// Typography classes for [`crate::native::FieldDescription`].
pub const FIELD_DESCRIPTION_CLASS: &str = "text-sm text-muted-foreground";
/// Typography classes for [`crate::native::Label`] text.
pub const LABEL_TEXT_CLASS: &str = "text-sm font-medium leading-snug text-foreground";

/// Shared field frame recipe: `border-input` (or destructive ring when `invalid`), transparent
/// surface with dark wash, light shadow, color motion, focus ring, and `disabled:opacity-50`.
pub fn field_frame(invalid: bool) -> String {
    cn(&[
        "rounded-md border bg-transparent shadow-xs dark:bg-input/30",
        if invalid {
            "border-destructive ring-[3px] ring-destructive/20 dark:ring-destructive/40"
        } else {
            "border-input"
        },
        MOTION_COLOR,
        FOCUS_RING,
        "disabled:opacity-50",
    ])
}

/// Shared editable field text recipe with an explicit optional host `field_font` override.
pub fn field_text_with(mono: bool, field_font: Option<&str>) -> String {
    cn(&[
        "text-sm text-foreground placeholder:text-muted-foreground",
        field_font.unwrap_or(""),
        if mono { "font-mono" } else { "" },
    ])
}

/// Shared editable field text recipe reading `control_defaults().field_font` reactively.
pub fn field_text(mono: bool) -> String {
    let defaults = control_defaults();
    field_text_with(mono, defaults.field_font.as_deref())
}

/// Shared box recipe for root styled [`crate::native::Input`] (`h-9` or `h-8`, horizontal padding,
/// and [`field_frame`]).
pub fn input_box(size: InputSize, invalid: bool) -> String {
    let height = match size {
        InputSize::Default => "h-9",
        InputSize::Sm => "h-8",
    };
    cn(&[height, "min-w-0 px-3", &field_frame(invalid)])
}

/// Shared box recipe for [`crate::native::Textarea`] (`min-h-16 px-3 py-2` plus [`field_frame`]).
pub fn textarea_box(invalid: bool) -> String {
    cn(&["min-h-16 px-3 py-2", &field_frame(invalid)])
}

/// Shared container recipe for [`crate::native::InputGroup`] (`focusWithinRing`, invalid ring, and
/// disabled dim).
pub fn input_group_box(invalid: bool, disabled: bool) -> String {
    cn(&[
        "min-w-0 rounded-md border bg-transparent shadow-xs dark:bg-input/30",
        if invalid {
            "border-destructive ring-[3px] ring-destructive/20 dark:ring-destructive/40"
        } else {
            "border-input"
        },
        MOTION_COLOR,
        FOCUS_WITHIN_RING,
        if disabled { "opacity-50" } else { "" },
    ])
}

/// Shared row recipe for [`crate::native::InputGroupAddon`].
pub fn input_group_addon_box(align: InputGroupAddonAlign) -> String {
    let align_cls = match align {
        InputGroupAddonAlign::InlineEnd => "pr-2",
        InputGroupAddonAlign::InlineStart => "pl-2.5",
        InputGroupAddonAlign::BlockEnd => "min-h-11 px-3 pb-2",
    };
    cn(&["flex-row items-center gap-2", align_cls])
}

/// Shared layout recipe for [`crate::native::Field`].
pub fn field_box(orientation: FieldOrientation) -> String {
    match orientation {
        FieldOrientation::Horizontal => "flex-row items-center gap-3".to_owned(),
        FieldOrientation::Vertical => "gap-2".to_owned(),
    }
}

/// Shared container recipe for [`crate::native::Label`].
pub fn label_box(disabled: bool) -> String {
    cn(&[
        "flex-row items-center gap-1",
        if disabled { "opacity-50" } else { "" },
    ])
}

/// Computes the required asterisk classes for [`crate::native::Label`] from [`ControlDefaults`].
pub fn label_required_class(defaults: &ControlDefaults) -> String {
    cn(&[
        "text-sm font-medium leading-snug",
        defaults.status_text().danger,
    ])
}

/// Computes the error text classes for [`crate::native::FieldError`] from [`ControlDefaults`].
pub fn field_error_class(defaults: &ControlDefaults) -> String {
    cn(&["text-sm", defaults.status_text().danger])
}

/// Composable typed Rust input recipe for pure-Rust consumers (e.g. `gen-ui#64`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InputStyle {
    /// Height scale (`Default` `h-9` or `Sm` `h-8`).
    pub size: InputSize,
    /// Invalid border and destructive ring styling.
    pub invalid: bool,
    /// Monospace family (`font-mono`).
    pub mono: bool,
}

/// Starts a typed [`InputStyle`] recipe builder.
pub const fn input_style() -> InputStyle {
    InputStyle {
        size: InputSize::Default,
        invalid: false,
        mono: false,
    }
}

impl InputStyle {
    /// Sets the height scale (`InputSize::Default` or `InputSize::Sm`).
    pub const fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }

    /// Marks the field invalid (destructive border and ring).
    pub const fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Switches editable text to the monospace family (`font-mono`).
    pub const fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Resolves the box/frame classes (`input_box`).
    pub fn box_class(self) -> String {
        input_box(self.size, self.invalid)
    }

    /// Resolves the text classes (`field_text`) using active runtime defaults.
    pub fn text_class(self) -> String {
        field_text(self.mono)
    }

    /// Resolves the full combined input class string using active runtime defaults.
    pub fn class(self) -> String {
        cn(&[&self.box_class(), &self.text_class()])
    }

    /// Applies reactive `.app_class(...)` directly to any host-owned element with zero wrapper.
    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(self.class())))
    }
}

/// Composable typed Rust textarea recipe for pure-Rust consumers (e.g. `gen-ui#64`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextareaStyle {
    /// Invalid border and destructive ring styling.
    pub invalid: bool,
    /// Monospace family (`font-mono`).
    pub mono: bool,
}

/// Starts a typed [`TextareaStyle`] recipe builder.
pub const fn textarea_style() -> TextareaStyle {
    TextareaStyle {
        invalid: false,
        mono: false,
    }
}

impl TextareaStyle {
    /// Marks the textarea invalid (destructive border and ring).
    pub const fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Switches editable text to the monospace family (`font-mono`).
    pub const fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Resolves the box/frame classes (`textarea_box`).
    pub fn box_class(self) -> String {
        textarea_box(self.invalid)
    }

    /// Resolves the text classes (`field_text`) using active runtime defaults.
    pub fn text_class(self) -> String {
        field_text(self.mono)
    }

    /// Resolves the full combined textarea class string using active runtime defaults.
    pub fn class(self) -> String {
        cn(&[&self.box_class(), &self.text_class()])
    }

    /// Applies reactive `.app_class(...)` directly to any host-owned element with zero wrapper.
    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(self.class())))
    }
}

// ---------------------------------------------------------------------------
// Native JS bridge module (`Recipes`) — synchronous single authority for TSX
// ---------------------------------------------------------------------------

/// Pure synchronous recipe helpers exported to TSX so `cardVariants`, `buttonVariants`,
/// `buttonText`, `Badge`, `StatusIcon`, `Icon`, and `glassMaterial` never duplicate class tables.
#[module]
pub struct Recipes;

#[module]
impl Recipes {
    /// Computes `cardVariants({ variant, size })` from the single Rust recipe table.
    pub fn card_variants(
        variant: Option<CardVariant>,
        size: Option<CardSize>,
        card_radius: Option<CardRadius>,
    ) -> String {
        let defaults = ControlDefaults {
            card_radius,
            ..ControlDefaults::default()
        };
        card_variants(variant.unwrap_or_default(), size.unwrap_or_default(), &defaults)
    }

    /// Computes `CardTitle` classes for a given [`CardSize`].
    pub fn card_title_classes(size: Option<CardSize>) -> String {
        card_title_classes(size.unwrap_or_default()).to_owned()
    }

    /// Computes `Badge` outer box classes.
    pub fn badge_box(variant: Option<BadgeVariant>) -> String {
        badge_box(variant.unwrap_or_default())
    }

    /// Computes `Badge` icon foreground classes (`size-3 <color>`).
    pub fn badge_icon_foreground(
        variant: Option<BadgeVariant>,
        status_colors: Option<StatusColors>,
        destructive_fg: String,
    ) -> String {
        let defaults = ControlDefaults {
            status_colors,
            ..ControlDefaults::default()
        };
        badge_icon_foreground(variant.unwrap_or_default(), &defaults, &destructive_fg)
    }

    /// Computes `Badge` text classes (`text-xs font-medium leading-snug <color>`).
    pub fn badge_text(
        variant: Option<BadgeVariant>,
        status_colors: Option<StatusColors>,
        destructive_fg: String,
    ) -> String {
        let defaults = ControlDefaults {
            status_colors,
            ..ControlDefaults::default()
        };
        badge_text(variant.unwrap_or_default(), &defaults, &destructive_fg)
    }

    /// Returns the Lucide icon name for a [`StatusTone`].
    pub fn status_icon_name(tone: StatusTone) -> String {
        status_icon_name(tone).to_owned()
    }

    /// Returns the `size-3.5 <status-color>` classes for a [`StatusTone`].
    pub fn status_icon_classes(tone: StatusTone, status_colors: Option<StatusColors>) -> String {
        let defaults = ControlDefaults {
            status_colors,
            ..ControlDefaults::default()
        };
        status_icon_classes(tone, &defaults)
    }

    /// Computes `buttonVariants({ variant, size })`.
    pub fn button_variants(
        variant: Option<ButtonVariant>,
        size: Option<ButtonSize>,
        dark_selection: Option<DarkSelection>,
        floating_surface: String,
    ) -> String {
        let defaults = ControlDefaults {
            dark_selection,
            ..ControlDefaults::default()
        };
        button_variants(
            variant.unwrap_or_default(),
            size.unwrap_or_default(),
            &defaults,
            &floating_surface,
        )
    }

    /// Computes button foreground color utility classes (including active lens finish).
    pub fn button_foreground(
        variant: Option<ButtonVariant>,
        lens_active: Option<bool>,
        selected: Option<bool>,
        material: Option<GlassMaterial>,
        glass_fg: String,
        destructive_fg: String,
    ) -> String {
        let finish = ButtonFinish::for_button(
            variant.unwrap_or_default(),
            lens_active.unwrap_or(false),
        );
        button_foreground(
            finish,
            selected.unwrap_or(false),
            material.unwrap_or(GlassMaterial::Solid),
            &glass_fg,
            &destructive_fg,
        )
    }

    /// Computes `buttonText({ variant, size, selected })` (including active lens finish).
    pub fn button_text(
        variant: Option<ButtonVariant>,
        size: Option<ButtonSize>,
        lens_active: Option<bool>,
        selected: Option<bool>,
        material: Option<GlassMaterial>,
        glass_fg: String,
        destructive_fg: String,
    ) -> String {
        let finish = ButtonFinish::for_button(
            variant.unwrap_or_default(),
            lens_active.unwrap_or(false),
        );
        button_text_for_finish(
            finish,
            size.unwrap_or_default(),
            selected.unwrap_or(false),
            material.unwrap_or(GlassMaterial::Solid),
            &glass_fg,
            &destructive_fg,
        )
    }

    /// Resolves floating glass material for a target platform, version string, terminal flag, and
    /// optional blur value.
    pub fn glass_material(
        platform: String,
        version: String,
        is_terminal: bool,
        blur: Option<f64>,
    ) -> GlassMaterial {
        glass_material_for(&platform, parse_major_version(&version), is_terminal, blur)
    }

    /// Computes floating button surface classes for an explicit material, blur radius, and glass
    /// token classes.
    pub fn floating_surface(
        material: GlassMaterial,
        blur: Option<f64>,
        glass_edge: String,
        glass_tint: String,
    ) -> String {
        floating_surface_class(material, blur, &glass_edge, &glass_tint)
    }

    /// Computes merged `Icon` classes with `tint-*` normalized to `text-*`.
    pub fn icon_classes(
        own: Option<String>,
        inherited: Option<String>,
        has_explicit_size: Option<bool>,
    ) -> String {
        icon_classes(
            own.as_deref().unwrap_or(""),
            inherited.as_deref().unwrap_or(""),
            has_explicit_size.unwrap_or(false),
        )
    }

    /// Computes `fieldFrame(invalid)` from the single Rust field recipe.
    pub fn field_frame(invalid: Option<bool>) -> String {
        field_frame(invalid.unwrap_or(false))
    }

    /// Computes `fieldText(mono)` with an optional host `fieldFont` override.
    pub fn field_text(mono: Option<bool>, field_font: Option<String>) -> String {
        field_text_with(mono.unwrap_or(false), field_font.as_deref())
    }

    /// Computes `inputBox(size, invalid)` from the single Rust input recipe.
    pub fn input_box(size: Option<InputSize>, invalid: Option<bool>) -> String {
        input_box(size.unwrap_or_default(), invalid.unwrap_or(false))
    }

    /// Computes `textareaBox(invalid)` from the single Rust textarea recipe.
    pub fn textarea_box(invalid: Option<bool>) -> String {
        textarea_box(invalid.unwrap_or(false))
    }

    /// Computes `InputGroup` outer frame classes from the single Rust recipe.
    pub fn input_group_box(invalid: Option<bool>, disabled: Option<bool>) -> String {
        input_group_box(invalid.unwrap_or(false), disabled.unwrap_or(false))
    }

    /// Computes `InputGroupAddon` alignment classes from the single Rust recipe.
    pub fn input_group_addon_box(align: Option<InputGroupAddonAlign>) -> String {
        input_group_addon_box(align.unwrap_or_default())
    }

    /// Computes `Field` layout classes for vertical or horizontal orientation.
    pub fn field_box(orientation: Option<FieldOrientation>) -> String {
        field_box(orientation.unwrap_or_default())
    }

    /// Returns the shared `FieldDescription` text classes (`text-sm text-muted-foreground`).
    pub fn field_description_class() -> String {
        FIELD_DESCRIPTION_CLASS.to_owned()
    }

    /// Computes `Label` container classes for enabled or disabled state.
    pub fn label_box(disabled: Option<bool>) -> String {
        label_box(disabled.unwrap_or(false))
    }

    /// Computes the shared popup surface classes (`bg-popover`, hairline border, `rounded-md`,
    /// `shadow-md`, popup transition) from the single Rust recipe authority.
    pub fn popup_surface() -> String {
        crate::native::popup::popup_surface()
    }

    /// Computes the shared popup item row classes honoring phone touch targets (`min-h-11` on iOS,
    /// `min-h-12` on Android, `min-h-8` on desktop) from the single Rust recipe authority.
    pub fn popup_item(desktop: Option<bool>, os: Option<String>) -> String {
        let desktop = desktop.unwrap_or(true);
        let platform_os = match os.as_deref().map(str::to_ascii_lowercase).as_deref() {
            Some("android") => nsh_core::platform::Os::Android,
            Some("ios") => nsh_core::platform::Os::Ios,
            Some("macos") => nsh_core::platform::Os::MacOs,
            Some("windows") => nsh_core::platform::Os::Windows,
            Some("linux") => nsh_core::platform::Os::Linux,
            Some("web") => nsh_core::platform::Os::Web,
            _ if desktop => nsh_core::platform::Os::MacOs,
            _ => nsh_core::platform::Os::Ios,
        };
        crate::native::popup::popup_item_for(desktop, platform_os)
    }

    /// Returns the hover and focus wash classes a destructive menu row adds to `popupItem`.
    pub fn menu_item_destructive() -> String {
        crate::native::menu::MENU_ITEM_DESTRUCTIVE_CLASS.to_owned()
    }

    /// Returns the leading indicator column classes of a checkable menu row.
    pub fn menu_indicator() -> String {
        crate::native::menu::MENU_INDICATOR_CLASS.to_owned()
    }

    // D2 display atoms

    /// Returns the outer box Tailwind classes for `Alert`.
    pub fn alert_box() -> String {
        alert_box().to_owned()
    }

    /// Returns the default Lucide icon name for an [`AlertVariant`].
    pub fn alert_icon_name(variant: Option<AlertVariant>) -> String {
        alert_icon_name(variant.unwrap_or_default()).to_owned()
    }

    /// Computes leading icon classes (`mt-0.5 <tone-color>`) for an [`AlertVariant`].
    pub fn alert_icon_classes(
        variant: Option<AlertVariant>,
        status_colors: Option<StatusColors>,
    ) -> String {
        let defaults = ControlDefaults {
            status_colors,
            ..ControlDefaults::default()
        };
        alert_icon_classes(variant.unwrap_or_default(), &defaults)
    }

    /// Computes `AlertTitle` classes (`text-sm font-medium <tone-color>`) for an [`AlertVariant`].
    pub fn alert_title_classes(
        variant: Option<AlertVariant>,
        status_colors: Option<StatusColors>,
    ) -> String {
        let defaults = ControlDefaults {
            status_colors,
            ..ControlDefaults::default()
        };
        alert_title_classes(variant.unwrap_or_default(), &defaults)
    }

    /// Computes `AlertDescription` text classes (`text-sm <desc-color>`) for an [`AlertVariant`].
    pub fn alert_description_classes(
        variant: Option<AlertVariant>,
        status_colors: Option<StatusColors>,
    ) -> String {
        let defaults = ControlDefaults {
            status_colors,
            ..ControlDefaults::default()
        };
        alert_description_classes(variant.unwrap_or_default(), &defaults)
    }

    /// Returns the outer box Tailwind classes for an [`AvatarSize`].
    pub fn avatar_box(size: Option<AvatarSize>) -> String {
        avatar_box(size.unwrap_or_default()).to_owned()
    }

    /// Returns the fallback circle Tailwind classes for an [`AvatarSize`].
    pub fn avatar_fallback_classes(size: Option<AvatarSize>) -> String {
        avatar_fallback_classes(size.unwrap_or_default()).to_owned()
    }

    /// Returns the outer keycap Tailwind classes for `Kbd`.
    pub fn kbd_box() -> String {
        kbd_box().to_owned()
    }

    /// Returns the text Tailwind classes for `Kbd`.
    pub fn kbd_text() -> String {
        kbd_text().to_owned()
    }

    /// Returns the Tailwind classes for `Skeleton` given a reduced-motion preference.
    pub fn skeleton_classes(reduced_motion: bool) -> String {
        skeleton_classes(reduced_motion).to_owned()
    }

    // --- d3-select-tabs ---

    /// Returns the tab-list track Tailwind classes for a [`crate::native::TabsListVariant`].
    pub fn tabs_list_classes(variant: Option<crate::native::TabsListVariant>) -> String {
        crate::native::tabs_list_classes(variant.unwrap_or_default()).to_owned()
    }

    /// Returns the sliding indicator Tailwind classes for a [`crate::native::TabsListVariant`].
    pub fn tabs_indicator_classes(variant: Option<crate::native::TabsListVariant>) -> String {
        crate::native::tabs_indicator_classes(variant.unwrap_or_default()).to_owned()
    }

    /// Computes the tab-trigger box Tailwind classes for a [`crate::native::TabsListVariant`].
    pub fn tabs_trigger_classes(variant: Option<crate::native::TabsListVariant>) -> String {
        crate::native::tabs_trigger_classes(variant.unwrap_or_default())
    }

    /// Returns the reactive foreground ink utility class (`text-foreground` or
    /// `text-muted-foreground`) for a `TabsTrigger`.
    pub fn tabs_trigger_foreground(selected: bool) -> String {
        crate::native::tabs_trigger_foreground(selected).to_owned()
    }

    /// Computes the single-line label text classes for a `TabsTrigger`.
    pub fn tabs_trigger_text(selected: bool) -> String {
        crate::native::tabs_trigger_text_classes(selected)
    }

    // --- d3-layout-controls ---

    /// Returns the bubble Tailwind classes for `Tooltip`.
    pub fn tooltip_box() -> String {
        tooltip_box()
    }

    /// Returns the text Tailwind classes for `Tooltip` content.
    pub fn tooltip_text() -> String {
        tooltip_text().to_owned()
    }

    /// Returns the monospace shortcut Tailwind classes for `Tooltip`.
    pub fn tooltip_shortcut() -> String {
        tooltip_shortcut().to_owned()
    }

    /// Returns the Tailwind classes for `Separator` along `orientation`.
    pub fn separator_classes(orientation: Option<SeparatorOrientation>) -> String {
        separator_classes(orientation.unwrap_or_default()).to_owned()
    }

    /// Returns the box Tailwind classes for `Toggle`.
    pub fn toggle_box(
        variant: Option<ToggleVariant>,
        size: Option<ToggleSize>,
        pressed: bool,
    ) -> String {
        toggle_box_classes(variant.unwrap_or_default(), size.unwrap_or_default(), pressed)
    }

    /// Returns the foreground utility class (`text-accent-foreground` or `text-foreground`) for `Toggle`.
    pub fn toggle_foreground(pressed: bool) -> String {
        toggle_foreground(pressed).to_owned()
    }

    /// Returns the text classes (`text-sm font-medium <fg>`) for `Toggle`.
    pub fn toggle_text(pressed: bool) -> String {
        toggle_text_classes(pressed)
    }

    /// Returns the container Tailwind classes for `ToggleGroup`.
    pub fn toggle_group_box(axis: Option<nsh_core::geometry::Axis>) -> String {
        toggle_group_classes(axis)
    }

    /// Returns the box classes for `Item`.
    pub fn item_box(
        variant: Option<ItemVariant>,
        size: Option<ItemSize>,
        pressable: Option<bool>,
        selected: Option<bool>,
        disabled: Option<bool>,
    ) -> String {
        item_box(
            variant.unwrap_or_default(),
            size.unwrap_or_default(),
            pressable.unwrap_or(false),
            selected.unwrap_or(false),
            disabled.unwrap_or(false),
        )
    }

    /// Returns the media wrapper classes for `ItemMedia`.
    pub fn item_media_box(icon: Option<bool>) -> String {
        item_media_box(icon.unwrap_or(false))
    }

    /// Returns the container classes for `Empty`.
    pub fn empty_box() -> String {
        empty_box().to_owned()
    }

    /// Returns the media wrapper classes for `EmptyMedia`.
    pub fn empty_media_box(icon: Option<bool>) -> String {
        empty_media_box(icon.unwrap_or(false))
    }

    /// Returns the box classes for `SidebarMenuButton`.
    pub fn sidebar_menu_button_box(
        size: Option<SidebarMenuButtonSize>,
        is_active: Option<bool>,
        disabled: Option<bool>,
    ) -> String {
        sidebar_menu_button_box(
            size.unwrap_or_default(),
            is_active.unwrap_or(false),
            disabled.unwrap_or(false),
        )
    }

    /// Returns the label text classes for `SidebarMenuButton`.
    pub fn sidebar_menu_button_text(
        size: Option<SidebarMenuButtonSize>,
        is_active: Option<bool>,
    ) -> String {
        sidebar_menu_button_text(size.unwrap_or_default(), is_active.unwrap_or(false))
    }
}

// D2 display atoms
// ---------------------------------------------------------------------------
// Alert recipes & typed builder (`gen-ui#64` Callout)
// ---------------------------------------------------------------------------

/// Outer container classes for [`crate::native::Alert`].
pub const ALERT_BOX_CLASS: &str =
    "flex-row items-start gap-3 rounded-lg border border-border bg-card px-4 py-3";
/// Inner body wrapper classes holding `AlertTitle` and `AlertDescription`.
pub const ALERT_BODY_CLASS: &str = "min-w-0 flex-1 gap-0.5";
/// Wrapper classes for [`crate::native::AlertDescription`].
pub const ALERT_DESCRIPTION_WRAPPER_CLASS: &str = "gap-1";

/// Semantic tone of an [`crate::native::Alert`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AlertVariant {
    #[default]
    Default,
    Destructive,
    Success,
    Warning,
}

impl AlertVariant {
    pub const ALL: [Self; 4] = [
        Self::Default,
        Self::Destructive,
        Self::Success,
        Self::Warning,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Destructive => "destructive",
            Self::Success => "success",
            Self::Warning => "warning",
        }
    }
}

/// Returns the outer container Tailwind classes for an alert.
pub const fn alert_box() -> &'static str {
    ALERT_BOX_CLASS
}

/// Returns the default Lucide icon name for an [`AlertVariant`].
pub const fn alert_icon_name(variant: AlertVariant) -> &'static str {
    match variant {
        AlertVariant::Default => "info",
        AlertVariant::Destructive => "circle-alert",
        AlertVariant::Success => "circle-check",
        AlertVariant::Warning => "triangle-alert",
    }
}

/// Returns the tone ink utility class shared by the alert's leading icon and title.
pub fn alert_tone_color(variant: AlertVariant, defaults: &ControlDefaults) -> &'static str {
    let status = defaults.status_text();
    match variant {
        AlertVariant::Default => "text-card-foreground",
        AlertVariant::Destructive => status.danger,
        AlertVariant::Success => status.success,
        AlertVariant::Warning => status.warning,
    }
}

/// Computes the leading icon classes (`mt-0.5 <tone-color>`) for an alert.
pub fn alert_icon_classes(variant: AlertVariant, defaults: &ControlDefaults) -> String {
    cn(&["mt-0.5", alert_tone_color(variant, defaults)])
}

/// Computes the title classes (`text-sm font-medium <tone-color>`) for an alert.
pub fn alert_title_classes(variant: AlertVariant, defaults: &ControlDefaults) -> String {
    cn(&["text-sm font-medium", alert_tone_color(variant, defaults)])
}

/// Returns the description ink utility class (destructive follows alert ink; others stay muted).
pub fn alert_description_color(variant: AlertVariant, defaults: &ControlDefaults) -> &'static str {
    match variant {
        AlertVariant::Destructive => defaults.status_text().danger_muted,
        AlertVariant::Default | AlertVariant::Success | AlertVariant::Warning => {
            "text-muted-foreground"
        }
    }
}

/// Computes the description text classes (`text-sm <desc-color>`) for an alert.
pub fn alert_description_classes(variant: AlertVariant, defaults: &ControlDefaults) -> String {
    cn(&["text-sm", alert_description_color(variant, defaults)])
}

/// Composable typed Rust alert recipe for host-owned views (e.g. `gen-ui#64` `Callout`) that want
/// `nsh-design` alert container, icon, title, and description classes without adding a wrapper.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AlertStyle {
    pub variant: AlertVariant,
}

/// Starts a typed [`AlertStyle`] recipe builder.
pub const fn alert_style() -> AlertStyle {
    AlertStyle {
        variant: AlertVariant::Default,
    }
}

impl AlertStyle {
    pub const fn variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Returns the default Lucide icon name for this alert tone.
    pub const fn icon_name(self) -> &'static str {
        alert_icon_name(self.variant)
    }

    /// Returns the outer alert container classes.
    pub fn box_class(self) -> String {
        alert_box().to_owned()
    }

    /// Alias for [`Self::box_class`] matching [`CardStyle::class`].
    pub fn class(self) -> String {
        self.box_class()
    }

    /// Resolves leading icon classes using explicit [`ControlDefaults`].
    pub fn icon_class_with(self, defaults: &ControlDefaults) -> String {
        alert_icon_classes(self.variant, defaults)
    }

    /// Resolves leading icon classes using the active runtime's [`ControlDefaults`].
    pub fn icon_class(self) -> String {
        self.icon_class_with(&control_defaults())
    }

    /// Resolves title classes using explicit [`ControlDefaults`].
    pub fn title_class_with(self, defaults: &ControlDefaults) -> String {
        alert_title_classes(self.variant, defaults)
    }

    /// Resolves title classes using the active runtime's [`ControlDefaults`].
    pub fn title_class(self) -> String {
        self.title_class_with(&control_defaults())
    }

    /// Resolves description classes using explicit [`ControlDefaults`].
    pub fn description_class_with(self, defaults: &ControlDefaults) -> String {
        alert_description_classes(self.variant, defaults)
    }

    /// Resolves description classes using the active runtime's [`ControlDefaults`].
    pub fn description_class(self) -> String {
        self.description_class_with(&control_defaults())
    }

    /// Applies reactive `.app_class(...)` directly to any host-owned element with zero wrapper.
    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(alert_box())))
    }
}

// ---------------------------------------------------------------------------
// Avatar recipes & typed builder
// ---------------------------------------------------------------------------

/// Image classes inside [`crate::native::Avatar`].
pub const AVATAR_IMAGE_CLASS: &str = "size-full";

/// Size scale of an [`crate::native::Avatar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AvatarSize {
    /// `size-5` (20 pt) with `text-[10px]` fallback initials for compact rows.
    Xs,
    /// `size-8` (32 pt) with `text-xs` fallback initials (default).
    #[default]
    Md,
}

impl AvatarSize {
    pub const ALL: [Self; 2] = [Self::Xs, Self::Md];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::Md => "md",
        }
    }
}

/// Returns the outer box Tailwind classes for an avatar at `size`.
pub const fn avatar_box(size: AvatarSize) -> &'static str {
    match size {
        AvatarSize::Xs => "size-5 shrink-0 overflow-hidden rounded-full",
        AvatarSize::Md => "size-8 shrink-0 overflow-hidden rounded-full",
    }
}

/// Returns the initials fallback container classes for an avatar at `size`.
pub const fn avatar_fallback_classes(size: AvatarSize) -> &'static str {
    match size {
        AvatarSize::Xs => {
            "size-full items-center justify-center rounded-full bg-muted font-medium text-muted-foreground text-[10px]"
        }
        AvatarSize::Md => {
            "size-full items-center justify-center rounded-full bg-muted font-medium text-muted-foreground text-xs"
        }
    }
}

/// Composable typed Rust avatar recipe for pure-Rust consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AvatarStyle {
    pub size: AvatarSize,
}

/// Starts a typed [`AvatarStyle`] recipe builder.
pub const fn avatar_style() -> AvatarStyle {
    AvatarStyle {
        size: AvatarSize::Md,
    }
}

impl AvatarStyle {
    pub const fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    pub fn box_class(self) -> String {
        avatar_box(self.size).to_owned()
    }

    pub fn class(self) -> String {
        self.box_class()
    }

    pub fn fallback_class(self) -> String {
        avatar_fallback_classes(self.size).to_owned()
    }

    pub const fn image_class(self) -> &'static str {
        AVATAR_IMAGE_CLASS
    }

    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(avatar_box(self.size))))
    }
}

// ---------------------------------------------------------------------------
// Kbd recipes & typed builder
// ---------------------------------------------------------------------------

/// Outer keycap container classes for [`crate::native::Kbd`].
pub const KBD_BOX_CLASS: &str =
    "h-5 min-w-5 w-fit shrink-0 flex-row items-center justify-center rounded-sm bg-muted px-1";
/// Inner keycap text classes for [`crate::native::Kbd`].
pub const KBD_TEXT_CLASS: &str = "text-xs font-medium text-muted-foreground";

/// Returns the outer keycap classes for `Kbd`.
pub const fn kbd_box() -> &'static str {
    KBD_BOX_CLASS
}

/// Returns the keycap text classes for `Kbd`.
pub const fn kbd_text() -> &'static str {
    KBD_TEXT_CLASS
}

/// Composable typed Rust keycap recipe for pure-Rust consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KbdStyle;

/// Starts a typed [`KbdStyle`] recipe builder.
pub const fn kbd_style() -> KbdStyle {
    KbdStyle
}

impl KbdStyle {
    pub fn box_class(self) -> String {
        kbd_box().to_owned()
    }

    pub fn class(self) -> String {
        self.box_class()
    }

    pub const fn text_class(self) -> &'static str {
        kbd_text()
    }

    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(kbd_box())))
    }
}

// ---------------------------------------------------------------------------
// Skeleton recipes & typed builder
// ---------------------------------------------------------------------------

/// Base loading placeholder classes without animation (used under reduced motion).
pub const SKELETON_BASE_CLASS: &str = "h-4 rounded-md bg-accent";
/// Pulsing loading placeholder classes (default when reduced motion is off).
pub const SKELETON_PULSE_CLASS: &str = "h-4 rounded-md bg-accent animate-pulse";

/// Returns the Tailwind classes for [`crate::native::Skeleton`] given `reduced_motion`.
pub const fn skeleton_classes(reduced_motion: bool) -> &'static str {
    if reduced_motion {
        SKELETON_BASE_CLASS
    } else {
        SKELETON_PULSE_CLASS
    }
}

/// Returns the Tailwind classes for [`crate::native::Skeleton`] using the active runtime's
/// `reduce_motion()` setting (defaults to pulsing outside an engine).
pub fn skeleton_class() -> &'static str {
    let reduced = nsh_core::prelude::try_os().is_some() && nsh_core::prelude::reduce_motion();
    skeleton_classes(reduced)
}

/// Composable typed Rust skeleton recipe for pure-Rust consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SkeletonStyle;

/// Starts a typed [`SkeletonStyle`] recipe builder.
pub const fn skeleton_style() -> SkeletonStyle {
    SkeletonStyle
}

impl SkeletonStyle {
    /// Resolves skeleton classes for an explicit reduced-motion setting.
    pub const fn class_for(self, reduced_motion: bool) -> &'static str {
        skeleton_classes(reduced_motion)
    }

    /// Resolves skeleton classes for the active runtime's `reduce_motion()` preference.
    pub fn class(self) -> String {
        skeleton_class().to_owned()
    }

    /// Applies reactive `.app_class(...)` directly to any host-owned element.
    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(skeleton_class())))
    }
}

// --- d3-layout-controls ---

// ---------------------------------------------------------------------------
// Tooltip recipes & typed builder
// ---------------------------------------------------------------------------

/// Base box classes for [`crate::native::Tooltip`] bubbles (inverted `bg-foreground`).
pub const TOOLTIP_BOX_BASE: &str = "flex-row items-center gap-3 rounded-md bg-foreground px-3 py-1.5";
/// Text classes for tooltip content (`text-xs text-background`).
pub const TOOLTIP_TEXT_CLASS: &str = "text-xs text-background";
/// Monospace shortcut text classes inside a tooltip (`font-mono text-xs text-background`).
pub const TOOLTIP_SHORTCUT_CLASS: &str = "font-mono text-xs text-background";

/// Computes the bubble Tailwind classes for [`crate::native::Tooltip`].
pub fn tooltip_box() -> String {
    cn(&[TOOLTIP_BOX_BASE, MOTION_POPUP])
}

/// Returns the text classes for [`crate::native::Tooltip`] content.
pub const fn tooltip_text() -> &'static str {
    TOOLTIP_TEXT_CLASS
}

/// Returns the monospace shortcut classes for [`crate::native::Tooltip`].
pub const fn tooltip_shortcut() -> &'static str {
    TOOLTIP_SHORTCUT_CLASS
}

/// Composable typed Rust tooltip recipe for pure-Rust consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TooltipStyle;

/// Starts a typed [`TooltipStyle`] recipe builder.
pub const fn tooltip_style() -> TooltipStyle {
    TooltipStyle
}

impl TooltipStyle {
    /// Returns the bubble container classes (including popup transition).
    pub fn box_class(self) -> String {
        tooltip_box()
    }

    /// Alias for [`Self::box_class`].
    pub fn class(self) -> String {
        self.box_class()
    }

    /// Returns the tooltip copy classes.
    pub const fn text_class(self) -> &'static str {
        tooltip_text()
    }

    /// Returns the tooltip keyboard shortcut classes.
    pub const fn shortcut_class(self) -> &'static str {
        tooltip_shortcut()
    }

    /// Returns the entrance/exit hidden state classes (`opacity-0 scale-95`).
    pub const fn hidden_class(self) -> &'static str {
        MOTION_POPUP_HIDDEN
    }

    /// Applies reactive `.app_class(...)` directly to any host-owned tooltip element.
    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(tooltip_box())))
    }
}

// ---------------------------------------------------------------------------
// Separator recipes & typed builder
// ---------------------------------------------------------------------------

/// Orientation of a [`crate::native::Separator`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum SeparatorOrientation {
    /// Full-width 1 pt horizontal hairline (`h-px w-full`).
    #[default]
    Horizontal,
    /// Full-height 1 pt vertical hairline (`h-full w-px`).
    Vertical,
}

impl SeparatorOrientation {
    pub const ALL: [Self; 2] = [Self::Horizontal, Self::Vertical];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }

    pub const fn to_axis(self) -> nsh_core::geometry::Axis {
        match self {
            Self::Horizontal => nsh_core::geometry::Axis::Horizontal,
            Self::Vertical => nsh_core::geometry::Axis::Vertical,
        }
    }
}

/// Horizontal hairline classes for [`crate::native::Separator`].
pub const SEPARATOR_HORIZONTAL_CLASS: &str = "shrink-0 bg-border h-px w-full";
/// Vertical hairline classes for [`crate::native::Separator`].
pub const SEPARATOR_VERTICAL_CLASS: &str = "shrink-0 bg-border h-full w-px";

/// Computes the Tailwind classes for [`crate::native::Separator`] along `orientation`.
pub const fn separator_classes(orientation: SeparatorOrientation) -> &'static str {
    match orientation {
        SeparatorOrientation::Horizontal => SEPARATOR_HORIZONTAL_CLASS,
        SeparatorOrientation::Vertical => SEPARATOR_VERTICAL_CLASS,
    }
}

/// Composable typed Rust separator recipe for pure-Rust consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SeparatorStyle {
    pub orientation: SeparatorOrientation,
}

/// Starts a typed [`SeparatorStyle`] recipe builder.
pub const fn separator_style() -> SeparatorStyle {
    SeparatorStyle {
        orientation: SeparatorOrientation::Horizontal,
    }
}

impl SeparatorStyle {
    pub const fn orientation(mut self, orientation: SeparatorOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub const fn horizontal(mut self) -> Self {
        self.orientation = SeparatorOrientation::Horizontal;
        self
    }

    pub const fn vertical(mut self) -> Self {
        self.orientation = SeparatorOrientation::Vertical;
        self
    }

    pub fn class(self) -> String {
        separator_classes(self.orientation).to_owned()
    }

    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(separator_classes(self.orientation))))
    }
}

// ---------------------------------------------------------------------------
// Toggle & ToggleGroup recipes & typed builders
// ---------------------------------------------------------------------------

/// Visual surface of a [`crate::native::Toggle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ToggleVariant {
    #[default]
    Default,
    Outline,
}

impl ToggleVariant {
    pub const ALL: [Self; 2] = [Self::Default, Self::Outline];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
        }
    }
}

/// Size scale of a [`crate::native::Toggle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ToggleSize {
    #[default]
    Default,
    Sm,
    Lg,
}

impl ToggleSize {
    pub const ALL: [Self; 3] = [Self::Default, Self::Sm, Self::Lg];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Lg => "lg",
        }
    }
}

/// Selection cardinality of a [`crate::native::ToggleGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ToggleGroupMode {
    /// At most one toggle in the group is pressed at a time (pressing it again clears selection).
    #[default]
    Single,
    /// Any number of toggles in the group may be pressed independently.
    Multiple,
}

impl ToggleGroupMode {
    pub const ALL: [Self; 2] = [Self::Single, Self::Multiple];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Multiple => "multiple",
        }
    }
}

/// Computes the box Tailwind classes for [`crate::native::Toggle`].
pub fn toggle_box_classes(variant: ToggleVariant, size: ToggleSize, pressed: bool) -> String {
    let variant_cls = match variant {
        ToggleVariant::Default => "",
        ToggleVariant::Outline => "border border-input shadow-xs hover:bg-accent",
    };
    let size_cls = match size {
        ToggleSize::Default => "h-9 min-w-9 px-2",
        ToggleSize::Sm => "h-8 min-w-8 px-1.5",
        ToggleSize::Lg => "h-10 min-w-10 px-2.5",
    };
    cn(&[
        "flex-row items-center justify-center gap-2 rounded-md hover:bg-muted disabled:opacity-50",
        variant_cls,
        if pressed { "bg-accent" } else { "" },
        size_cls,
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// Returns the foreground color utility class for a [`crate::native::Toggle`] given `pressed`.
pub const fn toggle_foreground(pressed: bool) -> &'static str {
    if pressed {
        "text-accent-foreground"
    } else {
        "text-foreground"
    }
}

/// Computes the label text Tailwind classes for a [`crate::native::Toggle`] given `pressed`.
pub fn toggle_text_classes(pressed: bool) -> String {
    cn(&["text-sm font-medium", toggle_foreground(pressed)])
}

/// Computes the container Tailwind classes for [`crate::native::ToggleGroup`].
pub fn toggle_group_classes(axis: Option<nsh_core::geometry::Axis>) -> String {
    match axis {
        Some(nsh_core::geometry::Axis::Vertical) => "flex-col items-center gap-1".to_owned(),
        None | Some(nsh_core::geometry::Axis::Horizontal) => {
            "flex-row items-center gap-1".to_owned()
        }
    }
}

/// Composable typed Rust toggle recipe for pure-Rust consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ToggleStyle {
    pub variant: ToggleVariant,
    pub size: ToggleSize,
    pub pressed: bool,
}

/// Starts a typed [`ToggleStyle`] recipe builder.
pub const fn toggle_style() -> ToggleStyle {
    ToggleStyle {
        variant: ToggleVariant::Default,
        size: ToggleSize::Default,
        pressed: false,
    }
}

impl ToggleStyle {
    pub const fn variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }

    pub const fn size(mut self, size: ToggleSize) -> Self {
        self.size = size;
        self
    }

    pub const fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn box_class(self) -> String {
        toggle_box_classes(self.variant, self.size, self.pressed)
    }

    pub fn class(self) -> String {
        self.box_class()
    }

    pub const fn foreground_class(self) -> &'static str {
        toggle_foreground(self.pressed)
    }

    pub fn text_class(self) -> String {
        toggle_text_classes(self.pressed)
    }

    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(self.box_class())))
    }
}

/// Composable typed Rust toggle-group recipe for pure-Rust consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ToggleGroupStyle {
    pub axis: Option<nsh_core::geometry::Axis>,
}

/// Starts a typed [`ToggleGroupStyle`] recipe builder.
pub const fn toggle_group_style() -> ToggleGroupStyle {
    ToggleGroupStyle { axis: None }
}

impl ToggleGroupStyle {
    pub const fn axis(mut self, axis: Option<nsh_core::geometry::Axis>) -> Self {
        self.axis = axis;
        self
    }

    pub fn class(self) -> String {
        toggle_group_classes(self.axis)
    }

    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(self.class())))
    }
}

// ---------------------------------------------------------------------------
// CollapsibleTrigger recipes & typed builder
// ---------------------------------------------------------------------------

/// Visual presentation of [`crate::native::CollapsibleTrigger`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum CollapsibleTriggerLook {
    /// Ghost `sm` button with a leading right-pointing chevron rotating 90° when open.
    #[default]
    Button,
    /// Compact muted sidebar section heading (`h-6`) with a trailing chevron.
    Heading,
}

impl CollapsibleTriggerLook {
    pub const ALL: [Self; 2] = [Self::Button, Self::Heading];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Heading => "heading",
        }
    }
}

/// Extra layout classes applied to the `button` look of [`crate::native::CollapsibleTrigger`].
pub const COLLAPSIBLE_BUTTON_TRIGGER_CLASS: &str = "self-start -ml-2";
/// Heading text classes for the `heading` look of [`crate::native::CollapsibleTrigger`].
pub const COLLAPSIBLE_HEADING_TEXT_CLASS: &str = "text-xs font-medium text-muted-foreground";

/// Computes the box classes for the `heading` look of [`crate::native::CollapsibleTrigger`].
pub fn collapsible_heading_trigger_classes() -> String {
    cn(&[
        "h-6 flex-row items-center gap-1 self-start rounded-sm px-1 hover:bg-accent disabled:opacity-50",
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// Computes the chevron icon classes for [`crate::native::CollapsibleTrigger`] given `look` and `open`.
pub fn collapsible_chevron_classes(look: CollapsibleTriggerLook, open: bool) -> String {
    match look {
        CollapsibleTriggerLook::Button => cn(&[
            "text-muted-foreground transition-transform duration-200 motion-reduce:transition-none",
            if open { "rotate-90" } else { "" },
        ]),
        CollapsibleTriggerLook::Heading => cn(&[
            "size-3.5 text-muted-foreground transition-transform duration-200 motion-reduce:transition-none",
            if !open { "-rotate-90" } else { "" },
        ]),
    }
}

/// Composable typed Rust collapsible-trigger recipe for pure-Rust consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CollapsibleTriggerStyle {
    pub look: CollapsibleTriggerLook,
    pub open: bool,
}

/// Starts a typed [`CollapsibleTriggerStyle`] recipe builder.
pub const fn collapsible_trigger_style() -> CollapsibleTriggerStyle {
    CollapsibleTriggerStyle {
        look: CollapsibleTriggerLook::Button,
        open: false,
    }
}

impl CollapsibleTriggerStyle {
    pub const fn look(mut self, look: CollapsibleTriggerLook) -> Self {
        self.look = look;
        self
    }

    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn box_class(self) -> String {
        match self.look {
            CollapsibleTriggerLook::Button => COLLAPSIBLE_BUTTON_TRIGGER_CLASS.to_owned(),
            CollapsibleTriggerLook::Heading => collapsible_heading_trigger_classes(),
        }
    }

    pub fn chevron_class(self) -> String {
        collapsible_chevron_classes(self.look, self.open)
    }

    pub const fn chevron_icon_name(self) -> &'static str {
        match self.look {
            CollapsibleTriggerLook::Button => "chevron-right",
            CollapsibleTriggerLook::Heading => "chevron-down",
        }
    }
}

// ---------------------------------------------------------------------------
// Resizable recipes & typed builder
// ---------------------------------------------------------------------------

/// Layout and resize direction of [`crate::native::ResizablePanelGroup`] and
/// [`crate::native::ResizableHandle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ResizableDirection {
    /// Panels placed side by side, separated by vertical handles dragged left/right.
    #[default]
    Horizontal,
    /// Panels stacked vertically, separated by horizontal handles dragged up/down.
    Vertical,
}

impl ResizableDirection {
    pub const ALL: [Self; 2] = [Self::Horizontal, Self::Vertical];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }

    pub const fn to_axis(self) -> nsh_core::geometry::Axis {
        match self {
            Self::Horizontal => nsh_core::geometry::Axis::Horizontal,
            Self::Vertical => nsh_core::geometry::Axis::Vertical,
        }
    }
}

/// Default viewport layout class for [`crate::native::ResizablePanelGroup`].
pub const RESIZABLE_GROUP_CLASS: &str = "flex-1";

/// Computes the 1 pt divider line classes for a resize handle along `direction`.
pub fn resizable_handle_classes(direction: ResizableDirection) -> String {
    cn(&[
        match direction {
            ResizableDirection::Horizontal => "w-px h-full",
            ResizableDirection::Vertical => "h-px w-full",
        },
        "bg-border group-hover:bg-ring group-active:bg-ring group-focus-visible:bg-ring",
    ])
}

/// [`resizable_handle_classes`] for panels that part by space or color alone: the line shows only
/// under the pointer, while dragged, and on keyboard focus.
pub fn resizable_quiet_handle_classes(direction: ResizableDirection) -> String {
    resizable_handle_classes(direction).replacen("bg-border", "bg-transparent", 1)
}

/// Computes the optional centered grip pill classes when `with_handle` is enabled.
pub fn resizable_handle_grip_classes(direction: ResizableDirection) -> String {
    cn(&[
        "items-center justify-center rounded-xs border border-border bg-border",
        match direction {
            ResizableDirection::Horizontal => "h-4 w-3",
            ResizableDirection::Vertical => "h-3 w-4",
        },
    ])
}

/// Composable typed Rust resizable recipe for pure-Rust consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResizableStyle {
    pub direction: ResizableDirection,
}

/// Starts a typed [`ResizableStyle`] recipe builder.
pub const fn resizable_style() -> ResizableStyle {
    ResizableStyle {
        direction: ResizableDirection::Horizontal,
    }
}

impl ResizableStyle {
    pub const fn direction(mut self, direction: ResizableDirection) -> Self {
        self.direction = direction;
        self
    }

    pub const fn group_class(self) -> &'static str {
        RESIZABLE_GROUP_CLASS
    }

    pub fn handle_class(self) -> String {
        resizable_handle_classes(self.direction)
    }

    pub fn grip_class(self) -> String {
        resizable_handle_grip_classes(self.direction)
    }
}

// ---------------------------------------------------------------------------
// ScrollArea recipes & typed builder
// ---------------------------------------------------------------------------

/// Base viewport layout class for [`crate::native::ScrollArea`].
pub const SCROLL_AREA_CLASS: &str = "min-h-0";
/// Track classes for the vertical scrollbar in `scrollbarTheme`.
pub const SCROLLBAR_VERTICAL_CLASS: &str = "w-2.5 p-px";
/// Track classes for the horizontal scrollbar in `scrollbarTheme`.
pub const SCROLLBAR_HORIZONTAL_CLASS: &str = "h-2.5 p-px";
/// Shared thumb classes for vertical and horizontal scrollbars in `scrollbarTheme`.
pub const SCROLLBAR_THUMB_CLASS: &str = "rounded-full bg-border";

/// Composable typed Rust scroll-area recipe for pure-Rust consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScrollAreaStyle;

/// Starts a typed [`ScrollAreaStyle`] recipe builder.
pub const fn scroll_area_style() -> ScrollAreaStyle {
    ScrollAreaStyle
}

impl ScrollAreaStyle {
    pub const fn class(self) -> &'static str {
        SCROLL_AREA_CLASS
    }

    pub const fn vertical_track_class(self) -> &'static str {
        SCROLLBAR_VERTICAL_CLASS
    }

    pub const fn horizontal_track_class(self) -> &'static str {
        SCROLLBAR_HORIZONTAL_CLASS
    }

    pub const fn thumb_class(self) -> &'static str {
        SCROLLBAR_THUMB_CLASS
    }

    /// Applies `min-h-0` (as typed `min_h(px(0.0))` so any host `.app_class(...)` stays intact)
    /// and the kit's [`crate::native::scrollbar_theme`] directly to a host-owned
    /// `nsh_core::prelude::Scroll` with zero wrapper.
    pub fn apply(self, element: nsh_core::prelude::Scroll) -> nsh_core::prelude::Scroll {
        use nsh_core::prelude::{Styled, px};
        element
            .scrollbar(crate::native::scroll_area::scrollbar_theme())
            .min_h(px(0.0))
    }
}

// ---------------------------------------------------------------------------
// Pure-layout composite recipes shared with thin TSX boundary components
// (`Item*`, `Empty*`, `Sidebar*`)
// ---------------------------------------------------------------------------

/// Visual surface of an `Item` list row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ItemVariant {
    #[default]
    Default,
    Outline,
    Muted,
    Warning,
}

/// Padding density of an `Item` list row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ItemSize {
    #[default]
    Default,
    Sm,
}

/// Computes the outer box classes for `Item`.
pub fn item_box(
    variant: ItemVariant,
    size: ItemSize,
    pressable: bool,
    selected: bool,
    disabled: bool,
) -> String {
    let variant_cls = match variant {
        ItemVariant::Default => "border-transparent bg-transparent",
        ItemVariant::Outline => "border-border",
        ItemVariant::Muted => "border-transparent bg-muted/50",
        ItemVariant::Warning => "border-warning-text",
    };
    let size_cls = match size {
        ItemSize::Default => "gap-4 p-4",
        ItemSize::Sm => "gap-2.5 px-4 py-3",
    };
    let pressable_cls = if pressable {
        cn(&[
            "hover:bg-accent/30 active:bg-accent/50 dark:hover:bg-accent/50 dark:active:bg-accent",
            FOCUS_RING,
        ])
    } else {
        String::new()
    };
    cn(&[
        "flex-row items-center rounded-md border",
        size_cls,
        variant_cls,
        &pressable_cls,
        if selected { "bg-accent" } else { "" },
        if disabled { "opacity-50" } else { "" },
        MOTION_COLOR,
    ])
}

/// Computes the leading media wrapper classes for `ItemMedia`.
pub fn item_media_box(icon: bool) -> String {
    cn(&[
        "shrink-0 items-center justify-center self-start",
        if icon {
            "size-8 rounded-sm border border-border bg-muted"
        } else {
            ""
        },
    ])
}

/// Container classes for `Empty`. As in shadcn/ui it has no frame of its own: the caller's
/// `border border-border` draws the dashed one.
pub const EMPTY_BOX_CLASS: &str =
    "min-w-0 items-center justify-center gap-6 rounded-lg border-dashed p-6";

/// Returns the container classes for `Empty`.
pub const fn empty_box() -> &'static str {
    EMPTY_BOX_CLASS
}

/// Computes the media wrapper classes for `EmptyMedia`.
pub fn empty_media_box(icon: bool) -> String {
    cn(&[
        "mb-2 items-center justify-center",
        if icon { "size-10 rounded-lg bg-muted" } else { "" },
    ])
}

/// Height preset of a `SidebarMenuButton`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum SidebarMenuButtonSize {
    #[default]
    Default,
    Sm,
    Lg,
}

/// Computes the outer box classes for `SidebarMenuButton`.
pub fn sidebar_menu_button_box(
    size: SidebarMenuButtonSize,
    is_active: bool,
    disabled: bool,
) -> String {
    let size_cls = match size {
        SidebarMenuButtonSize::Default => "h-8",
        SidebarMenuButtonSize::Sm => "h-7",
        SidebarMenuButtonSize::Lg => "h-12",
    };
    cn(&[
        "min-w-0 flex-row items-center gap-2 rounded-md p-2 hover:bg-sidebar-accent active:bg-sidebar-accent",
        size_cls,
        if is_active { "bg-sidebar-accent" } else { "" },
        if disabled { "opacity-50" } else { "" },
        MOTION_COLOR,
        FOCUS_RING,
    ])
}

/// Computes the label text classes for `SidebarMenuButton`.
pub fn sidebar_menu_button_text(size: SidebarMenuButtonSize, is_active: bool) -> String {
    cn(&[
        "min-w-0 flex-1 line-clamp-1",
        if size == SidebarMenuButtonSize::Sm {
            "text-xs"
        } else {
            "text-sm"
        },
        if is_active {
            "font-medium text-sidebar-accent-foreground"
        } else {
            "text-sidebar-foreground"
        },
    ])
}

// --- d4-modals ---
// ---------------------------------------------------------------------------
// ModalLayer, Dialog, and Sheet recipes & typed builders
// ---------------------------------------------------------------------------

/// Base positioning classes for [`crate::native::ModalLayer`].
pub const MODAL_LAYER_BASE_CLASS: &str = "absolute inset-0";
/// Base positioning classes for the screen-reader-hidden pointer-only modal scrim.
pub const MODAL_SCRIM_BASE_CLASS: &str = "absolute inset-0";
/// Theme color token name for the modal scrim backdrop.
pub const MODAL_SCRIM_TOKEN: &str = "scrim";
/// Fallback background utility class when the active theme does not define a `scrim` color token.
pub const MODAL_SCRIM_FALLBACK_CLASS: &str = "bg-black/50";

/// Centered layout classes for [`crate::native::Dialog`]'s modal layer.
pub const DIALOG_LAYER_BASE_CLASS: &str = "items-center justify-center";
/// Phone safe-area and horizontal gutter classes added to [`crate::native::Dialog`]'s modal layer
/// on non-desktop platforms so dialogs stay clear of notches, home indicators, and screen edges.
pub const DIALOG_LAYER_MOBILE_SAFE_AREA: &str =
    "px-4 pt-[calc(env(safe-area-inset-top)+16px)] pb-[calc(env(safe-area-inset-bottom)+16px)]";
/// Surface and layout classes for [`crate::native::Dialog`]'s content panel.
pub const DIALOG_PANEL_CLASS: &str =
    "w-full max-w-lg max-h-full gap-4 rounded-lg border border-border bg-background p-6 shadow-lg";
/// Positioning classes for [`crate::native::Dialog`]'s top-right close button wrapper.
pub const DIALOG_CLOSE_WRAPPER_CLASS: &str = "absolute right-3 top-3 z-10";
/// Box dimension (in points) of the `icon-sm` close button used to compute phone touch hit slop.
pub const DIALOG_CLOSE_ICON_SIZE: f32 = 32.0;
/// Layout classes for [`crate::native::DialogHeader`].
pub const DIALOG_HEADER_CLASS: &str = "gap-2 pr-8";
/// Base typography classes for [`crate::native::DialogTitle`].
pub const DIALOG_TITLE_BASE_CLASS: &str = "text-lg font-semibold leading-snug text-foreground";
/// Typography classes for [`crate::native::DialogDescription`].
pub const DIALOG_DESCRIPTION_CLASS: &str = "text-sm text-muted-foreground";
/// Layout classes for [`crate::native::DialogFooter`].
pub const DIALOG_FOOTER_CLASS: &str = "flex-row items-center justify-end gap-2";
/// Container layout classes for [`crate::native::DialogBody`].
pub const DIALOG_BODY_CLASS: &str = "gap-3";
/// Default text classes for string children inside [`crate::native::DialogBody`].
pub const DIALOG_BODY_TEXT_CLASS: &str = "text-sm text-muted-foreground";

/// Base surface classes for [`crate::native::Sheet`]'s sliding edge panel.
pub const SHEET_PANEL_BASE_CLASS: &str = "gap-4 border-border bg-background shadow-lg";
/// Base positioning classes for [`crate::native::Sheet`]'s top-right close button wrapper.
pub const SHEET_CLOSE_WRAPPER_BASE_CLASS: &str = "absolute right-3 top-3 z-10";
/// Box dimension (in points) of [`crate::native::Sheet`]'s `icon-sm` close button for hit slop.
pub const SHEET_CLOSE_ICON_SIZE: f32 = 32.0;
/// Layout classes for [`crate::native::SheetHeader`].
pub const SHEET_HEADER_CLASS: &str = "gap-1.5 p-4 pr-12";
/// Base typography classes for [`crate::native::SheetTitle`].
pub const SHEET_TITLE_BASE_CLASS: &str = "text-base font-semibold text-foreground";
/// Typography classes for [`crate::native::SheetDescription`].
pub const SHEET_DESCRIPTION_CLASS: &str = "text-sm text-muted-foreground";
/// Body container classes for [`crate::native::SheetContent`].
pub const SHEET_CONTENT_CLASS: &str = "flex-1 gap-3 px-4";
/// Footer container classes for [`crate::native::SheetFooter`].
pub const SHEET_FOOTER_CLASS: &str = "gap-2 p-4";

/// Accessibility role of a modal overlay (`"dialog"` or `"alertdialog"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ModalRole {
    /// Standard modal dialog (`role="dialog"`).
    #[default]
    Dialog,
    /// Alert dialog requesting confirmation before a consequential action (`role="alertdialog"`).
    #[prop(rename = "alertdialog")]
    AlertDialog,
}

impl ModalRole {
    /// All supported [`ModalRole`] variants.
    pub const ALL: [Self; 2] = [Self::Dialog, Self::AlertDialog];

    /// Returns the ARIA role string (`"dialog"` or `"alertdialog"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dialog => "dialog",
            Self::AlertDialog => "alertdialog",
        }
    }

    /// Maps this role to `nsh-core`'s [`nsh_core::AccessibilityRole`].
    pub const fn accessibility_role(self) -> nsh_core::AccessibilityRole {
        match self {
            Self::Dialog => nsh_core::AccessibilityRole::Dialog,
            Self::AlertDialog => nsh_core::AccessibilityRole::AlertDialog,
        }
    }
}

/// Edge of the screen from which a [`crate::native::Sheet`] presents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum SheetSide {
    /// Trailing side panel (`w-80`, full height, default).
    #[default]
    Right,
    /// Leading side panel (`w-80`, full height).
    Left,
    /// Bottom drawer panel (`w-full`, border on top).
    Bottom,
    /// Top drawer panel (`w-full`, border on bottom).
    Top,
}

impl SheetSide {
    /// All supported [`SheetSide`] variants.
    pub const ALL: [Self; 4] = [Self::Right, Self::Left, Self::Bottom, Self::Top];

    /// Returns the string name (`"right"`, `"left"`, `"bottom"`, or `"top"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Left => "left",
            Self::Bottom => "bottom",
            Self::Top => "top",
        }
    }
}

/// Resolves the [`nsh_core::ModalAnimation`] for a `Dialog` or `Sheet` given an explicit
/// `reduced_motion` preference (`None` under reduced motion, `Fade` otherwise).
pub const fn dialog_animation_for(reduced_motion: bool) -> nsh_core::ModalAnimation {
    if reduced_motion {
        nsh_core::ModalAnimation::None
    } else {
        nsh_core::ModalAnimation::Fade
    }
}

/// Resolves the active runtime's [`nsh_core::ModalAnimation`] reactively (`None` under
/// `reduce_motion()`, `Fade` otherwise; defaults to `Fade` outside an engine).
pub fn dialog_animation() -> nsh_core::ModalAnimation {
    let reduced = nsh_core::prelude::try_os().is_some() && nsh_core::prelude::reduce_motion();
    dialog_animation_for(reduced)
}

/// Computes the modal layer root classes (`"absolute inset-0"` merged with `layout_class`).
pub fn modal_layer_classes(layout_class: Option<&str>) -> String {
    cn(&[MODAL_LAYER_BASE_CLASS, layout_class.unwrap_or("")])
}

/// Computes the screen-reader-hidden scrim backdrop classes given a resolved background class.
pub fn modal_scrim_classes(scrim_bg_class: &str) -> String {
    cn(&[MODAL_SCRIM_BASE_CLASS, scrim_bg_class])
}

/// Computes the scrim backdrop classes using the active runtime's `scrim` color token (or
/// `"bg-black/50"` fallback).
pub fn active_modal_scrim_classes() -> String {
    let scrim_bg = active_color_class(
        ColorProperty::Bg,
        MODAL_SCRIM_TOKEN,
        MODAL_SCRIM_FALLBACK_CLASS,
    );
    modal_scrim_classes(&scrim_bg)
}

/// Computes the modal layer positioning classes for [`crate::native::Dialog`], adding phone
/// horizontal gutters and notch/home-indicator safe-area padding when `desktop` is `false`.
pub fn dialog_layer_classes(desktop: bool) -> String {
    if desktop {
        DIALOG_LAYER_BASE_CLASS.to_owned()
    } else {
        cn(&[DIALOG_LAYER_BASE_CLASS, DIALOG_LAYER_MOBILE_SAFE_AREA])
    }
}

/// Computes the content panel classes for [`crate::native::Dialog`], appending any caller override.
pub fn dialog_panel_classes(panel_class: Option<&str>) -> String {
    cn(&[DIALOG_PANEL_CLASS, panel_class.unwrap_or("")])
}

/// Computes [`crate::native::DialogTitle`] typography classes honoring `ControlDefaults::title_font`.
pub fn dialog_title_classes(defaults: &ControlDefaults) -> String {
    cn(&[
        defaults.title_font.as_deref().unwrap_or(""),
        DIALOG_TITLE_BASE_CLASS,
    ])
}

/// Returns the modal layer alignment classes for a [`SheetSide`].
pub const fn sheet_layer_classes(side: SheetSide) -> &'static str {
    match side {
        SheetSide::Right => "flex-row justify-end",
        SheetSide::Left => "flex-row justify-start",
        SheetSide::Bottom => "justify-end",
        SheetSide::Top => "justify-start",
    }
}

/// Returns the edge sizing and inner border classes for a [`SheetSide`] panel.
pub const fn sheet_side_panel_classes(side: SheetSide) -> &'static str {
    match side {
        SheetSide::Right => "h-full w-80 border-l",
        SheetSide::Left => "h-full w-80 border-r",
        SheetSide::Bottom => "w-full border-t",
        SheetSide::Top => "w-full border-b",
    }
}

/// Returns the phone safe-area padding classes for a [`SheetSide`] panel so content stays clear of
/// notches, display cutouts, and the home indicator.
pub const fn sheet_safe_area_classes(side: SheetSide) -> &'static str {
    match side {
        SheetSide::Right => {
            "pt-[env(safe-area-inset-top)] pb-[env(safe-area-inset-bottom)] pr-[env(safe-area-inset-right)]"
        }
        SheetSide::Left => {
            "pt-[env(safe-area-inset-top)] pb-[env(safe-area-inset-bottom)] pl-[env(safe-area-inset-left)]"
        }
        SheetSide::Bottom => {
            "pb-[env(safe-area-inset-bottom)] pl-[env(safe-area-inset-left)] pr-[env(safe-area-inset-right)]"
        }
        SheetSide::Top => {
            "pt-[env(safe-area-inset-top)] pl-[env(safe-area-inset-left)] pr-[env(safe-area-inset-right)]"
        }
    }
}

/// Returns the phone safe-area margin offset classes for [`crate::native::Sheet`]'s absolutely
/// positioned top-right close button.
pub const fn sheet_close_safe_area_classes(side: SheetSide) -> &'static str {
    match side {
        SheetSide::Right => "mt-[env(safe-area-inset-top)] mr-[env(safe-area-inset-right)]",
        SheetSide::Left => "mt-[env(safe-area-inset-top)]",
        SheetSide::Bottom => "mr-[env(safe-area-inset-right)]",
        SheetSide::Top => "mt-[env(safe-area-inset-top)] mr-[env(safe-area-inset-right)]",
    }
}

/// Computes the panel Tailwind classes for [`crate::native::Sheet`] at `side` and platform `desktop`
/// flag, appending any caller override.
pub fn sheet_panel_classes(side: SheetSide, desktop: bool, panel_class: Option<&str>) -> String {
    cn(&[
        SHEET_PANEL_BASE_CLASS,
        sheet_side_panel_classes(side),
        if desktop {
            ""
        } else {
            sheet_safe_area_classes(side)
        },
        panel_class.unwrap_or(""),
    ])
}

/// Computes the wrapper classes for [`crate::native::Sheet`]'s top-right close button, adding
/// safe-area margins on non-desktop platforms.
pub fn sheet_close_wrapper_classes(side: SheetSide, desktop: bool) -> String {
    cn(&[
        SHEET_CLOSE_WRAPPER_BASE_CLASS,
        if desktop {
            ""
        } else {
            sheet_close_safe_area_classes(side)
        },
    ])
}

/// Computes [`crate::native::SheetTitle`] typography classes honoring `ControlDefaults::title_font`.
pub fn sheet_title_classes(defaults: &ControlDefaults) -> String {
    cn(&[
        defaults.title_font.as_deref().unwrap_or(""),
        SHEET_TITLE_BASE_CLASS,
    ])
}

/// Composable typed Rust dialog surface recipe for pure-Rust consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DialogStyle;

/// Starts a typed [`DialogStyle`] recipe builder.
pub const fn dialog_style() -> DialogStyle {
    DialogStyle
}

impl DialogStyle {
    /// Resolves modal layer alignment and safe-area classes for an explicit `desktop` flag.
    pub fn layer_class_for(self, desktop: bool) -> String {
        dialog_layer_classes(desktop)
    }

    /// Resolves modal layer classes for the active runtime platform.
    pub fn layer_class(self) -> String {
        dialog_layer_classes(crate::touch::is_desktop_runtime())
    }

    /// Resolves default dialog panel surface classes.
    pub fn panel_class(self) -> String {
        DIALOG_PANEL_CLASS.to_owned()
    }

    /// Resolves dialog title classes using explicit [`ControlDefaults`].
    pub fn title_class_with(self, defaults: &ControlDefaults) -> String {
        dialog_title_classes(defaults)
    }

    /// Resolves dialog title classes using the active runtime's [`ControlDefaults`].
    pub fn title_class(self) -> String {
        dialog_title_classes(&control_defaults())
    }

    /// Applies reactive panel `.app_class(...)` directly to any host-owned element.
    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(DIALOG_PANEL_CLASS)))
    }
}

/// Composable typed Rust sheet surface recipe for pure-Rust consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SheetStyle {
    /// Edge of the screen the sheet anchors against.
    pub side: SheetSide,
}

/// Starts a typed [`SheetStyle`] recipe builder (defaulting to [`SheetSide::Right`]).
pub const fn sheet_style() -> SheetStyle {
    SheetStyle {
        side: SheetSide::Right,
    }
}

impl SheetStyle {
    /// Sets the edge [`SheetSide`] for this sheet recipe.
    pub const fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }

    /// Returns the modal layer alignment classes for this sheet's side.
    pub const fn layer_class(self) -> &'static str {
        sheet_layer_classes(self.side)
    }

    /// Resolves the panel surface and safe-area classes for an explicit `desktop` flag.
    pub fn panel_class_for(self, desktop: bool) -> String {
        sheet_panel_classes(self.side, desktop, None)
    }

    /// Resolves the panel surface and safe-area classes for the active runtime platform.
    pub fn panel_class(self) -> String {
        sheet_panel_classes(self.side, crate::touch::is_desktop_runtime(), None)
    }

    /// Resolves sheet title classes using explicit [`ControlDefaults`].
    pub fn title_class_with(self, defaults: &ControlDefaults) -> String {
        sheet_title_classes(defaults)
    }

    /// Resolves sheet title classes using the active runtime's [`ControlDefaults`].
    pub fn title_class(self) -> String {
        sheet_title_classes(&control_defaults())
    }

    /// Applies reactive panel `.app_class(...)` directly to any host-owned element.
    pub fn apply<E: Element>(self, element: E) -> E {
        element.app_class(move || Some(SharedString::from(self.panel_class())))
    }
}
