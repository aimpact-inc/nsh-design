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
        "h-5 shrink-0 flex-row items-center justify-center gap-1 self-start rounded-full border px-2",
        variant_cls,
    ])
}

/// Opaque card underlay classes used when `Badge` has `over_picture = true`.
pub const fn badge_underlay_box() -> &'static str {
    "self-start rounded-full bg-card"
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
        ButtonFinish::Variant(ButtonVariant::Default) => {
            "bg-primary shadow-xs hover:bg-[color-mix(in_srgb,var(--primary)_90%,var(--foreground))] selected:hover:bg-accent dark:selected:hover:bg-accent"
        }
        ButtonFinish::Variant(ButtonVariant::Destructive) => {
            "bg-destructive shadow-xs hover:bg-destructive/90 selected:hover:bg-accent dark:selected:hover:bg-accent focus-visible:ring-destructive/20 dark:bg-destructive/60 dark:focus-visible:ring-destructive/40"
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
}
