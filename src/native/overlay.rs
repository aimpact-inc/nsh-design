//! Single-owner per-runtime overlay bookkeeping shared by Rust controls and TSX wrappers.
//!
//! Every open overlay in a surface (whether opened by a Rust control such as `Select`, `Dialog`,
//! `Sheet`, `Popover`, `DropdownMenu`, `ContextMenu`, or by a TSX wrapper via `trackOverlay`)
//! holds a unique token in `nsh_core::prelude::global::<OverlayCounter>()`. Because state is
//! scoped to the active NSH runtime with zero process-global mutable statics, separate engines and
//! headless tests are completely isolated.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::fmt;
use std::rc::{Rc, Weak};

use nsh_core::prelude::{Callback, ModuleCx, cleanup, effect, module, try_global, untracked};

/// Per-runtime token ledger and JS mirror listeners backing [`OverlayCounter`].
#[derive(Default)]
struct OverlayLedger {
    next_token: u64,
    rust_active: BTreeSet<u64>,
    js_active: BTreeSet<u64>,
    next_listener_id: u64,
    listeners: Vec<(u64, Callback<(u32, u32)>)>,
}

#[derive(Clone, Copy)]
enum TokenOwner {
    Rust,
    Js,
}

impl OverlayLedger {
    fn is_active(&self, token: u64) -> bool {
        self.rust_active.contains(&token) || self.js_active.contains(&token)
    }

    fn total_count(&self) -> u32 {
        u32::try_from(self.rust_active.len() + self.js_active.len()).unwrap_or(u32::MAX)
    }

    fn rust_count(&self) -> u32 {
        u32::try_from(self.rust_active.len()).unwrap_or(u32::MAX)
    }

    fn allocate_token(&mut self) -> u64 {
        loop {
            self.next_token = self.next_token.wrapping_add(1);
            if self.next_token != 0 && !self.is_active(self.next_token) {
                return self.next_token;
            }
        }
    }

    fn allocate_listener_id(&mut self) -> u64 {
        loop {
            self.next_listener_id = self.next_listener_id.wrapping_add(1);
            if self.next_listener_id != 0
                && !self
                    .listeners
                    .iter()
                    .any(|(id, _)| *id == self.next_listener_id)
            {
                return self.next_listener_id;
            }
        }
    }
}

/// Per-runtime reactive overlay state stored in [`nsh_core::prelude::global`].
#[derive(Default, Clone)]
struct OverlayCounter {
    count: u32,
    rust_count: u32,
    ledger: Rc<RefCell<OverlayLedger>>,
}

fn acquire_token(owner: TokenOwner) -> Option<(u64, Weak<RefCell<OverlayLedger>>)> {
    let sig = try_global::<OverlayCounter>()?;
    let ledger_rc = sig.with_untracked(|counter| Rc::clone(&counter.ledger));
    let (token, new_count, new_rust_count, listeners) = {
        let mut ledger = ledger_rc.borrow_mut();
        let token = ledger.allocate_token();
        match owner {
            TokenOwner::Rust => {
                ledger.rust_active.insert(token);
            }
            TokenOwner::Js => {
                ledger.js_active.insert(token);
            }
        }
        let new_count = ledger.total_count();
        let new_rust_count = ledger.rust_count();
        let listeners: Vec<_> = ledger.listeners.iter().map(|(_, cb)| cb.clone()).collect();
        (token, new_count, new_rust_count, listeners)
    };
    sig.try_set(OverlayCounter {
        count: new_count,
        rust_count: new_rust_count,
        ledger: Rc::clone(&ledger_rc),
    });
    for listener in listeners {
        listener.post((new_count, new_rust_count));
    }
    Some((token, Rc::downgrade(&ledger_rc)))
}

