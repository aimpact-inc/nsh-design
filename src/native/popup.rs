//! Single-authority popup surface and item class recipes shared by `Select`, `Popover`,
//! `DropdownMenu`, `ContextMenu`, and `HoverCard` in both Rust and TSX.

use nsh_core::platform::Os;

use crate::recipes::{MOTION_COLOR, MOTION_POPUP, cn};
use crate::touch::{current_touch_row, touch_row_for};

/// Base surface classes for floating popups (`bg-popover`, hairline border, `rounded-md`,
/// `shadow-md`).
pub const POPUP_SURFACE_BASE: &str = "rounded-md border border-border bg-popover shadow-md";

/// Base interactive row classes for menu and select popup items.
pub const POPUP_ITEM_BASE: &str = "flex-row items-center gap-2 rounded-sm px-2 py-1.5 hover:bg-accent focus:bg-accent selected:bg-accent disabled:opacity-50";

/// Compact desktop minimum row height applied when the platform does not require phone touch rows.
pub const POPUP_ITEM_DESKTOP_MIN_HEIGHT: &str = "min-h-8";

/// Computes the shared popup surface classes (`bg-popover`, hairline border, `rounded-md`,
/// `shadow-md`, plus [`MOTION_POPUP`]).
pub fn popup_surface() -> String {
    cn(&[POPUP_SURFACE_BASE, MOTION_POPUP])
}

/// Computes the shared popup item row classes using an explicit platform touch-row class
/// (`"min-h-11"` on iOS, `"min-h-12"` on Android, or `""` falling back to `"min-h-8"` on desktop).
pub fn popup_item_with_touch_row(touch_row: &str) -> String {
    let min_height = if touch_row.trim().is_empty() {
        POPUP_ITEM_DESKTOP_MIN_HEIGHT
    } else {
        touch_row
    };
    cn(&[min_height, POPUP_ITEM_BASE, MOTION_COLOR])
}

/// Computes the shared popup item row classes for an explicit `(desktop, os)` platform pair:
/// `"min-h-11"` (≥44 pt) on iOS phones, `"min-h-12"` (≥48 dp) on Android phones, and `"min-h-8"`
/// on desktop.
pub fn popup_item_for(desktop: bool, platform_os: Os) -> String {
    popup_item_with_touch_row(touch_row_for(desktop, platform_os))
}

/// Computes the shared popup item row classes for the active NSH runtime (reactively honoring
/// [`current_touch_row`] on phones and `"min-h-8"` on desktop or outside an engine).
pub fn popup_item() -> String {
    popup_item_with_touch_row(current_touch_row())
}
