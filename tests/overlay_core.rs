//! Headless Rust verification suite for Wave 3B Shared Overlay & Popup Core
//! (`nsh-testing` with `default-features = false`, ZERO QuickJS).
//!
//! Covers single-owner per-runtime `OverlayCounter` / `OverlayGuard` / `track_overlay` /
//! `OverlayTracker`, nested open/close counting, transition deduplication, parent unmount & guard
//! drop cleanup, idempotent release, remount after unmount, per-runtime isolation between two
//! concurrent headless engines, module docs / flat web-split integrity, and single-authority
//! `popup_surface()` / `popup_item()` recipes with real desktop/iOS/Android layout heights.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_design::{
    MOTION_COLOR, MOTION_POPUP, OverlayGuard, OverlayTracker, Recipes, acquire_overlay, button,
    overlay_count, overlay_open, popup_item, popup_item_for, popup_surface, rust_overlay_count,
    track_overlay,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

fn desktop_config<C: Component>() -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(800.0), px(600.0));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = nsh_core::platform::ColorScheme::Light;
    config
}

fn phone_config<C: Component>(os: Os) -> EngineConfig
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.viewport = size(px(375.0), px(812.0));
    config.environment.os = os;
    config.environment.idiom = Idiom::Phone;
    config.environment.color_scheme = nsh_core::platform::ColorScheme::Light;
    config
}

// ---------------------------------------------------------------------------
// 1. Outside-runtime safety & native module metadata
// ---------------------------------------------------------------------------

#[test]
fn outside_runtime_calls_are_safe_noops_and_module_is_documented() {
    assert!(!overlay_open());
    assert_eq!(overlay_count(), 0);

    let guard = acquire_overlay();
    assert!(!guard.is_active());
    assert_eq!(guard.token(), None);
    guard.release();

    track_overlay(|| true);
    assert!(!overlay_open());
    assert_eq!(overlay_count(), 0);

    let mut cx = ModuleCx::default();
    assert_eq!(OverlayTracker::acquire(&mut cx), 0);
    OverlayTracker::release(0, &mut cx);
    OverlayTracker::release(42, &mut cx);
    assert!(!OverlayTracker::is_open(&mut cx));
    assert_eq!(OverlayTracker::count(&mut cx), 0);
    OverlayTracker::unsubscribe(0, &mut cx);

    // Verify OverlayTracker is registered on `nsh-design/native`, every exported method carries
    // `///` docs for zero NSH warnings, and per-component web splitting remains intact.
    let reg = nsh_design::registry();
    let sets = reg.sets();
    assert_eq!(sets.len(), 1);
    assert!(
        sets[0].undocumented().is_empty(),
        "nsh-design/native must have zero undocumented items: {:?}",
        sets[0].undocumented()
    );
    let modules = sets[0].module_specs();
    let tracker = modules
        .iter()
        .find(|m| m.name == "OverlayTracker")
        .expect("OverlayTracker module must be registered on nsh-design/native");
    assert!(
        !tracker.doc.trim().is_empty(),
        "OverlayTracker struct must have doc comments"
    );
    for expected in [
        "acquire",
        "release",
        "isOpen",
        "count",
        "subscribe",
        "unsubscribe",
    ] {
        let func = tracker
            .functions
            .iter()
            .find(|f| f.name == expected)
            .unwrap_or_else(|| panic!("missing OverlayTracker.{expected}"));
        assert!(
            !func.doc.trim().is_empty(),
            "OverlayTracker.{expected} must have doc comments"
        );
    }

    let recipes = modules
        .iter()
        .find(|m| m.name == "Recipes")
        .expect("Recipes module must be registered");
    for expected in ["popupSurface", "popupItem"] {
        let func = recipes
            .functions
            .iter()
            .find(|f| f.name == expected)
            .unwrap_or_else(|| panic!("missing Recipes.{expected}"));
        assert!(
            !func.doc.trim().is_empty(),
            "Recipes.{expected} must have doc comments"
        );
    }

    let split = nsh_design::__nsh_native_module_split()
        .expect("adding OverlayTracker must preserve flat #[native_module] web splitting");
    assert_eq!(split.0, "nsh-design/native");
}

// ---------------------------------------------------------------------------
// 2. Nested open/close counting & transition deduplication
// ---------------------------------------------------------------------------