fn release_token_in_ledger(token: u64, ledger_rc: &Rc<RefCell<OverlayLedger>>) -> bool {
    if token == 0 {
        return false;
    }
    let (new_count, new_rust_count, listeners) = {
        let mut ledger = ledger_rc.borrow_mut();
        let removed = ledger.rust_active.remove(&token) || ledger.js_active.remove(&token);
        if !removed {
            return false;
        }
        let new_count = ledger.total_count();
        let new_rust_count = ledger.rust_count();
        let listeners: Vec<_> = ledger.listeners.iter().map(|(_, cb)| cb.clone()).collect();
        (new_count, new_rust_count, listeners)
    };
    if let Some(sig) = try_global::<OverlayCounter>() {
        let same_runtime = sig.with_untracked(|counter| Rc::ptr_eq(&counter.ledger, ledger_rc));
        if same_runtime {
            sig.try_set(OverlayCounter {
                count: new_count,
                rust_count: new_rust_count,
                ledger: Rc::clone(ledger_rc),
            });
        }
    }
    for listener in listeners {
        listener.post((new_count, new_rust_count));
    }
    true
}

fn release_token(token: u64) -> bool {
    if token == 0 {
        return false;
    }
    let Some(sig) = try_global::<OverlayCounter>() else {
        return false;
    };
    let ledger_rc = sig.with_untracked(|counter| Rc::clone(&counter.ledger));
    release_token_in_ledger(token, &ledger_rc)
}

fn current_count_untracked() -> u32 {
    try_global::<OverlayCounter>()
        .map(|sig| sig.with_untracked(|counter| counter.count))
        .unwrap_or(0)
}

/// Returns `true` reactively while any kit overlay (`Dialog`, `AlertDialog`, `Sheet`,
/// `DropdownMenu`, `ContextMenu`, `Popover`, or a `Select` popup) is open in the current runtime.
///
/// Outside an entered NSH runtime, returns `false`.
pub fn overlay_open() -> bool {
    overlay_count() > 0
}

/// Returns the number of currently open overlays reactively in the current runtime (`0` outside an
/// entered NSH runtime).
pub fn overlay_count() -> u32 {
    try_global::<OverlayCounter>()
        .map(|sig| sig.with(|counter| counter.count))
        .unwrap_or(0)
}

/// Returns the number of currently open Rust-owned overlays reactively in the current runtime
/// (excluding tokens acquired via [`OverlayTracker::acquire`]; `0` outside an entered runtime).
pub fn rust_overlay_count() -> u32 {
    try_global::<OverlayCounter>()
        .map(|sig| sig.with(|counter| counter.rust_count))
        .unwrap_or(0)
}

/// RAII guard for a single active overlay registration in the current runtime.
///
/// Dropping this guard (whether explicitly, at scope exit, or when an owning component/parent
/// unmounts) idempotently releases its registration so stale overlay counts are impossible.
#[must_use = "dropping OverlayGuard immediately releases the overlay registration"]
pub struct OverlayGuard {
    token: Option<u64>,
    ledger: Option<Weak<RefCell<OverlayLedger>>>,
}

impl OverlayGuard {
    /// Returns the unique token held by this guard while active, or `None` once released or when
    /// acquired outside an active runtime.
    pub fn token(&self) -> Option<u64> {
        self.token
    }

    /// Returns `true` if this guard still owns an unreleased overlay registration.
    pub fn is_active(&self) -> bool {
        self.token.is_some()
    }

    /// Explicitly releases the overlay registration before the guard goes out of scope.
    ///
    /// Calling `release()` is idempotent with [`Drop`]: the subsequent drop becomes a no-op.
    pub fn release(mut self) {
        self.release_inner();
    }

    fn release_inner(&mut self) {
        let Some(token) = self.token.take() else {
            return;
        };
        let Some(ledger_rc) = self.ledger.take().and_then(|weak| weak.upgrade()) else {
            return;
        };
        let _ = release_token_in_ledger(token, &ledger_rc);
    }
}

impl Drop for OverlayGuard {
    fn drop(&mut self) {
        self.release_inner();
    }
}

impl fmt::Debug for OverlayGuard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OverlayGuard")
            .field("token", &self.token)
            .field("active", &self.is_active())
            .finish()
    }
}

/// Acquires one overlay slot in the current runtime and returns an RAII [`OverlayGuard`] that
/// automatically releases it on drop.
///
/// Outside an entered NSH runtime, returns an inactive guard whose drop is a safe no-op.
pub fn acquire_overlay() -> OverlayGuard {
    match acquire_token(TokenOwner::Rust) {
        Some((token, ledger)) => OverlayGuard {
            token: Some(token),
            ledger: Some(ledger),
        },
        None => OverlayGuard {
            token: None,
            ledger: None,
        },
    }
}

