//! Reactive foreground inheritance context for Rust controls (`Badge`, `Button`, `Icon`, `Spinner`).

use std::rc::Rc;

use nsh_core::prelude::{SharedString, provide_context, use_context};

/// Reactive foreground class accessor provided by controls like `Badge` and `Button` so child
/// `Icon` and `Spinner` elements inherit foreground color (and icon dimensions like `size-3`).
#[derive(Clone)]
pub struct ForegroundCtx(Rc<dyn Fn() -> SharedString>);

impl ForegroundCtx {
    pub fn read(&self) -> SharedString {
        (self.0)()
    }
}

/// Provides a reactive foreground class accessor to Rust descendant controls.
pub fn provide_foreground(reader: impl Fn() -> SharedString + 'static) {
    provide_context(ForegroundCtx(Rc::new(reader)));
}

/// Reads the nearest Rust [`ForegroundCtx`] reactively, or `"text-foreground"` when none is
/// provided.
pub fn use_foreground() -> SharedString {
    use_context::<ForegroundCtx>()
        .map(|ctx| ctx.read())
        .unwrap_or_else(|| SharedString::from("text-foreground"))
}
