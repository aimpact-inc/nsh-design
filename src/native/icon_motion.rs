//! Which control's hover plays the motion of the icons inside it. Only the `kubai` icons move, so
//! without that feature both functions leave their control as it is.

#[cfg(feature = "kubai")]
use nsh_core::prelude::*;

/// The hover of the control around an icon, or nothing where icons keep still.
#[cfg(feature = "kubai")]
#[derive(Clone, Copy)]
struct IconHover(Option<Memo<bool>>);

/// Plays the icons inside `control` while the mouse is over it and it is not `disabled`.
#[cfg(feature = "kubai")]
pub(crate) fn plays_icons<E: ComponentBuilder>(
    control: E,
    disabled: impl Fn() -> bool + 'static,
) -> E {
    let over = signal(false);
    provide_context(IconHover(Some(computed(move || over.get() && !disabled()))));
    control
        .on_mouse_enter(move |_: &MouseEvent| over.set(true))
        .on_mouse_leave(move |_: &MouseEvent| over.set(false))
}

#[cfg(not(feature = "kubai"))]
pub(crate) fn plays_icons<E>(control: E, _disabled: impl Fn() -> bool + 'static) -> E {
    control
}

/// Keeps the icons below still, whatever control they are in.
pub(crate) fn rest_icons() {
    #[cfg(feature = "kubai")]
    provide_context(IconHover(None));
}

/// The hover that plays an icon here, if any control around it does.
#[cfg(feature = "kubai")]
pub(crate) fn use_icon_hover() -> Option<Memo<bool>> {
    use_context::<IconHover>().and_then(|hover| hover.0)
}