/// Counts the caller's overlay as open in the current runtime whenever `open()` is `true`, and
/// automatically releases the registration when `open()` becomes `false` or the owning scope
/// unmounts.
///
/// Repeated `true` or `false` evaluations are deduplicated so sibling signal invalidations never
/// double-count or double-release.
pub fn track_overlay(open: impl Fn() -> bool + 'static) {
    if try_global::<OverlayCounter>().is_none() {
        return;
    }
    let active_token = Rc::new(Cell::new(None::<u64>));
    let cleanup_token = Rc::clone(&active_token);

    effect(move || {
        let next = open();
        untracked(|| match (next, active_token.get()) {
            (true, None) => {
                if let Some((token, _)) = acquire_token(TokenOwner::Rust) {
                    active_token.set(Some(token));
                }
            }
            (false, Some(token)) => {
                active_token.set(None);
                let _ = release_token(token);
            }
            _ => {}
        });
    });

    cleanup(move || {
        if let Some(token) = cleanup_token.take() {
            let _ = release_token(token);
        }
    });
}

// ---------------------------------------------------------------------------
// Native JS bridge module (`OverlayTracker`) — single-owner bridge for TSX
// ---------------------------------------------------------------------------

/// Single-owner per-runtime overlay tracker exported to TSX (`src/overlay.ts`) so Rust controls
/// and TSX wrappers share one authoritative open-overlay ledger with zero double-counting.
#[module]
pub struct OverlayTracker;

#[module]
impl OverlayTracker {
    /// Acquires a unique overlay registration token in the current runtime and increments the
    /// active overlay count.
    pub fn acquire(_cx: &mut ModuleCx) -> u64 {
        acquire_token(TokenOwner::Js)
            .map(|(token, _)| token)
            .unwrap_or(0)
    }

    /// Releases a previously acquired overlay registration token in the current runtime.
    ///
    /// Idempotent: releasing the same token twice, releasing an unknown/zero token, or releasing
    /// after unmount is a safe no-op.
    pub fn release(token: u64, _cx: &mut ModuleCx) {
        let _ = release_token(token);
    }

    /// Returns `true` if any overlay (Rust or TSX) is currently open in the current runtime.
    pub fn is_open(_cx: &mut ModuleCx) -> bool {
        current_count_untracked() > 0
    }

    /// Returns the number of currently open overlays (Rust and TSX) in the current runtime.
    pub fn count(_cx: &mut ModuleCx) -> u32 {
        current_count_untracked()
    }

    /// Subscribes a JS callback invoked whenever the active overlay count changes in the current
    /// runtime with `(count, rustCount)`, where `count` is the total open overlays (Rust + TSX)
    /// and `rustCount` is the count of Rust-owned overlays only.
    ///
    /// Returns a subscription identifier that can be passed to [`OverlayTracker::unsubscribe`].
    pub fn subscribe(
        #[args(count, rust_count)] on_change: Callback<(u32, u32)>,
        _cx: &mut ModuleCx,
    ) -> u64 {
        let Some(sig) = try_global::<OverlayCounter>() else {
            return 0;
        };
        let ledger_rc = sig.with_untracked(|counter| Rc::clone(&counter.ledger));
        let (id, total, rust_only) = {
            let mut ledger = ledger_rc.borrow_mut();
            let id = ledger.allocate_listener_id();
            let total = ledger.total_count();
            let rust_only = ledger.rust_count();
            ledger.listeners.push((id, on_change.clone()));
            (id, total, rust_only)
        };
        if total > 0 || rust_only > 0 {
            on_change.post((total, rust_only));
        }
        id
    }

    /// Unsubscribes a listener previously registered with [`OverlayTracker::subscribe`].
    ///
    /// Idempotent: unsubscribing an unknown or already-removed identifier is a safe no-op.
    pub fn unsubscribe(id: u64, _cx: &mut ModuleCx) {
        if id == 0 {
            return;
        }
        let Some(sig) = try_global::<OverlayCounter>() else {
            return;
        };
        let ledger_rc = sig.with_untracked(|counter| Rc::clone(&counter.ledger));
        ledger_rc
            .borrow_mut()
            .listeners
            .retain(|(existing, _)| *existing != id);
    }
}
