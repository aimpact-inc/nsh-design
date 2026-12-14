//! Platform touch-target sizing and button hit-slop policy.

use nsh_core::{
    platform::Os,
    prelude::{is_desktop, os, try_os},
};

use crate::recipes::ButtonVariant;

/// Default hit slop (in points) for non-desktop buttons so adjacent controls separated by `gap-1`
/// do not overlap hit areas.
pub const BUTTON_HIT_SLOP_MOBILE: f32 = 4.0;

/// Returns whether the current runtime uses desktop pointer ergonomics (defaults to `true` outside
/// a running NSH engine).
pub fn is_desktop_runtime() -> bool {
    if try_os().is_none() {
        return true;
    }
    is_desktop()
}

/// Minimum touch target dimension in points: `0` on desktops, `48` on Android, `44` on iOS / other
/// non-desktop platforms.
pub const fn touch_target_for(desktop: bool, platform_os: Os) -> f32 {
    if desktop {
        0.0
    } else if matches!(platform_os, Os::Android) {
        48.0
    } else {
        44.0
    }
}

/// Minimum row height utility class for touch targets (`""` on desktop, `"min-h-11"` on iOS,
/// `"min-h-12"` on Android).
pub const fn touch_row_for(desktop: bool, platform_os: Os) -> &'static str {
    if desktop {
        ""
    } else if matches!(platform_os, Os::Android) {
        "min-h-12"
    } else {
        "min-h-11"
    }
}

/// Touch slop needed to expand a standalone control of `size` points up to the platform minimum
/// touch target.
pub fn touch_slop_for(desktop: bool, platform_os: Os, size: f32) -> Option<f32> {
    let target = touch_target_for(desktop, platform_os);
    if target > size {
        Some((target - size) / 2.0)
    } else {
        None
    }
}

/// Default button hit slop for a platform and variant: `None` on desktop OR for
/// [`ButtonVariant::Overlay`] (whose box over a picture is exact), `Some(4.0)` otherwise.
pub const fn button_hit_slop_for(desktop: bool, variant: ButtonVariant) -> Option<f32> {
    if desktop || matches!(variant, ButtonVariant::Overlay) {
        None
    } else {
        Some(BUTTON_HIT_SLOP_MOBILE)
    }
}

/// Default button hit slop in the active NSH runtime.
pub fn current_button_hit_slop(variant: ButtonVariant) -> Option<f32> {
    button_hit_slop_for(is_desktop_runtime(), variant)
}

/// Minimum row height utility class in the active NSH runtime.
pub fn current_touch_row() -> &'static str {
    if try_os().is_none() {
        return "";
    }
    touch_row_for(is_desktop(), os())
}

/// Standalone touch slop in the active NSH runtime.
pub fn current_touch_slop(size: f32) -> Option<f32> {
    try_os()?;
    touch_slop_for(is_desktop(), os(), size)
}
