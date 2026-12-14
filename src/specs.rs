//! Shared language-neutral variant and size specifications for D1-D4 Rust controls.

pub use crate::generated::controls::*;

/// Looks up a card variant specification by name (`"default"`, `"muted"`, `"warning"`).
pub fn card_variant(name: &str) -> Option<&'static CardVariantSpec> {
    CARD_VARIANTS.iter().find(|v| v.name == name)
}

/// Looks up a card size specification by name (`"default"`, `"sm"`, `"xs"`).
pub fn card_size(name: &str) -> Option<&'static CardSizeSpec> {
    CARD_SIZES.iter().find(|s| s.name == name)
}

/// Looks up a badge variant specification by name.
pub fn badge_variant(name: &str) -> Option<&'static BadgeVariantSpec> {
    BADGE_VARIANTS.iter().find(|v| v.name == name)
}

/// Looks up a status icon tone specification by tone name.
pub fn status_icon_tone(tone: &str) -> Option<&'static StatusIconToneSpec> {
    STATUS_ICON_TONES.iter().find(|t| t.tone == tone)
}

/// Looks up a button size specification by name.
pub fn button_size(name: &str) -> Option<&'static ButtonSizeSpec> {
    BUTTON_SIZES.iter().find(|s| s.name == name)
}

/// Looks up a button variant specification by name.
pub fn button_variant(name: &str) -> Option<&'static ButtonVariantSpec> {
    BUTTON_VARIANTS.iter().find(|v| v.name == name)
}

/// Looks up a switch size specification by name (`"default"`, `"lg"`).
pub fn switch_size(name: &str) -> Option<&'static SwitchSizeSpec> {
    SWITCH_SIZES.iter().find(|s| s.name == name)
}

/// Looks up a tabs list variant specification by name (`"default"`, `"line"`, `"chips"`).
pub fn tabs_variant(name: &str) -> Option<&'static TabsVariantSpec> {
    TABS_VARIANTS.iter().find(|v| v.name == name)
}