#[component]
fn NestedOverlayFixture() -> impl IntoElement {
    let open_a = signal(false);
    let open_b = signal(false);
    let tick = signal(0u32);
    let guard_slot: Rc<RefCell<Option<OverlayGuard>>> = Rc::new(RefCell::new(None));
    let guard_for_acquire = Rc::clone(&guard_slot);
    let guard_for_drop = Rc::clone(&guard_slot);

    // Reads `tick` alongside `open_a` so bumping `tick` re-runs the effect without changing the
    // boolean state — verifies repeated `true` / `false` evaluations never double-count.
    track_overlay(move || {
        let _ = tick.get();
        open_a.get()
    });
    track_overlay(move || open_b.get());

    view()
        .app_class("flex-1 gap-2 bg-background p-4")
        .child(text(move || {
            format!("Open:{} Count:{}", overlay_open(), overlay_count())
        }))
        .child(
            view()
                .app_class("flex-row flex-wrap gap-2")
                .child(
                    button()
                        .test_id("toggle-a")
                        .on_press(move |_: &()| open_a.set(!open_a.get_untracked()))
                        .child("A"),
                )
                .child(
                    button()
                        .test_id("toggle-b")
                        .on_press(move |_: &()| open_b.set(!open_b.get_untracked()))
                        .child("B"),
                )
                .child(
                    button()
                        .test_id("bump-tick")
                        .on_press(move |_: &()| tick.set(tick.get_untracked() + 1))
                        .child("Tick"),
                )
                .child(
                    button()
                        .test_id("acquire-guard")
                        .on_press(move |_: &()| {
                            *guard_for_acquire.borrow_mut() = Some(acquire_overlay());
                        })
                        .child("Guard+"),
                )
                .child(
                    button()
                        .test_id("drop-guard")
                        .on_press(move |_: &()| {
                            drop(guard_for_drop.borrow_mut().take());
                        })
                        .child("Guard-"),
                ),
        )
}

#[test]
fn nested_open_close_counting_and_deduplication() {
    let mut app = Headless::start(desktop_config::<NestedOverlayFixture>()).unwrap();
    app.wait_for("text:Open:false Count:0").unwrap();

    // Repeated false evaluations via `tick` stay at 0.
    app.press("id:bump-tick").unwrap();
    app.press("id:bump-tick").unwrap();
    app.wait(Duration::from_millis(30)).unwrap();
    assert!(app.shows("Open:false Count:0"));

    // Open A -> count 1.
    app.press("id:toggle-a").unwrap();
    app.wait_for("text:Open:true Count:1").unwrap();

    // Repeated true evaluations via `tick` MUST NOT double-count.
    app.press("id:bump-tick").unwrap();
    app.press("id:bump-tick").unwrap();
    app.wait(Duration::from_millis(30)).unwrap();
    assert!(app.shows("Open:true Count:1"));

    // Nested B -> count 2, RAII guard -> count 3.
    app.press("id:toggle-b").unwrap();
    app.wait_for("text:Open:true Count:2").unwrap();
    app.press("id:acquire-guard").unwrap();
    app.wait_for("text:Open:true Count:3").unwrap();

    // Close A while B and guard remain open -> stays true (count 2).
    app.press("id:toggle-a").unwrap();
    app.wait_for("text:Open:true Count:2").unwrap();

    // Repeated false evaluations of A MUST NOT decrement B or guard.
    app.press("id:bump-tick").unwrap();
    app.wait(Duration::from_millis(30)).unwrap();
    assert!(app.shows("Open:true Count:2"));

    // Drop RAII guard -> stays true (count 1).
    app.press("id:drop-guard").unwrap();
    app.wait_for("text:Open:true Count:1").unwrap();

    // Close B -> stack hits 0, overlay_open() returns false.
    app.press("id:toggle-b").unwrap();
    app.wait_for("text:Open:false Count:0").unwrap();
}

// ---------------------------------------------------------------------------
// 3. Parent unmount, RAII guard drop cleanup & remount after unmount
// ---------------------------------------------------------------------------

#[component]
fn UnmountAndRemountFixture() -> impl IntoElement {
    let mount_tracked = signal(false);
    let tracked_open = signal(true);
    let mount_guarded = signal(false);

    view()
        .app_class("flex-1 gap-2 bg-background p-4")
        .child(text(move || {
            format!("Open:{} Count:{}", overlay_open(), overlay_count())
        }))
        .child(when(
            move || mount_tracked.get(),
            move || {
                track_overlay(move || tracked_open.get());
                view().test_id("tracked-child").child("Tracked mounted")
            },
        ))
        .child(when(
            move || mount_guarded.get(),
            move || {
                let guard = acquire_overlay();
                cleanup(move || drop(guard));
                view().test_id("guarded-child").child("Guarded mounted")
            },
        ))
        .child(
            view()
                .app_class("flex-row flex-wrap gap-2")
                .child(
                    button()
                        .test_id("toggle-mount-tracked")
                        .on_press(move |_: &()| mount_tracked.set(!mount_tracked.get_untracked()))
                        .child("MountTracked"),
                )
                .child(
                    button()
                        .test_id("toggle-tracked-open")
                        .on_press(move |_: &()| tracked_open.set(!tracked_open.get_untracked()))
                        .child("TrackedOpen"),
                )
                .child(
                    button()
                        .test_id("toggle-mount-guarded")
                        .on_press(move |_: &()| mount_guarded.set(!mount_guarded.get_untracked()))
                        .child("MountGuarded"),
                ),
        )
}

