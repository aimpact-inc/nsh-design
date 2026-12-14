# NSH Design D5 (`#17`) — Optional Cargo Features, Boundary Export Audit & Downstream Compatibility (`0.4.0`)

Reproducible audit and release-readiness evidence report for [Issue #17 (D5)](https://github.com/aimpact-inc/nsh-design/issues/17) and [Issue #11](https://github.com/aimpact-inc/nsh-design/issues/11) on the final post-D0–D5 `nsh-design 0.4.0` tree (built on `main` `6c11dfe` with D1 `#21`, D2 `#26`, D3 `#28` @ `e92418b`, and D4 `#29` @ `6c11dfe` merged), covering:

1. Optional Cargo feature gates (`fonts`, `icons`) and unused generated TypeScript cleanup.
2. Complete public export ownership and boundary audit across all six `nsh.json` entrypoints (including `docs/evidence/d3-layout-boundary.md`, `docs/evidence/d4-overlay-boundary.md`, and strict `nsh-design/liquid` WGSL `Shader` isolation).
3. `cargo tree` dependency/feature hygiene, CI feature-matrix guards, and final post-D4+D5 `wasm32-unknown-unknown` & unpacked `0.4.0` `.crate` consumer size deltas vs [`docs/evidence/d0-baseline-0.3.2.md`](./d0-baseline-0.3.2.md).
4. Downstream verification for `aimpact-inc/gen-ui` (`gen-ui-nsh`) and `aimpact-inc/nsh-dev-ui` (including `examples/gallery/d5-consumers.{fixture,test}.tsx`).
5. `0.4.0` upgrade, OTA, lockfile, and `0.3.2` rollback procedures (verified end-to-end against `d764f8d` and the unpacked `0.4.0` `.crate`).

---

## 1. Executive Summary

| Gate / Audit Area | Result | Evidence |
| --- | :---: | --- |
| Optional Cargo features (`default = ["fonts", "icons"]`, `fonts = []`, `icons = []`) | **PASS** | Gated cleanly inside `src/generated/mod.rs`, `src/assets.rs`, and `src/runtime.rs` with **zero `#[cfg]` churn** in D1–D4 control modules; guarded permanently in `.github/workflows/ci.yml` |
| 4-combo Rust matrix (`--no-default-features`, `+fonts`, `+icons`, `default`) | **PASS** | All 4 pass `cargo clippy --all-targets -- -D warnings`, `cargo test --test d5_features` (4/4 each, covering D1–D4 typed `.apply(...)` recipes), and `cargo check --target wasm32-unknown-unknown` |
| Full Rust test suite (default features) | **PASS** | `cargo test`: **97 passed, 0 failed** across all 12 integration suites (`d0_fixtures` 6, `d1_controls` 10, `d2_choices` 9, `d2_display` 6, `d2_fields` 10, `d3_layout_controls` 12, `d3_select_tabs` 7, `d4_modals` 10, `d4_nested_overlays` 4, `d4_popups_toast` 13, `d5_features` 4, `overlay_core` 6) + `examples/gallery-rs` (1/1 + `wasm32`) |
| Full TSX gallery & consumer suite (`examples/gallery`) | **PASS** | `nsh check`, `nsh test` (**66 passed, 0 failed**, including `d3-controls.test.tsx`, `d4-toasts.test.tsx`, `d5-consumers.test.tsx`, and all 14 `overlays.test.tsx` tests), `nsh build`, and clean `examples/gallery/nsh.lock` |
| Unused generated artifact cleanup | **PASS** | Removed unused `src/generated/fonts.ts` (`-118,501 B`) and trimmed `src/generated/lucide.ts` to type-only `IconName` (`-29,603 B`, `32,835 B → 3,232 B`); `(cd tools && node generate.mjs --check)` exits `0` |
| Linked `wasm32-unknown-unknown --release` `.wasm` delta (`default` → `--no-default-features`) | **-213,940 B raw (-36.86%) / -123,041 B gz (-49.40%)** | `580,386 B → 366,446 B` raw (`249,094 B → 126,053 B` gzip) on final post-D4+D5 crate; verified `wOF2=0` and `lucide-static=0` when disabled |
| `nsh-design` `wasm32-unknown-unknown --release` `.rlib` delta (`default` → `--no-default-features`) | **-752,686 B raw (-4.33%) / -395,425 B gz (-9.39%)** | `17,384,984 B → 16,632,298 B` raw (`4,209,238 B → 3,813,813 B` gzip) |
| Unpacked `0.4.0` `.crate` (`133` files, `417,294 B` compressed) TSX JS reduction vs `0.3.2` | **-80.7% gallery / -92.7% minimal / -98.0% text-only** | Gallery `App.tsx`: `200,063 B → 38,528 B` JS (`217,883 B → 49,194 B` `.nshc`); minimal root: `42,947 B → 3,155 B` JS; text-only: `120,167 B → 2,384 B` JS; `0.3.2 → 0.4.0 → 0.3.2` upgrade & rollback verified |
| `nsh-base` feature hygiene & forbidden crates | **PASS** | `cargo tree -e features -i nsh-base` confirms **zero features** under both default and `--no-default-features`; **0 matches** for `quickjs`, `nsh-js`, `naga`, `wgpu`, `shader`, `resvg`, `ropey`, `syntect`, `vte`, `imara-diff` on host and `wasm32` |
| Opt-in `Shader` / `nsh-design/liquid` boundary | **PASS** | `Shader` and `shadersAvailable` appear **exclusively** in `src/liquid.tsx`; `src/button.tsx` reads the lens via `src/refraction.ts`; `controls`, `contrast`, `minimal`, `text-only`, `default-controls`, `helper-only`, and `d5-consumers` release bundles contain **0** shader/WOFF2/Lucide-SVG leaks |
| Per-engine isolation (zero mutable process globals) | **PASS** | Zero `static mut` / `thread_local!` / `OnceLock` / `LazyLock` / `OnceCell` / `Mutex` / `RwLock` / `Atomic*` in `src/`; verified across two independent `Headless` engines in `tests/d5_features.rs` |
| Downstream `gen-ui` (`gen-ui-nsh v0.2.0` @ `473807b`) & `nsh-dev-ui` contract | **PASS** | Standalone `gen-ui-nsh` compiles on host & `wasm32` with zero `nsh-design` dep; combined `gen-ui-nsh` + unpacked `nsh-design 0.4.0` (`default-features = false`) passes host & `wasm32` with zero `nsh-base` features; `d5-consumers.test.tsx` confirms `fontRegistrationCount === 1`, `cachedIconCount === 2`, and live theme switch/reset preservation |

---

## 2. Optional Cargo Features & Unused Generated Artifact Cleanup

### 2.1 Feature Gate Design (`Cargo.toml`, `src/generated/mod.rs`, `src/assets.rs`, `src/runtime.rs`)

```toml
[features]
default = ["fonts", "icons"]
fonts = []
icons = []
```

All conditional compilation is strictly localized to the asset and runtime boundary so no control module (`src/native/*`) requires `#[cfg]` branches:

- **`fonts` feature disabled (`--no-default-features` or `--no-default-features --features icons`):**
  - `src/generated/mod.rs` omits `pub mod fonts;` (neither `inter-latin-wght-normal.woff2` (`48,368 B`), `jetbrains-mono-latin-wght-normal.woff2` (`40,404 B`), nor their `include_str!` SIL OFL license strings (`9,001 B`) are compiled or embedded).
  - `assets::FONTS` is `&[]`; `font_by_id` and `font_by_family` return `None`.
  - `runtime::ensure_fonts()` is a clean no-op, `runtime::load_fonts().await` returns `Ok(Vec::new())`, and `runtime::font_registration_count()` returns `0`.
  - `DesignRuntime::{ensure_fonts, load_fonts, font_registration_count}` preserve their exact JS bridge signatures without compilation errors.
- **`icons` feature disabled (`--no-default-features` or `--no-default-features --features fonts`):**
  - `src/generated/mod.rs` omits `pub mod icons;` (none of the 197 Lucide SVG paths in `src/generated/icons.rs` (`36,148 B`) or `LICENSE-Lucide.txt` (`3,208 B`) are compiled or embedded).
  - `assets::ICON_CATALOG` exposes empty strings and `count: 0`; `icon_names()` returns `std::iter::empty()`; `icon_body`, `icon_svg`, and `icon_svg_current_color` return `None`.
  - `runtime::cached_icon_src` returns `ImageSrc::from("")` without allocating a per-runtime `HashMap`, and `runtime::cached_icon_count()` returns `0`.
  - `native::Icon` continues to compile cleanly without `#[cfg]` guards by calling `cached_icon_src`.

### 2.2 Unused Generated Artifact Cleanup (`tools/generate.mjs`)

Auditing all files under `src/generated/` against `src/` and `examples/` showed two legacy TSX-era payloads that became redundant once Rust took over asset ownership in D1:

| Generated File | Before D5 (`0.3.2` / `caafa2b`) | After D5 (`0.4.0`) | Delta | Rationale |
| --- | ---: | ---: | ---: | --- |
| `src/generated/fonts.ts` | `118,501 B` (`115.7 KiB`) | *(deleted)* | **`-118,501 B`** | Unused anywhere in `src/` or `examples/`; Rust embeds raw `.woff2` bytes (`88,772 B`) in `src/generated/fonts.rs` under `#[cfg(feature = "fonts")]`. `tools/generate.mjs` enforces `ensureRemoved(dest + "/fonts.ts")` in `--check` mode. |
| `src/generated/lucide.ts` | `32,835 B` (`32.1 KiB`) | `3,232 B` (`3.2 KiB`) | **`-29,603 B`** | Previously exported runtime `shapes` SVG bodies (`iconViewBox`, `iconStrokeWidth`, 197 SVG strings), but `src/icon.tsx` only needed `IconName` as a TypeScript type. Now emits a pure type-only `export type IconName = ...;` union (100% erased at bundle time). |
| **Combined `src/generated/` TS cleanup** | `151,336 B` | `3,232 B` | **`-148,104 B` (`-144.6 KiB`)** | Keeps `src/generated/fonts/*.woff2`, `src/generated/fonts.rs`, `src/generated/icons.rs`, `src/generated/design.{rs,ts}`, and all 3 `LICENSE-*.txt` files intact for offline builds. |

- Verified `(cd tools && node generate.mjs --check)` exits `0` with zero drift.
- Final `cargo package --offline` packs **`133` files / `1,630,175 B` (`1.6 MiB`) unpacked / `417,294 B` (`407.5 KiB`) `.crate` compressed** (containing all D0–D5 Rust modules, thin TSX adapters, `data/`, `fixtures/`, and `tests/`, while eliminating `144.6 KiB` of dead generated TypeScript).

---

## 3. Complete Public Export Ownership & Boundary Audit (All 6 `nsh.json` Entrypoints)

Every public entrypoint in `nsh.json` and every re-exported module in `src/index.ts` is finalized on `0.4.0` (with D1 `#21`, D2 `#26`, D3 `#28`, D4 `#29`, and D5 `#17` all landed). Detailed pure-layout and overlay boundary notes live in [`docs/evidence/d3-layout-boundary.md`](./d3-layout-boundary.md) and [`docs/evidence/d4-overlay-boundary.md`](./d4-overlay-boundary.md).

### 3.1 Entrypoint Overview (`nsh.json`)

| Specifier | Entry File | Native Rust Backing | TSX Boundary Role | Pulls WOFF2 (`fonts`)? | Pulls Lucide (`icons`)? | Pulls `Shader` (`naga`/`wgpu`)? |
| --- | --- | --- | --- | :---: | :---: | :---: |
| `nsh-design` | `./src/index.ts` | Flat `#[native_module("nsh-design/native")]` components, `Recipes`, `DesignRuntime`, `OverlayTracker`, `ToastStore` | Thin JSX wrappers, `/* @__PURE__ */` context providers, pure-layout JSX composites, TS helpers | Only via Rust `fonts` feature | Only via Rust `icons` feature | **Never** |
| `nsh-design/icons` | `./src/icon.tsx` | `NativeIcon` + `DesignRuntime.iconNames()` | Thin `Icon` wrapper reading `Foreground()` + type-only `IconName` | **No** | Rust `icons` feature (type-only in TS) | **Never** |
| `nsh-design/typography` | `./src/typography.tsx` | `NativeText`, `NativeTypographyInput`, `DesignRuntime.{loadFonts,ensureFonts}` | Thin `Text` & unstyled `Input` wrappers + reactive `fonts.{sans,mono}` getters | Rust `fonts` feature | **No** | **Never** |
| `nsh-design/themes` | `./src/themes.ts` | `Recipes.{glassMaterial,floatingSurface}` + shared `data/design.json` | `designTheme`, `mergeTokens`, `colorToken`, `glassTokens`, `glassMaterial` (Rust mirrors in `themes`/`tokens`/`material`) | **No** | **No** | **Never** |
| `nsh-design/motion` | `./src/motion.ts` | Constants mirrored as `MOTION_*` in `src/recipes.rs` | Single-language TSX `motion` class map & `dialogAnimation()` (`reduceMotion()`) | **No** | **No** | **Never** |
| `nsh-design/liquid` | `./src/liquid.tsx` | *(none — intentionally opt-in TSX-only)* | `liquidGlassTokens`, `canRefract`, WGSL `<Shader>` `<Lens />` installed via `src/refraction.ts` | **No** | **No** | **Yes (explicit opt-in only)** |

### 3.2 Symbol-Level Ownership Table Across All 6 Entrypoints

#### Entry 1: `nsh-design` (`./src/index.ts`, 42 re-exported modules)

| Module | Exported Runtime & Type Symbols | Ownership Category | Rust Counterpart (`nsh_design::*`) | Notes / Boundary Invariants |
| --- | --- | --- | --- | --- |
| `alert.tsx` | `Alert`, `AlertTitle`, `AlertDescription`, `AlertVariant`, `AlertProps` | **Native Rust + thin TSX** (D2) | `alert`, `alert_title`, `alert_description`, `alert_style`, `AlertStyle` | Thin TSX forwards props/children to native D2 atoms |
| `avatar.tsx` | `Avatar`, `AvatarSize`, `AvatarProps` | **Native Rust + thin TSX** (D2) | `avatar`, `avatar_style`, `AvatarStyle`, `AvatarStatus` | Image load status + initials fallback owned in Rust |
| `badge.tsx` | `Badge`, `StatusIcon`, `BadgeVariant`, `BadgeProps`, `StatusTone`, `StatusIconProps` | **Native Rust + thin TSX** (D1) | `badge`, `status_icon`, `badge_style`, `BadgeStyle` | TSX supplies `Foreground.Provider` + `renderContent` |
| `button.tsx` | `Button`, `buttonVariants`, `buttonText`, `ButtonVariant`, `ButtonSize`, `ButtonProps` | **Native Rust + thin TSX** (D1) | `button`, `button_style`, `button_variants`, `button_text`, `Recipes::button_*` | TSX attaches optional floating `<Lens />` via `src/refraction.ts` slot without importing `Shader`; `Foreground.Provider` + `renderContent` kept at JSX boundary |
| `card.tsx` | `Card`, `CardHeader`, `CardTitle`, `CardDescription`, `CardAction`, `CardContent`, `CardFooter`, `cardVariants`, `CardSize`, `CardVariant`, `CardProps` | **Native Rust + thin TSX** (D1) | `card`, `card_*`, `card_style`, `card_variants`, `CardSizeCtx`, `Recipes::card_variants` | TSX mirrors `CardSizeContext` for arbitrary JSX children |
| `checkbox.tsx` | `Checkbox`, `CheckboxProps` | **Native Rust + thin TSX** (D2) | `checkbox`, `checkbox_style`, `CheckboxStyle` | Single-delivery change, phone touch row, hitSlop in Rust |
| `collapsible.tsx` | `Collapsible`, `CollapsibleTrigger`, `CollapsibleProps`, `CollapsibleTriggerProps` | **Native Rust + thin TSX** (D3) | `collapsible`, `collapsible_trigger`, `collapsible_trigger_style` | Trigger slot wrapped in `view()` in Rust for NSH 0.9.0 JS slot routing; reduced-motion immediate reveal |
| `context-menu.tsx` | `ContextMenu`, `ContextMenuItem`, `ContextMenuCheckboxItem`, `ContextMenuLabel`, `ContextMenuSeparator`, `ContextMenuShortcut`, `ContextMenuSub`, `ContextMenuProps` | **Native Rust parts + single-hop TSX container** (D4) | `context_menu`, `context_menu_*`, `menu_style` | See [`d4-overlay-boundary.md`](./d4-overlay-boundary.md): TSX mounts `nsh/base` `ContextMenu` directly for single-hop `trigger` adoption over Rust `Recipes.popupSurface()` + single-owner `OverlayTracker`; all item/sub parts run in `nsh-design/native` |
| `controls.ts` | `setControlDefaults`, `ControlDefaults` | **Hybrid sync bridge** (D0/D1) | `set_control_defaults`, `control_defaults`, `DesignRuntime::set_control_defaults` | Updates both TSX signal and Rust `global::<ControlDefaults>()` in op order |
| `dialog.tsx` | `Dialog`, `DialogHeader`, `DialogTitle`, `DialogDescription`, `DialogFooter`, `DialogBody`, `showAlertDialog`, `DialogProps`, `AlertDialogOptions` | **Native Rust + thin TSX** (D4) | `dialog`, `dialog_*`, `dialog_style`, `modal_layer`, `alert_dialog`, `show_alert_dialog` | See [`d4-overlay-boundary.md`](./d4-overlay-boundary.md): `/* @__PURE__ */` `DialogContext` bridges JSX title/description to `NativeDialog`; `byok-sdk#2516` hidden non-focusable scrim & single-owner `track_overlay` in Rust |
| `dropdown-menu.tsx` | `DropdownMenu`, `DropdownMenuItem`, `DropdownMenuCheckboxItem`, `DropdownMenuLabel`, `DropdownMenuSeparator`, `DropdownMenuShortcut`, `DropdownMenuSub`, `DropdownMenuProps`, `DropdownMenuItemProps`, `DropdownMenuCheckboxItemProps`, `DropdownMenuSubProps` | **Native Rust parts + single-hop TSX container** (D4) | `dropdown_menu`, `dropdown_menu_*`, `menu_style`, `MenuStyle` | See [`d4-overlay-boundary.md`](./d4-overlay-boundary.md): single-hop `BaseMenu` trigger adoption over Rust `Recipes.popupSurface()` + single-owner `OverlayTracker`, omitting `popupEndingClass` so opened dialogs take first Escape; the two item rows mount `nsh/base`'s `MenuItem` around Rust content, so `onSelect` runs before the menu closes; the other 4 parts run in `nsh-design/native` |
| `empty.tsx` | `Empty`, `EmptyHeader`, `EmptyMedia`, `EmptyTitle`, `EmptyDescription`, `EmptyContent` | **Pure-layout TSX over Rust recipes** (D3) | `Recipes::{empty_box, empty_media_box}`, `empty_box`, `empty_media_box` | See [`d3-layout-boundary.md`](./d3-layout-boundary.md): thin layout composite over shared Rust recipes |
| `field.tsx` | `FieldSet`, `FieldLegend`, `FieldGroup`, `Field`, `FieldContent`, `FieldLabel`, `FieldDescription`, `FieldError`, `FieldProps` | **Native Rust + thin TSX** (D2) | `field_set`, `field_legend`, `field_group`, `field`, `field_*`, `FieldOrientation` | Thin TSX forwards JSX slots to native Rust components |
| `hover-card.tsx` | `HoverCard`, `HoverCardProps` | **Native Rust builder + single-hop TSX container** (D4) | `hover_card`, `hover_card_style`, `HoverCardStyle` | Passive preview (never increments `overlayOpen()`); single-hop `BaseHoverCard` trigger adoption in TSX over Rust `Recipes.popupSurface()` |
| `icon.tsx` | `Icon`, `iconNames`, `IconName`, `IconProps` | **Native Rust + thin TSX** (D1/D5) | `icon`, `icon_names`, `cached_icon_src`, `DesignRuntime::{icon_names, cached_icon_count}` | TSX `Icon` reads `Foreground()`; `IconName` is type-only from `src/generated/lucide.ts` |
| `icon-button.tsx` | `IconButton`, `IconButtonProps` | **Native Rust + thin TSX** (D1/D3) | `icon_button`, `IconButton`, `icon_button_box` | Preserves full `nsh-dev-ui` prop parity (`44 pt` / `36 pt` compact, tooltip/shortcut, `active`/`expanded`) |
| `input.tsx` | `Input`, `fieldFrame`, `fieldText`, `KeyboardProps`, `InputProps` | **Native Rust + thin TSX** (D2) | `input`, `input_style`, `field_frame`, `field_text`, `Recipes::field_*` | Styled root `Input`; distinct contract from `nsh-design/typography` `Input` |
| `input-group.tsx` | `InputGroup`, `InputGroupTextarea`, `InputGroupInput`, `InputGroupAddon`, `InputGroupButton`, `InputGroupProps`, `InputGroupAddonProps` | **Native Rust + thin TSX** (D2) | `input_group`, `input_group_*`, `InputGroupAddonAlign` | Thin TSX wrapper over native Rust group primitives |
| `item.tsx` | `Item`, `ItemMedia`, `ItemContent`, `ItemTitle`, `ItemDescription`, `ItemActions`, `ItemGroup`, `ItemSeparator`, `ItemHeader`, `ItemVariant`, `ItemSize`, `ItemProps` | **Pure-layout TSX over Rust recipes + Separator** (D3) | `Recipes::{item_box, item_media_box}`, `item_box`, `item_media_box`, `separator` | See [`d3-layout-boundary.md`](./d3-layout-boundary.md): zero duplicate recipe strings |
| `kbd.tsx` | `Kbd`, `KbdProps` | **Native Rust + thin TSX** (D2) | `kbd`, `kbd_style`, `KbdStyle` | Font-aware keyboard keycap atom in Rust |
| `label.tsx` | `Label`, `LabelProps` | **Native Rust + thin TSX** (D2) | `label`, `label_box`, `LABEL_TEXT_CLASS` | Thin TSX forwarding label & required indicator |
| `motion.ts` | `motion`, `dialogAnimation` | **Single-language TSX helper** | Mirrored constants `MOTION_*` and `dialog_animation` in `src/recipes.rs` | Re-exported at root and `nsh-design/motion`; reads `reduceMotion()` |
| `overlay.ts` | `overlayOpen`, `trackOverlay` | **Hybrid sync bridge** (D2/D4) | `overlay_open`, `overlay_count`, `track_overlay`, `OverlayTracker` | Single-owner per-runtime `OverlayCounter` in Rust `global::<T>()`; zero eager top-level side effects |
| `popover.tsx` | `Popover`, `PopoverProps` | **Native Rust builder + single-hop TSX container** (D4) | `popover`, `popover_style`, `PopoverStyle` | Single-hop `BasePopover` trigger adoption over Rust `Recipes.popupSurface()` + single-owner `OverlayTracker` |
| `popup.ts` | `popupSurface`, `popupItem` | **Rust-backed TSX constants** (D2) | `popup_surface`, `popup_item`, `Recipes::popup_*` | Lazy `/* @__PURE__ */` IIFEs calling `Recipes` for tree-shake cleanliness |
| `progress.tsx` | `Progress`, `ProgressSegments`, `Meter`, `ProgressSize`, `ProgressTone`, `ProgressProps`, `ProgressSegment`, `ProgressSegmentsProps`, `MeterProps` | **Native Rust + thin TSX** (D2) | `progress`, `progress_segments`, `meter`, `progress_style`, `meter_style` | Preserves `nsh-dev-ui` `Meter` re-export contract & `[0, 100]` clamping |
| `radio-group.tsx` | `RadioGroup`, `RadioGroupItem`, `RadioGroupProps`, `RadioGroupItemProps` | **Native Rust + thin TSX** (D2) | `radio_group`, `radio_group_item`, `radio_group_style`, `radio_item_style` | Native roving keyboard focus & `radioIndicator` defaults |
| `resizable.tsx` | `ResizablePanelGroup`, `ResizablePanel`, `ResizableHandle`, `ResizablePanelGroupProps`, `ResizablePanelProps`, `ResizableHandleProps` | **Native Rust + thin TSX** (D3) | `resizable_panel_group`, `resizable_panel`, `resizable_handle`, `resizable_style` | Pointer drag, keyboard steps, zero-sized visible panels, and hidden-panel explicit handle remapping/suppression in Rust |
| `scroll-area.tsx` | `ScrollArea`, `scrollbarTheme`, `ScrollAreaProps` | **Native Rust + thin TSX** (D3) | `scroll_area`, `scrollbar_theme`, `scroll_area_style` | Preserves exact `scrollbarTheme` export and contract |
| `select.tsx` | `Select`, `SelectProps`, `SelectOption`, `SelectGroup`, `SelectEntry` | **Native Rust + thin TSX** (D3) | `select`, `select_style`, `SelectStyle`, `SelectItem`, `SelectValue` | Single-owner `track_overlay`, combobox `testID`, duplicate-title group qualification, `44 pt` iOS / `48 dp` Android rows |
| `separator.tsx` | `Separator`, `SeparatorProps` | **Native Rust + thin TSX** (D3) | `separator`, `separator_style`, `SeparatorOrientation` | Horizontal/vertical 1 pt hairline, decorative by default |
| `sheet.tsx` | `Sheet`, `SheetHeader`, `SheetTitle`, `SheetDescription`, `SheetContent`, `SheetFooter`, `SheetProps` | **Native Rust + thin TSX** (D4) | `sheet`, `sheet_*`, `sheet_style`, `SheetSide`, `modal_layer` | Built on `ModalLayer` (`byok-sdk#2516` hidden scrim), `375 pt` phone safe-area insets on all 4 sides |
| `sidebar.tsx` | `Sidebar`, `SidebarHeader`, `SidebarContent`, `SidebarFooter`, `SidebarSeparator`, `SidebarGroup`, `SidebarGroupLabel`, `SidebarMenu`, `SidebarMenuButton`, `SidebarMenuBadge`, `SidebarMenuButtonProps` | **Pure-layout TSX over Rust recipes + Icon/ScrollArea/Separator** (D3) | `Recipes::{sidebar_menu_button_box, sidebar_menu_button_text}`, `icon`, `scroll_area`, `separator` | See [`d3-layout-boundary.md`](./d3-layout-boundary.md): composes migrated primitives & `Foreground.Provider` |
| `skeleton.tsx` | `Skeleton`, `SkeletonProps` | **Native Rust + thin TSX** (D2) | `skeleton`, `skeleton_style`, `SkeletonStyle` | Reduced-motion aware, hidden from accessibility tree |
| `sonner.tsx` | `Toast`, `Toaster`, `toast`, `ToastType`, `ToastAction`, `ToastData`, `ToastOptions`, `ToastNotify`, `ToastPosition`, `ToastFn`, `ToasterProps` | **Native Rust + per-engine ToastStore + thin TSX** (D4) | `toast`, `toaster`, `ToastStore`, `toast_show`, `toast_*`, `toast_style` | Non-overlapping `js-toast-*` vs Rust `toast-*` ID namespaces; live reactive `() => string` copy & `dismissLabel` updates via `ToastStore.updateCopy`; never increments `overlayOpen()` |
| `spinner.tsx` | `Spinner`, `SpinnerProps` | **Native Rust + thin TSX** (D1) | `spinner`, `Spinner` | Uses native `Icon` (`loader-circle`) + `UiStrings.loading` |
| `switch.tsx` | `Switch`, `SwitchSize`, `SwitchProps` | **Native Rust + thin TSX** (D2) | `switch`, `switch_style`, `SwitchStyle`, `SwitchSize` | Preserves `nsh-dev-ui` `Switch` re-export (`32×18` / `44×24`, `hitSlop=8` for `lg`) |
| `tabs.tsx` | `Tabs`, `TabsList`, `TabsTrigger`, `TabsContent`, `TabsProps`, `TabsListProps`, `TabsTriggerProps`, `TabsContentProps` | **Native Rust + thin TSX** (D3) | `tabs`, `tabs_list`, `tabs_trigger`, `tabs_content`, `tabs_style`, `tab_style` | `/* @__PURE__ */` `TabsContext`/`ListVariant`, `Foreground`, `default`/`line`/`chips` variants |
| `textarea.tsx` | `Textarea`, `TextareaBase`, `TextareaProps` | **Native Rust + thin TSX** (D2) | `textarea`, `textarea_base`, `textarea_style`, `TextareaStyle` | IME composition, multiline keyboard props, and font awareness in Rust |
| `toggle.tsx` | `Toggle`, `ToggleGroup`, `ToggleProps`, `ToggleGroupProps`, `ToggleVariant`, `ToggleSize` | **Native Rust + thin TSX** (D3) | `toggle`, `toggle_group`, `toggle_style`, `toggle_group_style` | Controlled/uncontrolled, single/multiple modes, roving keyboard focus |
| `tooltip.tsx` | `Tooltip`, `TooltipProps` | **Native Rust + thin TSX** (D3) | `tooltip`, `tooltip_bubble`, `tooltip_style` | Non-overlay hover + focus bubble without extra tab stop; reduced-motion immediate hide |
| `utils.tsx` | `cn`, `focusRing`, `focusWithinRing`, `Foreground`, `UiStrings`, `setUiStrings`, `uiStrings`, `renderContent` | **TSX boundary helpers + sync bridge** | `cn`, `FOCUS_RING`, `FOCUS_WITHIN_RING`, `ForegroundCtx`, `UiStrings`, `set_ui_strings`, `ui_strings`, `DesignRuntime::set_ui_strings` | `cn`/`focusRing`/`focusWithinRing`/`renderContent` stay TSX helpers; `Foreground` is TSX `context`; `setUiStrings` syncs `close`/`loading`/`select` to Rust `DesignRuntime` while keeping JS `dismiss(title)` closure locally |

*(Internal module `src/modal.tsx` delegates directly to native Rust `ModalLayer` and is intentionally kept internal, matching `0.3.2`.)*

#### Entries 2–6: Subpath Exports

| Subpath | Exported Symbols | Ownership | Audit Verification |
| --- | --- | --- | --- |
| `nsh-design/icons` (`src/icon.tsx`) | `Icon`, `iconNames`, `type IconName`, `interface IconProps` | Native Rust `Icon` + `DesignRuntime.{iconNames, cachedIconCount}` + thin TSX wrapper | `src/generated/lucide.ts` is type-only (`export type IconName`); zero SVG strings ship in TSX bundles. |
| `nsh-design/typography` (`src/typography.tsx`) | `Text`, `Input`, `fonts`, `loadFonts`, `ensureFonts` | Native Rust `Text` & `TypographyInput` + `DesignRuntime.{loadFonts, ensureFonts, fontRegistrationCount}` + thin TSX wrapper | `Input` stays unstyled & font-aware (distinct from root `Input`). `src/generated/fonts.ts` removed; raw WOFF2 is owned solely by Rust `#[cfg(feature = "fonts")]`. |
| `nsh-design/themes` (`src/themes.ts`) | `designTheme`, `mergeTokens`, `colorToken`, `glassTokens`, `glassMaterial`, `type DesignStyle`, `type DesignTokens` | Dual-language from single `data/design.json` + Rust `Recipes.glassMaterial` | Zero `Shader`/liquid keys in `glassTokens`; `mergeTokens` preserves exact left-to-right semantics across light/dark, finance direction colors, and custom host tokens (`ai-narrative*`). |
| `nsh-design/motion` (`src/motion.ts`) | `motion` (`color`, `press`, `thumb`, `popup`, `popupHidden`), `dialogAnimation()` | Single-language TSX helper (constants mirrored in Rust `src/recipes.rs`) | Pure string constants + `reduceMotion()` check; zero asset or shader imports. |
| `nsh-design/liquid` (`src/liquid.tsx`) | `liquidGlassTokens`, `canRefract` (+ side effect `installRefraction(...)`) | Explicit opt-in TSX-only module | **Only** file in `src/` referencing `Shader` or `shadersAvailable` from `"nsh"`. Excluded from `src/index.ts`, `nsh-design/themes`, and default Rust crate builds. |

### 3.3 Boundary Audit Conclusions (`liquid`, `motion`, `utils`)

1. **100% `Shader` / `naga` / `wgpu` exclusion from default builds:**
   - Static audit (`rg -n "Shader|liquid" src/`) confirms `Shader` and `shadersAvailable` are imported **only** in `src/liquid.tsx`.
   - `src/button.tsx` communicates with the floating lens exclusively through `src/refraction.ts` (`refraction()` reading a `signal<Refraction | undefined>(undefined)`), never importing `src/liquid.tsx`.
   - On the Rust side, `Cargo.toml` depends on `nsh-core = "0.9"` (no `shader` feature) and `nsh-base = { version = "0.9", default-features = false }`, and `glass_tokens()` contains zero liquid lens keys (`glass-depth`, `glass-index`, `glass-rim`, `glass-sheen`).
2. **Boundary helper parity (`motion`, `cn`, `focusRing`, `focusWithinRing`, `Foreground`, `setUiStrings`/`uiStrings`):**
   - `cn`, `focusRing`, `focusWithinRing`, `motion`, and `dialogAnimation` have zero side effects and zero asset/shader dependencies; Rust mirrors `cn`, `FOCUS_RING`, `FOCUS_WITHIN_RING`, and `MOTION_*` in `src/recipes.rs`.
   - `Foreground` stays a TSX `context<() => string>` because NSH 0.9 `context()` does not cross the JS/Rust boundary, while Rust uses `ForegroundCtx` + SVG `currentColor` inheritance.
   - `setUiStrings` lazily registers one reactive `effect` syncing `close`, `loading`, and `select` into `DesignRuntime.setUiStrings(...)` in op order while keeping the JS `dismiss(title)` callback per-runtime in TSX.

---

## 4. `cargo tree` Feature Graph, Final Post-D4+D5 `wasm32` Deltas & Unpacked `0.4.0` Consumer Measurements

### 4.1 Dependency & Feature Hygiene (`cargo tree`)

Verified on the final post-D4+D5 `0.4.0` tree (and permanently enforced in `.github/workflows/ci.yml` for both default features and `--no-default-features`):

```text
$ cargo tree -e features -i nsh-base
nsh-base v0.9.0
└── nsh-design v0.4.0 (<workspace>/nsh-design)
    ├── nsh-design feature "default" (command-line)
    ├── nsh-design feature "fonts"
    │   └── nsh-design feature "default" (command-line)
    └── nsh-design feature "icons"
        └── nsh-design feature "default" (command-line)
```

- **`nsh-base v0.9.0` features enabled:** **none** (`default-features = false` under every feature combination, both host `x86_64-unknown-linux-gnu` and `wasm32-unknown-unknown`).
- **`nsh-core v0.9.0` features enabled:** `default` only (no `shader` or optional catalog features).
- **Forbidden crate scan** (`cargo tree -e no-dev` on host, `wasm32-unknown-unknown`, `--no-default-features --target wasm32-unknown-unknown`, and `examples/gallery-rs --target wasm32-unknown-unknown`, grepping `quickjs|nsh-js|naga|wgpu|shader|resvg|ropey|syntect|vte|imara-diff`): **0 matches** across all trees.

### 4.2 Final Post-D4+D5 `wasm32-unknown-unknown --release` Feature Matrix Size Deltas

Measured on `rustc 1.100.0`, `wasm32-unknown-unknown`, standard `--release` profile across all four feature combinations on the complete D0–D5 crate:

#### A. Library Artifact (`libnsh_design.rlib`)

| Cargo Feature Combination | `.rlib` Raw Size | Raw Delta vs Default | `.rlib` Gzip-9 Size | Gzip Delta vs Default | `wOF2` Markers | `SIL OFL` Markers | `lucide-static` Markers |
| --- | ---: | ---: | ---: | ---: | :---: | :---: | :---: |
| `default` (`fonts`, `icons`) | `17,384,984 B` | — | `4,209,238 B` | — | `6` | `6` | `2` |
| `--no-default-features --features fonts` | `17,143,930 B` | `-241,054 B` (`-1.39%`) | `4,142,535 B` | `-66,703 B` (`-1.58%`) | `6` | `6` | **`0`** |
| `--no-default-features --features icons` | `17,032,268 B` | `-352,716 B` (`-2.03%`) | `3,905,811 B` | `-303,427 B` (`-7.21%`) | **`0`** | **`0`** | `2` |
| `--no-default-features` | **`16,632,298 B`** | **`-752,686 B` (`-4.33%`)** | **`3,813,813 B`** | **`-395,425 B` (`-9.39%`)** | **`0`** | **`0`** | **`0`** |

*(Note: Rust `.rlib` archives embed object code, LLVM bitcode, and crate metadata across all D0–D5 components. `examples/gallery-rs` compiles to `1,148,514 B` `libnsh_design_gallery_rs.rlib` on `wasm32-unknown-unknown --release`, exercising D1–D4 pure-Rust controls and overlays with zero QuickJS and zero shaders.)*

#### B. Linked `wasm32-unknown-unknown --release` `.wasm` Binary Delta (Unpacked `0.4.0` `.crate`)

To measure actual final linked WASM payload savings after dead-code elimination against the unpacked `nsh-design-0.4.0.crate`, a standalone `cdylib` probe referencing `ensure_fonts`, `FONTS`, `icon_svg_current_color`, `cached_icon_src`, `ICON_CATALOG`, `design_theme`, `theme_to_tokens`, `card_variants`, and D1–D4 typed recipe builders (`card_style`, `button_style`, `input_style`, `tabs_style`, `tab_style`, `select_style`, `dialog_style`, `sheet_style`, `popover_style`, `menu_style`, `toast_style`) was linked across all four feature combinations:

| Cargo Feature Combination | Linked `.wasm` Raw Size | Raw Delta vs Default | Linked `.wasm` Gzip-9 Size | Gzip Delta vs Default | `wOF2` Headers in `.wasm` |
| --- | ---: | ---: | ---: | ---: | :---: |
| `default` (`fonts`, `icons`) | `580,386 B` | — | `249,094 B` | — | `2` (`Inter` + `JetBrains Mono`) |
| `--no-default-features --features fonts` | `530,732 B` | `-49,654 B` (`-8.56%`) | `233,475 B` | `-15,619 B` (`-6.27%`) | `2` |
| `--no-default-features --features icons` | `425,007 B` | `-155,379 B` (`-26.77%`) | `144,211 B` | `-104,883 B` (`-42.11%`) | **`0`** |
| `--no-default-features` | **`366,446 B`** | **`-213,940 B` (`-36.86%`)** | **`126,053 B`** | **`-123,041 B` (`-49.40%`)** | **`0`** |

- Disabling `fonts` removes **`155,379 B` raw (`-26.77%`) / `104,883 B` gzip (`-42.11%`)**.
- Disabling `icons` removes **`49,654 B` raw (`-8.56%`) / `15,619 B` gzip (`-6.27%`)**.
- Disabling both (`--no-default-features`) saves **`213,940 B` raw (`-36.86%`) / `123,041 B` gzip (`-49.40%`)** in a linked pure-Rust `wasm32` consumer while retaining 100% of theme presets, token helpers, control defaults, and D1–D4 typed `.apply(...)` style recipes.

### 4.3 Final Post-D4+D5 Unpacked `0.4.0` `.crate` TSX Consumer Bundles vs `0.3.2` Baseline

Measured in an isolated ephemeral scratch directory against the unpacked `nsh-design-0.4.0.crate` (`133` files, `417,294 B` compressed, `1,630,175 B` unpacked) using `nsh build --release`, compared directly against [`docs/evidence/d0-baseline-0.3.2.md`](./d0-baseline-0.3.2.md):

| Consumer Profile | `0.3.2` Release JS / `.nshc` | `0.4.0` Release JS / `.nshc` | JS / `.nshc` Delta | `Shader` in JS | `wOF2` Base64 in JS |
| --- | ---: | ---: | ---: | :---: | :---: |
| `examples/gallery` (`App.tsx`) | `200,063 B` / `217,883 B` | **`38,528 B`** / **`49,194 B`** | **`-80.7%`** / **`-77.4%`** | Excluded (`0`) | Excluded (`0`) |
| Minimal root (`Button` from `nsh-design`) | `42,947 B` / `49,043 B` | **`3,155 B`** / **`4,721 B`** | **`-92.7%`** / **`-90.4%`** | Excluded (`0`) | Excluded (`0`) |
| Text-only (`Text`, `ensureFonts` from `/typography`) | `120,167 B` / `121,099 B` | **`2,384 B`** / **`3,132 B`** | **`-98.0%`** / **`-97.4%`** | Excluded (`0`) | Excluded (`0`) |
| Default controls (`Card`, `Badge`, `Button`, `Input`, `Switch`, `themes`) | *(new `0.4.0` probe)* | **`9,903 B`** / **`12,342 B`** | — | Excluded (`0`) | Excluded (`0`) |
| Liquid opt-in (`Button` + `nsh-design/liquid`) | `45,503 B` / `50,956 B` | **`9,482 B`** / **`11,503 B`** | **`-79.2%`** / **`-77.4%`** | Included (`1`, opt-in) | Excluded (`0`) |
| Helper-only (`cardVariants`/`cn` + `themes`) | `5,277 B` / `6,142 B` | **`4,878 B`** / **`5,362 B`** | **`-7.6%`** / **`-12.7%`** | Excluded (`0`) | Excluded (`0`) |
| Gallery `controls.fixture.tsx` (D1–D2 controls) | *(D1–D5 fixture)* | **`16,853 B`** / **`21,301 B`** | 0 D3/D4/Shader leaks | Excluded (`0`) | Excluded (`0`) |
| Gallery `contrast.fixture.tsx` (`Badge`/`Button`/`Recipes`) | *(D1–D5 fixture)* | **`9,442 B`** / **`11,457 B`** | 0 D3/D4/Shader leaks | Excluded (`0`) | Excluded (`0`) |
| Simulated `nsh-dev-ui` + direct host (`d5-consumers.fixture.tsx`) | *(D5 fixture)* | **`16,159 B`** / **`20,672 B`** | 0 Shader/font/SVG leaks | Excluded (`0`) | Excluded (`0`) |

### 4.4 4-Combination Verification Matrix (`tests/d5_features.rs` + Full Suite)

| Feature Combination | `cargo clippy --all-targets -- -D warnings` | `cargo test --test d5_features` | `cargo check --target wasm32-unknown-unknown` | Runtime Assertion (`RuntimeHooksFixture`) |
| --- | :---: | :---: | :---: | --- |
| `--no-default-features` | **PASS (0 warnings)** | **4 passed / 0 failed** | **PASS** | `fonts=[] reg=0 icons=0` (isolated across 2 engines) |
| `--no-default-features --features fonts` | **PASS (0 warnings)** | **4 passed / 0 failed** | **PASS** | `fonts=[Inter,JetBrains Mono] reg=1 icons=0` (isolated across 2 engines) |
| `--no-default-features --features icons` | **PASS (0 warnings)** | **4 passed / 0 failed** | **PASS** | `fonts=[] reg=0 icons=2` (isolated across 2 engines) |
| `default` (`fonts`, `icons`) | **PASS (0 warnings)** | **4 passed / 0 failed** | **PASS** | `fonts=[Inter,JetBrains Mono] reg=1 icons=2` (isolated across 2 engines) |

Default-feature full Rust test suite (`cargo test`): **97 passed, 0 failed** across all 12 integration suites + `examples/gallery-rs` (1/1).

---

## 5. Downstream Verification: `aimpact-inc/gen-ui` (`gen-ui-nsh`)

Re-verified strictly read-only against `<workspace>/gen-ui` at commit `473807b` (`gen-ui-nsh v0.2.0`, `gen-ui-core v0.2.0`) on the final post-D4+D5 `0.4.0` crate:

1. **Standalone installability preserved (`gen-ui#58`, `ADR-0001`):**
   - `cargo tree --locked --offline --manifest-path <workspace>/gen-ui/Cargo.toml -p gen-ui-nsh` confirms **zero dependency on `nsh-design`** and **`nsh-base v0.9.0` with zero features**.
   - `cargo check --locked --offline -p gen-ui-nsh` passes cleanly on both host (`x86_64-unknown-linux-gnu`) and `wasm32-unknown-unknown` (`git status` in `gen-ui` untouched).
2. **Optional `nsh-design = { default-features = false }` integration verified against unpacked `0.4.0` `.crate`:**
   - A combined consumer linking `gen-ui-nsh` together with unpacked `nsh-design 0.4.0` (`default-features = false`), calling `card_variants`, `dialog_style`, and `tabs_style` into `gen_ui_nsh::DesignRecipe`, passes `cargo check --offline` on both host and `wasm32-unknown-unknown`.
   - `cargo tree -e features -i nsh-base` on the combined consumer confirms `nsh-base v0.9.0` stays at **zero features** (zero Cargo feature unification bloat) and **0 forbidden crates** (`quickjs`, `nsh-js`, `naga`, `wgpu`, `shader`, `resvg`, `ropey`, `syntect`, `vte`, `imara-diff`).
3. **`ai-narrative*` host token preservation & D1–D4 typed `.apply(...)` contract (`tests/d5_features.rs`):**
   - `tests/d5_features.rs::pure_rust_theme_and_recipe_builders_work_under_every_feature_combo` proves under all four feature combinations (including `--no-default-features`) that all 4 presets (`Soft`, `Blueprint`, `Studio`, `Lime`) preserve `ai-narrative`, `ai-narrative-foreground`, and `ai-narrative-rule` across `design_theme`, `theme_to_tokens`, live `apply_design_theme`, and `reset_theme()`, while exercising D1–D4 typed builders (`card_style`, `badge_style`, `button_style`, `input_style`, `checkbox_style`, `switch_style`, `radio_group_style`, `radio_item_style`, `progress_style`, `meter_style`, `alert_style`, `tabs_style`, `tab_style`, `select_style`, `dialog_style`, `sheet_style`, `popover_style`, `menu_style`, `toast_style`).
4. **Per-engine state isolation:**
   - `tests/d5_features.rs::runtime_font_and_icon_hooks_deduplicate_or_noop_cleanly` starts two independent `Headless` engines sequentially and verifies each maintains its own scoped `FontRegistrationState` and `IconCache` via `nsh_core::prelude::global::<T>()` with zero process-global leakage.

---

## 6. Downstream Verification: `aimpact-inc/nsh-dev-ui` & 6-Entrypoint Consumer Fixture

`nsh-dev-ui` (`0.5.0`, permanently TSX-first per `nsh-dev-ui#10`) pins `"nsh-design": "^0.3.0"`. Bumping `nsh-design` to `0.4.0` protects `^0.3.0` installs from an unexpected Rust toolchain prerequisite until `nsh-dev-ui` explicitly upgrades.

### 6.1 Complete Direct + Transitive `nsh-dev-ui` Import Checklist

| `nsh-design` Entrypoint | Symbols Used / Re-exported by `nsh-dev-ui` | `0.4.0` Status & Verified Fixture Coverage |
| --- | --- | --- |
| `nsh-design` (root) | `IconButton`, `Meter`, `Switch` (`src/parts.tsx`) | Verified in `examples/gallery/d5-consumers.test.tsx`: `IconButton` compact press, `Switch` `size="lg"` toggle, `Meter` `[0, 100]` clamped progressbar role & label. |
| `nsh-design/icons` | `Icon`, `iconNames`, `type IconName` (re-exported via `export *`; 25+ files) | Verified: `iconNames().length === 197`, type-only `IconName`, single deduplicated Rust icon cache (`cachedIconCount() === 2` across 5 shared `<Icon>`/`<IconButton>` instances rendering `"check"` & `"star"`). |
| `nsh-design/typography` | `Text`, `Input`, `fonts`, `loadFonts`, `ensureFonts` (re-exported as `DevText`, `devFonts`, `loadDevFonts`; 30+ files) | Verified: unstyled typography `<Input>` stays distinct from root styled `<Input>` (`typoBox.height < rootBox.height`), `Promise.all([loadFonts(), loadFonts()])` + `ensureFonts()` from both direct and transitive paths register fonts **once** (`fontRegistrationCount() === 1`). |
| `nsh-design/themes` | `designTheme`, `mergeTokens`, `colorToken`, `type DesignStyle`, `type DesignTokens` | Verified: live `setTheme` (`soft → blueprint`) + `setTheme(null)` reset preserves typed input content, keyboard focus, test IDs, finance direction tokens (`fin-up`/`fin-down`), and `ai-narrative*` tokens without remounting. |
| `nsh-design/motion` | `motion` (`src/parts.tsx`) | Verified: single-language TSX export (`motion.color` etc.) with zero asset or shader imports. |
| `nsh-design/liquid` | **Not imported** | Verified in `d5-consumers.fixture.tsx` release bundle (`0` shader matches) AND separately verified for explicit opt-in hosts in `d5-liquid.fixture.tsx` (`liquidGlassTokens`, `canRefract`, `reducedMotion`, and `glass-blur: 0px` suppression). |

---

## 7. `0.4.0` Upgrade Notes, OTA Model & Rollback to `0.3.2`

### 7.1 Verified `0.3.2` → `0.4.0` Upgrade & `0.4.0` → `0.3.2` Rollback

Executed end-to-end in an ephemeral scratch workspace using `git archive d764f8d` (`0.3.2`) and the unpacked `nsh-design-0.4.0.crate` on a consumer rendering `Button`, `Card`, `Icon`, `Switch`, and typography `Text`:

1. **`0.3.2` baseline:** `nsh check && nsh build --release` → `160,619 B` JS / `167,032 B` `.nshc`, `nsh.lock` has no `"module"` entry.
2. **Upgrade to `0.4.0`:** update `nsh.json` to `0.4.0` → `nsh check && nsh build --release` → **`5,871 B` JS (`-96.3%`) / `8,356 B` `.nshc` (`-95.0%`)**, `nsh.lock` cleanly records `"module": "nsh-design/native"`.
3. **Rollback to `0.3.2`:** restore `nsh.json` + `nsh.lock` and clear `.nsh` → `nsh check && nsh build --release` → **`160,619 B` JS**, `nsh.lock` has no `"module"` entry, zero errors.

### 7.2 Consumer Upgrade Guidance

1. **Rust toolchain prerequisite (TSX & Rust consumers):**
   - Starting in `0.4.0`, `nsh-design` registers `#[native_module("nsh-design/native")]`. **Every** direct or transitive TSX consumer requires `cargo` and `rustc` (Rust edition `2024`, tested on `1.100.0`) on `PATH` for `nsh check`, `nsh test`, `nsh build`, and `nsh package`.
   - `nsh package --target web` requires `rustup target add wasm32-unknown-unknown` plus `clang` and `llvm-ar` (`llvm`) on Linux for `zstd-sys`.
   - `nsh package --target linux` requires GTK4, glib, and WebKitGTK development headers (the prebuilt `nsh-linux-app` runner cannot host third-party native modules).
2. **Optional Cargo features for pure-Rust / `wasm32` consumers:**
   - Default `nsh-design = "0.4.0"` enables `fonts` and `icons`.
   - Theme/recipe-only hosts (such as optional `gen-ui-nsh` integrations or size-sensitive `wasm32` apps supplying their own fonts/icons) should use:
     ```toml
     nsh-design = { version = "0.4.0", default-features = false }
     ```
     or selectively enable `features = ["fonts"]` or `features = ["icons"]` (saving `213.9 KiB` raw / `123.0 KiB` gzip in linked `wasm32` when both are omitted).
3. **CI caching:**
   - Cache `~/.nsh/builds` alongside `$CARGO_HOME` in CI workflows. Cold first compilation of the shared native workspace takes ~3–7 minutes on 2-vCPU runners, whereas warm shared-cache builds drop to `<1 s` (`nsh build --release` built `nsh-design` in `339–567 ms`).
4. **OTA update model:**
   - Migrated Rust controls compile into the host native binary / Web WASM module rather than JS-only `.nshpkg` OTA bundles. Updates to native control implementations require a host binary/WASM rebuild; pure-TSX app screens, theme tokens, and localization changes continue to ship via JS OTA.
5. **Lockfile & version-keyed cache hygiene:**
   - Always update `nsh.json` and commit the regenerated `nsh.lock` together, verifying `"module": "nsh-design/native"` appears on the `nsh-design` lock entry.
   - Maintainers sharing any code-changing Git revision MUST bump **both** `Cargo.toml` and `nsh.json` versions in lockstep because NSH 0.9.0 can restore a locked package into a version-keyed cache directory.
6. **Real-device manual verification scope:**
   - Automated CI runs headless Linux Rust tests and NSH gallery checks. Physical iOS, Android, macOS, Windows (`win2 150%` DPI / UIA Narrator), and Chromium Web checks are tracked as release follow-ups on [Issue #11](https://github.com/aimpact-inc/nsh-design/issues/11).

### 7.3 Rollback Procedure (`0.4.0` → `0.3.2`)

- **Consumer Rollback (Instant, Zero Rust Required):**
  1. Restore the prior `nsh.json` pin (`^0.3.0` / `0.3.2` or `--rev d764f8d2da8cbe19d0d55c240b17502075b8c0c2`) **and** restore the matching `nsh.lock` together (`git checkout <last-known-good-commit> -- nsh.json nsh.lock`).
  2. Confirm the `nsh-design` entry in `nsh.lock` no longer contains `"module": "nsh-design/native"`.
  3. Remove the app-local `.nsh/` build directory (`rm -rf .nsh`) and re-verify with `nsh check && nsh test`.
- **Maintainer Rollback:**
  - Never force-push or move the `v0.4.0` tag in place (version-keyed consumer caches in `~/.nsh/nshms` will not invalidate).
  - Revert the regressing PR on `main`, re-run the full Rust + feature-matrix + gallery verification gates, bump both `Cargo.toml` and `nsh.json` to a fresh version (`0.4.1`), and publish a new release tag.
