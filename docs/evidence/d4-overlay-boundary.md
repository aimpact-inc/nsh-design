# D4 (#16) Overlay Boundary & Verification Note

This note documents the Rust-vs-TSX composition boundary established in Issue #16 (`Dialog`, `showAlertDialog`, `Sheet`, `Popover`, `DropdownMenu*`, `ContextMenu*`, `HoverCard`, `Toaster`/`Toast`) and separates automated headless coverage from manual real-device checks.

## 1. Rust Ownership vs Thin TSX Composition Boundary

All modal/popup state machines, focus trapping, Escape ordering, single-owner `overlay_open()`/`overlay_count()` bookkeeping (`nsh_core::prelude::global::<T>()`), `byok-sdk#2516` hidden non-focusable scrim rendering, `UiStrings`, safe-area layout recipes, and imperative `ToastStore` live in Rust (`src/native/{modal,dialog,sheet,popover,menu,hover_card,toast}.rs` + `src/recipes.rs`), registered flat inside `#[native_module("nsh-design/native")]`.

| Overlay Family | Native Rust Modules | Thin TSX Adapter & JSX Composition Retained at Boundary |
|---|---|---|
| `ModalLayer` | `src/native/modal.rs` | `src/modal.tsx` — thin prop bridge to `NativeModalLayer` (zero JS `trackOverlay`; scrim hidden via `accessibility_elements_hidden(true)` & `focusable(false)` in Rust). |
| `Dialog`, `DialogHeader`, `DialogTitle`, `DialogDescription`, `DialogFooter`, `DialogBody`, `showAlertDialog` | `src/native/dialog.rs` | `src/dialog.tsx` — retains `/* @__PURE__ */` `DialogContext` so arbitrary JSX `DialogHeader`/`DialogTitle`/`DialogDescription`/`DialogFooter`/`DialogBody` children compose freely and feed accessible `accessibilityLabel`/`accessibilityDescription` to `NativeDialog`, plus `DialogBody` `renderContent` text styling and `initialFocusRef` callback delegation (`initialFocus="defer"` + `DialogRef.focusClose()` fallback). `showAlertDialog` delegates directly to `nsh/base`'s `AlertDialog.show`. |
| `Sheet`, `SheetHeader`, `SheetTitle`, `SheetDescription`, `SheetContent`, `SheetFooter` | `src/native/sheet.rs` | `src/sheet.tsx` — thin JSX slot composition over `NativeSheet*` with `initialFocusRef` (`SheetRef.focusClose()` fallback) and `onReturnFocus` forwarding. |
| `Popover` | `src/native/popover.rs` | `src/popover.tsx` — mounts `nsh/base`'s native Rust `Popover` directly so `trigger` stays at a single JS slot hop (`nsh-core`'s `slot_target_of` adopts trigger presses and anchor bounds without double slot-holder wrapping), styled from Rust `Recipes.popupSurface()` and registered once with Rust `OverlayTracker`. Pure-Rust consumers use `nsh_design::popover()` / `popover_style()`. |
| `DropdownMenu*`, `ContextMenu*` | `src/native/menu.rs` | `src/dropdown-menu.tsx`, `src/context-menu.tsx` — mount `nsh/base`'s native Rust `Menu`/`ContextMenu` directly for single-hop `trigger` adoption (press, right-click, Shift+F10, held-finger, anchor rect) styled via Rust `Recipes.popupSurface()` + single-owner Rust `OverlayTracker`, while all compound parts (`DropdownMenuItem`, `DropdownMenuCheckboxItem`, `DropdownMenuLabel`, `DropdownMenuSeparator`, `DropdownMenuShortcut`, `DropdownMenuSub`, and `ContextMenu*` aliases) delegate to `nsh-design/native` Rust components. Pure-Rust consumers use `nsh_design::dropdown_menu()` / `context_menu()` / `menu_style()`. |
| `HoverCard` | `src/native/hover_card.rs` | `src/hover-card.tsx` — mounts `nsh/base`'s native Rust `HoverCard` directly for single-hop `trigger` hover/focus adoption with Rust `Recipes.popupSurface()` (passive non-overlay: never increments `overlayOpen()`). Pure-Rust consumers use `nsh_design::hover_card()` / `hover_card_style()`. |
| `Toaster`, `Toast`, `toast(...)` | `src/native/toast.rs` | `src/sonner.tsx` — retains `/* @__PURE__ */` `toast(...)` facade calling per-engine Rust `ToastStore`, normalizes kebab/camel `ToastPosition`, and bridges controlled declarative `toasts[]` + reactive `() => string` titles/descriptions onto `NativeToaster`/`NativeToast`. |