#[test]
fn parent_unmount_guard_drop_and_remount_leave_zero_stale_registrations() {
    let mut app = Headless::start(desktop_config::<UnmountAndRemountFixture>()).unwrap();
    app.wait_for("text:Open:false Count:0").unwrap();

    // Mount tracked overlay while `tracked_open` is already true -> count 1.
    app.press("id:toggle-mount-tracked").unwrap();
    app.wait_for("id:tracked-child").unwrap();
    app.wait_for("text:Open:true Count:1").unwrap();

    // Unmount parent WHILE `tracked_open` is still true -> cleanup releases cleanly to 0.
    app.press("id:toggle-mount-tracked").unwrap();
    app.wait_for("text:Open:false Count:0").unwrap();

    // Remount after unmount -> acquires fresh registration cleanly (count 1).
    app.press("id:toggle-mount-tracked").unwrap();
    app.wait_for("id:tracked-child").unwrap();
    app.wait_for("text:Open:true Count:1").unwrap();

    // Close tracked overlay while mounted -> count 0, then re-open -> count 1.
    app.press("id:toggle-tracked-open").unwrap();
    app.wait_for("text:Open:false Count:0").unwrap();
    app.press("id:toggle-tracked-open").unwrap();
    app.wait_for("text:Open:true Count:1").unwrap();

    // Mount RAII guarded child alongside tracked child -> count 2.
    app.press("id:toggle-mount-guarded").unwrap();
    app.wait_for("id:guarded-child").unwrap();
    app.wait_for("text:Open:true Count:2").unwrap();

    // Unmount guarded child -> OverlayGuard Drop releases cleanly -> count 1.
    app.press("id:toggle-mount-guarded").unwrap();
    app.wait_for("text:Open:true Count:1").unwrap();

    // Remount guarded child -> count 2, then unmount both parents -> count 0.
    app.press("id:toggle-mount-guarded").unwrap();
    app.wait_for("text:Open:true Count:2").unwrap();
    app.press("id:toggle-mount-tracked").unwrap();
    app.wait_for("text:Open:true Count:1").unwrap();
    app.press("id:toggle-mount-guarded").unwrap();
    app.wait_for("text:Open:false Count:0").unwrap();

    // Remount both and drop the entire Headless engine while active — verifies panic-free teardown.
    app.press("id:toggle-mount-tracked").unwrap();
    app.press("id:toggle-mount-guarded").unwrap();
    app.wait_for("text:Open:true Count:2").unwrap();
    drop(app);
}

// ---------------------------------------------------------------------------
// 4. Token-based OverlayTracker ops & idempotent release
// ---------------------------------------------------------------------------

