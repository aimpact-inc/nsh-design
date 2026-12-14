//! Native Rust `Skeleton` loading placeholder respecting `reduce_motion()`.

use nsh_core::prelude::*;

use crate::recipes::skeleton_classes;

/// Props of [`Skeleton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SkeletonProps {}

/// Loading placeholder block (`h-4 rounded-md bg-accent`) hidden from assistive technologies that
/// pulses (`animate-pulse`) unless `reduce_motion()` is active.
#[component]
pub fn Skeleton(_props: SkeletonProps) -> impl IntoElement {
    view()
        .accessibility_elements_hidden(true)
        .app_class(move || Some(SharedString::from(skeleton_classes(reduce_motion()))))
}