### Boundary Invariants
1. **Single-owner overlay bookkeeping:** `overlay_open()` / `overlay_count()` are owned exclusively by per-engine `nsh_core::prelude::global::<OverlayState>()` in Rust (`src/native/overlay.rs`). `Dialog`, `Sheet`, `ModalLayer`, and `Select` track directly inside Rust (`src/dialog.tsx`, `src/sheet.tsx`, `src/modal.tsx`, `src/select.tsx` call zero JS `trackOverlay`); TSX `Popover`, `DropdownMenu`, and `ContextMenu` mount `nsh/base` directly (which does not track overlays) and call `trackOverlay` -> Rust `OverlayTracker` exactly once (zero double-counting).
2. **NSH 0.9.0 single-hop `trigger` slot adoption (`nsh-core` `slots.rs`):** `nsh-core`'s `slot_target_of` stops at nested `slot_hosts`, so forwarding a JS `trigger={<Button />}` slot through an intermediate Rust component into `nsh_base::{Menu, ContextMenu, Popover, HoverCard}` would leave presses on the outer holder instead of adopting `<Button />`. Mounting `nsh/base`'s native container directly from TSX preserves 100% single-hop trigger adoption while keeping all recipes, menu parts, and pure-Rust builders in `nsh-design`.
3. **Windows UIA backdrop policy (`byok-sdk#2516`):** `ModalLayer` sets `close_on_backdrop_press(false)` on `nsh_base::dialog()` and renders its own pointer-only scrim (`accessibility_elements_hidden(true)`, `focusable(false)`, `scrim` token fallback `bg-black/50`) so screen readers never see an unnamed backdrop button.
4. **Zero mutable process-wide globals:** `ToastStore`, `OverlayTracker`, `ControlDefaults`, and `UiStrings` all live in `nsh_core::prelude::global::<T>()`.
5. **Zero eager top-level side effects:** All TSX contexts/helpers use `/* @__PURE__ */`, keeping non-overlay consumer bundles (`controls.fixture.tsx`, `contrast.fixture.tsx`) completely free of modal/popup/menu/toast imports.

## 2. Automated Headless Verification vs Real-Device Manual Follow-Ups

### Verified Automatically in Headless CI (`nsh-testing` & `nsh test`)
- Rust headless suites (`tests/d4_modals.rs`, `tests/d4_popups_toast.rs`, `tests/d4_nested_overlays.rs`):
  - `byok-sdk#2516` scrim `accessibility.hidden == true`, `focusable == Some(false)`, zero unnamed pressables, `ModalConfig::close_on_backdrop_press == false`.
  - Nested Escape order: `Select` inside `Dialog`, `DropdownMenu` inside `Sheet`, `Dialog` opened from a menu item (menu omits `popup_ending_class` so the opened dialog receives the first Escape), app Escape gating via `overlay_open()`.
  - Focus entry (`initialFocus` / close button), focus restoration (`return_focus` / `onReturnFocus`), non-dismissible dialogs, disappearing triggers, parent unmount/remount leaving `overlay_count() == 0` with zero duplicate callbacks, reduced motion (`ModalAnimation::None`).
  - Layout geometry: `375 pt` phone safe-area insets (`top=47, bottom=34`) for `Dialog`, `Sheet` (all 4 sides), and `Toaster`; `280 pt` narrow panel & `360 pt` desktop `Toaster`; `44 pt` iOS / `48 dp` Android / compact desktop menu rows; close-button `hit_slop` (`6 pt` iOS / `8 dp` Android / `0` desktop).
- TSX gallery suite (`examples/gallery/overlays.test.tsx` + `examples/gallery-rs`):
  - Full TSX overlay parity, `overlayOpen()` rapid blip safety, phone safe-area & touch-row geometry, and release tree-shaking verification.

### Real-Device Manual Follow-Ups (Outside Headless Linux CI)
- **Windows 11 + Narrator / UI Automation (`win2 150%` DPI):** Confirm `Dialog` and `Sheet` backdrop scrim stays absent from the UIA tree (`byok-sdk#2516`) and focus moves into the panel/close button cleanly.
- **macOS (`AppKit` / VoiceOver):** Confirm `showAlertDialog` native sheet presentation, VoiceOver announcement of `DialogTitle`/`DialogDescription`, and menu-to-dialog Escape focus handoff.
- **iOS & Android physical devices / simulators:** Confirm hardware notch/Dynamic Island and home-indicator safe-area insets on `Dialog`, `Sheet` (`right`/`left`/`bottom`/`top`), and `Toaster`, Android hardware Back dismissal order on nested overlays, and `44 pt` / `48 dp` menu touch comfort.