#[component]
fn TokenIdempotencyFixture() -> impl IntoElement {
    let status = signal(String::from("idle"));

    view()
        .app_class("flex-1 gap-2 bg-background p-4")
        .child(text(move || {
            format!(
                "Open:{} Count:{} Status:{}",
                overlay_open(),
                overlay_count(),
                status.get()
            )
        }))
        .child(
            button()
                .test_id("run-token-checks")
                .on_press(move |_: &()| {
                    let mut cx = ModuleCx::default();
                    assert!(!OverlayTracker::is_open(&mut cx));
                    assert_eq!(OverlayTracker::count(&mut cx), 0);

                    // Releasing unknown or zero tokens is a safe no-op.
                    OverlayTracker::release(0, &mut cx);
                    OverlayTracker::release(999_999, &mut cx);
                    assert_eq!(OverlayTracker::count(&mut cx), 0);

                    // Acquire two tokens via OverlayTracker (JS-owned) + one via Rust OverlayGuard.
                    let t1 = OverlayTracker::acquire(&mut cx);
                    let t2 = OverlayTracker::acquire(&mut cx);
                    assert_ne!(t1, 0);
                    assert_ne!(t2, 0);
                    assert_ne!(t1, t2);
                    assert_eq!(rust_overlay_count(), 0);

                    let guard = acquire_overlay();
                    let guard_tok = guard.token().expect("guard inside runtime must have token");
                    assert_ne!(guard_tok, t1);
                    assert_ne!(guard_tok, t2);
                    assert!(OverlayTracker::is_open(&mut cx));
                    assert_eq!(OverlayTracker::count(&mut cx), 3);
                    assert_eq!(rust_overlay_count(), 1);

                    // Rapid JS-owned acquire/release cancellation while Rust guard is open MUST
                    // NEVER drop `rust_overlay_count()` below 1.
                    let canceled = OverlayTracker::acquire(&mut cx);
                    assert_eq!(OverlayTracker::count(&mut cx), 4);
                    assert_eq!(rust_overlay_count(), 1);
                    OverlayTracker::release(canceled, &mut cx);
                    assert_eq!(OverlayTracker::count(&mut cx), 3);
                    assert_eq!(rust_overlay_count(), 1);

                    // Releasing t1 TWICE is idempotent: count drops 3 -> 2 and stays 2.
                    OverlayTracker::release(t1, &mut cx);
                    assert_eq!(OverlayTracker::count(&mut cx), 2);
                    assert_eq!(rust_overlay_count(), 1);
                    OverlayTracker::release(t1, &mut cx);
                    assert_eq!(OverlayTracker::count(&mut cx), 2);
                    assert_eq!(rust_overlay_count(), 1);

                    // Releasing guard's token via OverlayTracker before dropping guard MUST NOT
                    // double-decrement when guard subsequently drops.
                    OverlayTracker::release(guard_tok, &mut cx);
                    assert_eq!(OverlayTracker::count(&mut cx), 1);
                    assert_eq!(rust_overlay_count(), 0);
                    drop(guard);
                    assert_eq!(OverlayTracker::count(&mut cx), 1);

                    // Explicit OverlayGuard::release() is also idempotent.
                    let guard2 = acquire_overlay();
                    assert_eq!(OverlayTracker::count(&mut cx), 2);
                    assert_eq!(rust_overlay_count(), 1);
                    guard2.release();
                    assert_eq!(OverlayTracker::count(&mut cx), 1);
                    assert_eq!(rust_overlay_count(), 0);

                    // Final release brings count back to 0; extra release stays at 0.
                    OverlayTracker::release(t2, &mut cx);
                    assert!(!OverlayTracker::is_open(&mut cx));
                    assert_eq!(OverlayTracker::count(&mut cx), 0);
                    assert_eq!(rust_overlay_count(), 0);
                    OverlayTracker::release(t2, &mut cx);
                    assert_eq!(OverlayTracker::count(&mut cx), 0);

                    status.set("ok".to_owned());
                })
                .child("Run"),
        )
}

#[test]
fn overlay_tracker_tokens_and_idempotent_release() {
    let mut app = Headless::start(desktop_config::<TokenIdempotencyFixture>()).unwrap();
    app.wait_for("text:Open:false Count:0 Status:idle").unwrap();
    app.press("id:run-token-checks").unwrap();
    app.wait_for("text:Open:false Count:0 Status:ok").unwrap();
}

// ---------------------------------------------------------------------------
// 5. Per-runtime isolation between two concurrent headless engines
// ---------------------------------------------------------------------------

#[component]
fn IsolationFixture() -> impl IntoElement {
    let open = signal(false);
    let token_slot = signal(0u64);

    track_overlay(move || open.get());

    view()
        .app_class("flex-1 gap-2 bg-background p-4")
        .child(text(move || {
            format!("Open:{} Count:{}", overlay_open(), overlay_count())
        }))
        .child(
            view()
                .app_class("flex-row gap-2")
                .child(
                    button()
                        .test_id("toggle-open")
                        .on_press(move |_: &()| open.set(!open.get_untracked()))
                        .child("Toggle"),
                )
                .child(
                    button()
                        .test_id("acquire-token")
                        .on_press(move |_: &()| {
                            let mut cx = ModuleCx::default();
                            let tok = OverlayTracker::acquire(&mut cx);
                            token_slot.set(tok);
                        })
                        .child("Tok+"),
                )
                .child(
                    button()
                        .test_id("release-token")
                        .on_press(move |_: &()| {
                            let mut cx = ModuleCx::default();
                            OverlayTracker::release(token_slot.get_untracked(), &mut cx);
                        })
                        .child("Tok-"),
                ),
        )
}

