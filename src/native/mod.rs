//! Native Rust controls for `nsh-design` (D1 vertical slice).

pub mod badge;
pub mod button;
pub mod card;
pub mod foreground;
pub mod icon;
pub mod overlay;
pub mod popup;
pub mod spinner;
pub mod typography;

pub use badge::{
    Badge, BadgeElement, BadgeProps, StatusIcon, StatusIconElement, StatusIconProps, badge,
    status_icon,
};
pub use button::{
    Button, ButtonElement, ButtonEvent, ButtonProps, IconButton, IconButtonElement,
    IconButtonEvent, IconButtonProps, button, icon_button,
};
pub use card::{
    Card, CardAction, CardActionElement, CardActionProps, CardContent, CardContentElement,
    CardContentProps, CardDescription, CardDescriptionElement, CardDescriptionProps, CardElement,
    CardFooter, CardFooterElement, CardFooterProps, CardHeader, CardHeaderElement,
    CardHeaderProps, CardProps, CardSizeCtx, CardTitle, CardTitleElement, CardTitleProps, card,
    card_action, card_content, card_description, card_footer, card_header, card_title,
    use_card_size,
};
pub use foreground::{ForegroundCtx, provide_foreground, use_foreground};
pub use icon::{Icon, IconElement, IconProps, icon};
pub use overlay::{
    OverlayGuard, OverlayTracker, acquire_overlay, overlay_count, overlay_open, track_overlay,
};
pub use popup::{
    POPUP_ITEM_BASE, POPUP_ITEM_DESKTOP_MIN_HEIGHT, POPUP_SURFACE_BASE, popup_item, popup_item_for,
    popup_item_with_touch_row, popup_surface,
};
pub use spinner::{Spinner, SpinnerElement, SpinnerProps, spinner};
pub use typography::{Text, TextElement, TextProps, resolve_text_base_style, text};