#[test]
fn per_runtime_isolation_between_two_headless_engines() {
    let mut engine_a = Headless::start(desktop_config::<IsolationFixture>()).unwrap();
    let mut engine_b = Headless::start(desktop_config::<IsolationFixture>()).unwrap();

    engine_a.wait_for("text:Open:false Count:0").unwrap();
    engine_b.wait_for("text:Open:false Count:0").unwrap();

    // Opening two overlays in engine A must never affect engine B.
    engine_a.press("id:toggle-open").unwrap();
    engine_a.press("id:acquire-token").unwrap();
    engine_a.wait_for("text:Open:true Count:2").unwrap();
    engine_b.wait(Duration::from_millis(30)).unwrap();
    assert!(engine_b.shows("Open:false Count:0"));

    // Opening one overlay in engine B leaves engine A untouched at 2.
    engine_b.press("id:toggle-open").unwrap();
    engine_b.wait_for("text:Open:true Count:1").unwrap();
    assert!(engine_a.shows("Open:true Count:2"));

    // Closing everything in engine A leaves engine B open at 1.
    engine_a.press("id:toggle-open").unwrap();
    engine_a.press("id:release-token").unwrap();
    engine_a.wait_for("text:Open:false Count:0").unwrap();
    engine_b.wait(Duration::from_millis(30)).unwrap();
    assert!(engine_b.shows("Open:true Count:1"));

    // Closing engine B brings it cleanly to 0.
    engine_b.press("id:toggle-open").unwrap();
    engine_b.wait_for("text:Open:false Count:0").unwrap();
}

// ---------------------------------------------------------------------------
// 6. Shared popup recipes (`popup_surface` & `popup_item`) + phone heights
// ---------------------------------------------------------------------------

#[component]
fn PopupRecipeLayoutFixture() -> impl IntoElement {
    view()
        .app_class("flex-1 bg-background p-4")
        .child(
            view()
                .test_id("popup-surface")
                .app_class(move || Some(SharedString::from(popup_surface())))
                .child(
                    view()
                        .test_id("popup-row")
                        .app_class(move || Some(SharedString::from(popup_item())))
                        .child(text("Action")),
                ),
        )
}

#[test]
fn popup_surface_and_popup_item_recipes_match_and_honor_platform_touch_targets() {
    let surface = popup_surface();
    assert_eq!(surface, Recipes::popup_surface());
    assert!(surface.contains("rounded-md"));
    assert!(surface.contains("border-border"));
    assert!(surface.contains("bg-popover"));
    assert!(surface.contains("shadow-md"));
    assert!(surface.contains(MOTION_POPUP));

    let desktop_item = popup_item_for(true, Os::MacOs);
    assert_eq!(desktop_item, Recipes::popup_item(Some(true), Some("macos".to_owned())));
    assert!(desktop_item.starts_with("min-h-8 "));
    assert!(desktop_item.contains(MOTION_COLOR));

    let ios_item = popup_item_for(false, Os::Ios);
    assert_eq!(ios_item, Recipes::popup_item(Some(false), Some("ios".to_owned())));
    assert!(ios_item.starts_with("min-h-11 "));
    assert!(!ios_item.contains("min-h-8"));

    let android_item = popup_item_for(false, Os::Android);
    assert_eq!(
        android_item,
        Recipes::popup_item(Some(false), Some("android".to_owned()))
    );
    assert!(android_item.starts_with("min-h-12 "));
    assert!(!android_item.contains("min-h-8"));

    // Verify rendered heights in headless layouts across desktop, iOS phone, and Android phone.
    let mut mac = Headless::start(desktop_config::<PopupRecipeLayoutFixture>()).unwrap();
    mac.wait_for("id:popup-row").unwrap();
    let mac_h = mac
        .screen()
        .layout("id:popup-row")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .height
        .0;
    assert!(
        (32.0..44.0).contains(&mac_h),
        "desktop popup row should be compact (min-h-8 = 32 pt, < 44 pt), got {mac_h}"
    );

    let mut ios = Headless::start(phone_config::<PopupRecipeLayoutFixture>(Os::Ios)).unwrap();
    ios.wait_for("id:popup-row").unwrap();
    let ios_h = ios
        .screen()
        .layout("id:popup-row")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .height
        .0;
    assert!(
        ios_h >= 44.0,
        "iOS phone popup row must be at least 44 pt (min-h-11), got {ios_h}"
    );

    let mut android =
        Headless::start(phone_config::<PopupRecipeLayoutFixture>(Os::Android)).unwrap();
    android.wait_for("id:popup-row").unwrap();
    let android_h = android
        .screen()
        .layout("id:popup-row")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .height
        .0;
    assert!(
        android_h >= 48.0,
        "Android phone popup row must be at least 48 dp (min-h-12), got {android_h}"
    );
}
