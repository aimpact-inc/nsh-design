# NSH Design D5 (`#17`) — Optional Cargo Features, Boundary Export Audit & Downstream Compatibility (`0.4.0`)

Reproducible audit and evidence report for [Issue #17 (D5)](https://github.com/aimpact-inc/nsh-design/issues/17) on branch `feat/d5-features-audit` (based on `main` `caafa2b`, `nsh-design 0.4.0`), covering:

1. Optional Cargo feature gates (`fonts`, `icons`) and unused generated artifact cleanup.
2. Complete public export ownership and boundary audit across all six `nsh.json` entrypoints (including strict `nsh-design/liquid` WGSL `Shader` isolation).
3. `cargo tree` dependency/feature hygiene and `wasm32-unknown-unknown` size delta measurements (`default` vs `fonts`, `icons`, and `--no-default-features`).
4. Downstream verification for `aimpact-inc/gen-ui` (`gen-ui-nsh`) and `aimpact-inc/nsh-dev-ui`.
5. `0.4.0` upgrade notes and `0.3.2` rollback procedure.

---

## 1. Executive Summary

| Gate / Audit Area | Result | Evidence |
| --- | :---: | --- |
| Optional Cargo features (`default = ["fonts", "icons"]`, `fonts = []`, `icons = []`) | **PASS** | Gated cleanly inside `src/generated/mod.rs`, `src/assets.rs`, and `src/runtime.rs` with **zero `#[cfg]` churn** in D1–D4 control modules |
| 4-combo Rust matrix (`--no-default-features`, `+fonts`, `+icons`, `default`) | **PASS** | All 4 pass `cargo clippy -j 1 --all-targets -- -D warnings`, `cargo test -j 1 --test d5_features` (4/4 each), and `cargo check -j 1 --target wasm32-unknown-unknown` |
| Full Rust test suite (default features) | **PASS** | `cargo test -j 1`: **50 passed, 0 failed** (`d0_fixtures` 6, `d1_controls` 10, `d2_choices` 9, `d2_display` 6, `d2_fields` 9, `d5_features` 4, `overlay_core` 6) |
| Unused generated artifact cleanup | **PASS** | Removed unused `src/generated/fonts.ts` (`-118,501 B`) and trimmed `src/generated/lucide.ts` to type-only `IconName` (`-29,603 B`, `32,835 B → 3,232 B`); `(cd tools && node generate.mjs --check)` passes cleanly |
| Linked `wasm32-unknown-unknown --release` `.wasm` delta (`default` → `--no-default-features`) | **-156,029 B raw (-16.56%) / -110,992 B gz (-32.45%)** | `942,356 B → 786,327 B` raw (`342,073 B → 231,081 B` gzip); verified `wOF2=0` and `lucide-static=0` when disabled |
| `nsh-design` `wasm32-unknown-unknown --release` `.rlib` delta (`default` → `--no-default-features`) | **-693,494 B raw (-7.56%) / -387,967 B gz (-16.02%)** | `9,178,218 B → 8,484,724 B` raw (`2,421,285 B → 2,033,318 B` gzip) |
| `nsh-base` feature hygiene & forbidden crates | **PASS** | `cargo tree -e features -i nsh-base` confirms **zero features** (`default-features = false`); **0 matches** for `quickjs`, `nsh-js`, `naga`, `wgpu`, `shader`, `resvg`, `ropey`, `syntect`, `vte`, `imara-diff` on host and `wasm32` |
| Opt-in `Shader` / `nsh-design/liquid` boundary | **PASS** | `Shader` and `shadersAvailable` appear **exclusively** in `src/liquid.tsx`; `src/button.tsx` reaches the lens solely via `src/refraction.ts` runtime signal slot; `glass_tokens()` contains zero liquid shader keys |
| Per-engine isolation (zero mutable process globals) | **PASS** | `rg` confirms zero `static mut` / `thread_local!` / `OnceLock` / `LazyLock` / `Mutex` / `RwLock` / `Atomic*` in `src/assets.rs`, `src/runtime.rs`, and `src/generated/`; verified across two independent `Headless` engines in `tests/d5_features.rs` |
| Downstream `gen-ui` compatibility (`gen-ui-nsh v0.2.0` @ `473807b`) | **PASS** | Standalone `gen-ui-nsh` compiles cleanly on host & `wasm32` with zero `nsh-design` dependency; combined host (`gen-ui-nsh` + `nsh-design = { default-features = false }`) compiles cleanly on host & `wasm32` with zero `nsh-base` features and zero forbidden crates |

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
  - `DesignRuntime::ensure_fonts` and `DesignRuntime::load_fonts` preserve their exact JS bridge signatures without compilation errors.
- **`icons` feature disabled (`--no-default-features` or `--no-default-features --features fonts`):**
  - `src/generated/mod.rs` omits `pub mod icons;` (none of the 197 Lucide SVG paths in `src/generated/icons.rs` (`36,148 B`) or `LICENSE-Lucide.txt` (`3,208 B`) are compiled or embedded).
  - `assets::ICON_CATALOG` exposes empty strings and `count: 0`; `icon_names()` returns `std::iter::empty()`; `icon_body`, `icon_svg`, and `icon_svg_current_color` return `None`.
  - `runtime::cached_icon_src` returns `ImageSrc::from("")` without allocating a per-runtime `HashMap`, and `runtime::cached_icon_count()` returns `0`.
  - `native::Icon` continues to compile cleanly without `#[cfg]` guards by calling `cached_icon_src`.

### 2.2 Unused Generated Artifact Cleanup (`tools/generate.mjs`)

Auditing all files under `src/generated/` against `src/` and `examples/` showed two legacy TSX-era payloads that became redundant once Rust took over asset ownership in D1:

| Generated File | Before D5 (`caafa2b`) | After D5 (`feat/d5-features-audit`) | Delta | Rationale |
| --- | ---: | ---: | ---: | --- |
| `src/generated/fonts.ts` | `118,501 B` (`115.7 KiB`) | *(deleted)* | **`-118,501 B`** | Unused anywhere in `src/` or `examples/`; Rust embeds raw `.woff2` bytes (`88,772 B`) in `src/generated/fonts.rs` under `#[cfg(feature = "fonts")]`. `tools/generate.mjs` now enforces `ensureRemoved(dest + "/fonts.ts")` in `--check` mode. |
| `src/generated/lucide.ts` | `32,835 B` (`32.1 KiB`) | `3,232 B` (`3.2 KiB`) | **`-29,603 B`** | Previously exported runtime `shapes` SVG bodies (`iconViewBox`, `iconStrokeWidth`, 197 SVG strings), but `src/icon.tsx` only needed `IconName` as a TypeScript type. Now emits a pure type-only `export type IconName = ...;` union (100% erased at bundle time). |
| **Combined `src/generated/` source cleanup** | `151,336 B` | `3,232 B` | **`-148,104 B` (`-144.6 KiB`)** | Keeps `src/generated/fonts/*.woff2`, `src/generated/fonts.rs`, `src/generated/icons.rs`, `src/generated/design.{rs,ts}`, and all 3 `LICENSE-*.txt` files intact for offline builds. |

- Verified `(cd tools && node generate.mjs --check)` exits `0` with zero drift.
- `cargo package --list --allow-dirty` reports **`113` files / `1,017,876 B` (`994.0 KiB`)** unpacked (including all D0–D2 Rust sources, `data/`, `fixtures/`, and `tests/`, while eliminating `144.6 KiB` of dead generated TypeScript). Full `.crate` packaging and gallery TSX bundle benchmarks are run by the Wave 2 integrator on the combined D3+D4+D5 tree.

---

## 3. Complete Public Export Ownership & Boundary Audit (All 6 `nsh.json` Entrypoints)

Every public entrypoint in `nsh.json` and every re-exported module in `src/index.ts` is accounted for below.

> **Branch-state note:** `feat/d5-features-audit` branches from `main` (`caafa2b`, D0–D2 landed). D3 (`#15`) and D4 (`#16`) controls were migrated in parallel Wave 1 branches (`feat/d3-select-tabs`, `feat/d3-layout-controls`, `feat/d4-modals`, `feat/d4-popups-toast`) and merge into `main` ahead of D5 in Wave 2. The table records both the exact state on `caafa2b` and the Wave 2 target ownership from `docs/rust-first-controls.md`.

### 3.1 Entrypoint Overview (`nsh.json`)

| Specifier | Entry File | Native Rust Backing | TSX Boundary Role | Pulls WOFF2 (`fonts`)? | Pulls Lucide (`icons`)? | Pulls `Shader` (`naga`/`wgpu`)? |
| --- | --- | --- | --- | :---: | :---: | :---: |
| `nsh-design` | `./src/index.ts` | `#[native_module("nsh-design/native")]` components, `Recipes`, `DesignRuntime`, `OverlayTracker` | Thin JSX wrappers, context providers, pure-layout JSX composites, TS helpers | Only via Rust `fonts` feature | Only via Rust `icons` feature | **Never** |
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
| `controls.ts` | `setControlDefaults`, `ControlDefaults` | **Hybrid sync bridge** (D0/D1) | `set_control_defaults`, `control_defaults`, `DesignRuntime::set_control_defaults` | Updates both TSX signal and Rust `global::<ControlDefaults>()` in op order |
| `field.tsx` | `FieldSet`, `FieldLegend`, `FieldGroup`, `Field`, `FieldContent`, `FieldLabel`, `FieldDescription`, `FieldError`, `FieldProps` | **Native Rust + thin TSX** (D2) | `field_set`, `field_legend`, `field_group`, `field`, `field_*`, `FieldOrientation` | Thin TSX forwards JSX slots to native Rust components |
| `icon.tsx` | `Icon`, `iconNames`, `IconName`, `IconProps` | **Native Rust + thin TSX** (D1/D5) | `icon`, `icon_names`, `cached_icon_src`, `DesignRuntime::icon_names` | TSX `Icon` reads `Foreground()`; `IconName` is type-only from `src/generated/lucide.ts` |
| `icon-button.tsx` | `IconButton`, `IconButtonProps` | **Native Rust + thin TSX** (D1/D3) | `icon_button`, `IconButton`, `icon_button_box` | Preserves `nsh-dev-ui` prop parity (`compact`, tooltip/shortcut, `active`) |
| `input.tsx` | `Input`, `fieldFrame`, `fieldText`, `KeyboardProps`, `InputProps` | **Native Rust + thin TSX** (D2) | `input`, `input_style`, `field_frame`, `field_text`, `Recipes::field_*` | Styled root `Input`; distinct contract from `nsh-design/typography` `Input` |
| `input-group.tsx` | `InputGroup`, `InputGroupTextarea`, `InputGroupInput`, `InputGroupAddon`, `InputGroupButton`, `InputGroupProps`, `InputGroupAddonProps` | **Native Rust + thin TSX** (D2) | `input_group`, `input_group_*`, `InputGroupAddonAlign` | Thin TSX wrapper over native Rust group primitives |
| `kbd.tsx` | `Kbd`, `KbdProps` | **Native Rust + thin TSX** (D2) | `kbd`, `kbd_style`, `KbdStyle` | Font-aware keyboard keycap atom in Rust |
| `label.tsx` | `Label`, `LabelProps` | **Native Rust + thin TSX** (D2) | `label`, `label_box`, `LABEL_TEXT_CLASS` | Thin TSX forwarding label & required indicator |
| `motion.ts` | `motion`, `dialogAnimation` | **Single-language TSX helper** | Mirrored constants `MOTION_*` in `src/recipes.rs` | Re-exported at root and `nsh-design/motion`; reads `reduceMotion()` |
| `overlay.ts` | `overlayOpen`, `trackOverlay` | **Hybrid sync bridge** (D2/D4) | `overlay_open`, `overlay_count`, `track_overlay`, `OverlayTracker` | Single-owner per-runtime `OverlayCounter` in Rust `global::<T>()`; zero eager top-level side effects |
| `popup.ts` | `popupSurface`, `popupItem` | **Rust-backed TSX constants** (D2) | `popup_surface`, `popup_item`, `Recipes::popup_*` | Lazy `/* @__PURE__ */` IIFEs calling `Recipes` for tree-shake cleanliness |
| `progress.tsx` | `Progress`, `ProgressSegments`, `Meter`, `ProgressSize`, `ProgressTone`, `ProgressProps`, `ProgressSegment`, `ProgressSegmentsProps`, `MeterProps` | **Native Rust + thin TSX** (D2) | `progress`, `progress_segments`, `meter`, `progress_style`, `meter_style` | Preserves `nsh-dev-ui` `Meter` re-export contract & `[0, 100]` clamping |
| `radio-group.tsx` | `RadioGroup`, `RadioGroupItem`, `RadioGroupProps`, `RadioGroupItemProps` | **Native Rust + thin TSX** (D2) | `radio_group`, `radio_group_item`, `radio_group_style`, `radio_item_style` | Native roving keyboard focus & `radioIndicator` defaults |
| `skeleton.tsx` | `Skeleton`, `SkeletonProps` | **Native Rust + thin TSX** (D2) | `skeleton`, `skeleton_style`, `SkeletonStyle` | Reduced-motion aware, hidden from accessibility tree |
| `spinner.tsx` | `Spinner`, `SpinnerProps` | **Native Rust + thin TSX** (D1) | `spinner`, `Spinner` | Uses native `Icon` (`loader-circle`) + `UiStrings.loading` |
| `switch.tsx` | `Switch`, `SwitchSize`, `SwitchProps` | **Native Rust + thin TSX** (D2) | `switch`, `switch_style`, `SwitchStyle`, `SwitchSize` | Preserves `nsh-dev-ui` `Switch` re-export (`32×18` / `44×24`, `hitSlop=8` for `lg`) |
| `textarea.tsx` | `Textarea`, `TextareaBase`, `TextareaProps` | **Native Rust + thin TSX** (D2) | `textarea`, `textarea_base`, `textarea_style`, `TextareaStyle` | IME composition, multiline keyboard props, and font awareness in Rust |
| `empty.tsx` | `Empty`, `EmptyHeader`, `EmptyMedia`, `EmptyTitle`, `EmptyDescription`, `EmptyContent` | **Pure-layout TSX composite** | *(intentionally TSX composition over `View`/`Text`)* | Pure layout/JSX children wrapper; zero native state |
| `item.tsx` | `Item`, `ItemMedia`, `ItemContent`, `ItemTitle`, `ItemDescription`, `ItemActions`, `ItemGroup`, `ItemSeparator`, `ItemHeader`, `ItemVariant`, `ItemSize`, `ItemProps` | **Pure-layout TSX composite** | *(shared recipes wired in D3 `feat/d3-layout-controls`)* | Pure layout row composition over `View`/`Text` + `motion.color` |
| `sidebar.tsx` | `Sidebar`, `SidebarHeader`, `SidebarContent`, `SidebarFooter`, `SidebarSeparator`, `SidebarGroup`, `SidebarGroupLabel`, `SidebarMenu`, `SidebarMenuButton`, `SidebarMenuBadge`, `SidebarMenuButtonProps` | **Pure-layout TSX composite** | *(composes migrated `Icon`, `ScrollArea`, `Separator`)* | Pure layout composition + `Foreground.Provider` |
| `utils.tsx` | `cn`, `focusRing`, `focusWithinRing`, `Foreground`, `UiStrings`, `setUiStrings`, `uiStrings`, `renderContent` | **TSX boundary helpers + sync bridge** | `cn`, `FOCUS_RING`, `FOCUS_WITHIN_RING`, `ForegroundCtx`, `UiStrings`, `set_ui_strings`, `ui_strings`, `DesignRuntime::set_ui_strings` | `cn`/`focusRing`/`focusWithinRing`/`renderContent` stay TSX helpers; `Foreground` is TSX `context`; `setUiStrings` syncs `close`/`loading`/`select` to Rust `DesignRuntime` while keeping JS `dismiss(title)` closure locally |
| `collapsible.tsx`, `resizable.tsx`, `scroll-area.tsx`, `select.tsx`, `separator.tsx`, `tabs.tsx`, `toggle.tsx`, `tooltip.tsx` | `Collapsible*`, `ResizablePanel*`, `ScrollArea`, `scrollbarTheme`, `Select*`, `Separator`, `Tabs*`, `Toggle*`, `Tooltip*` | **D3 target: Native Rust + thin TSX** *(on `nsh/base` in `caafa2b`; migrated in `feat/d3-select-tabs` `40bbb75` & `feat/d3-layout-controls` `820de06`)* | D3 adds `select`, `tabs*`, `tooltip`, `separator`, `toggle*`, `collapsible*`, `resizable*`, `scroll_area` + typed `*_style()` builders | `TabsContext`, `Foreground`, `scrollbarTheme`, `CollapsibleTrigger` preserved at TSX boundary |
| `context-menu.tsx`, `dialog.tsx`, `dropdown-menu.tsx`, `hover-card.tsx`, `popover.tsx`, `sheet.tsx`, `sonner.tsx` *(+ internal `modal.tsx`)* | `ContextMenu*`, `Dialog*`, `showAlertDialog`, `DropdownMenu*`, `HoverCard`, `Popover`, `Sheet*`, `Toast`, `Toaster`, `ToastType`, `ToastData`, `ToastNotify` | **D4 target: Native Rust + thin TSX** *(on `nsh/base` in `caafa2b`; migrated in `feat/d4-modals` `4ff30fb` & `feat/d4-popups-toast` `c830e65`)* | D4 adds `modal_layer`, `dialog`, `show_alert_dialog`, `sheet`, `popover`, `dropdown_menu`, `context_menu`, `hover_card`, `toaster`, `toast_*` + typed `*_style()` builders | Single-owner `track_overlay`, `byok-sdk#2516` hidden non-focusable scrim, per-runtime `ToastStore` in `global::<T>()` |

#### Entries 2–6: Subpath Exports

| Subpath | Exported Symbols | Ownership | Audit Verification |
| --- | --- | --- | --- |
| `nsh-design/icons` (`src/icon.tsx`) | `Icon`, `iconNames`, `type IconName`, `interface IconProps` | Native Rust `Icon` + `DesignRuntime.iconNames` + thin TSX wrapper | `src/generated/lucide.ts` is now type-only (`export type IconName`); zero SVG strings ship in TSX bundles. |
| `nsh-design/typography` (`src/typography.tsx`) | `Text`, `Input`, `fonts`, `loadFonts`, `ensureFonts` | Native Rust `Text` & `TypographyInput` + `DesignRuntime.{loadFonts,ensureFonts}` + thin TSX wrapper | `Input` stays unstyled & font-aware (distinct from root `Input`). `src/generated/fonts.ts` removed; raw WOFF2 is owned solely by Rust `#[cfg(feature = "fonts")]`. |
| `nsh-design/themes` (`src/themes.ts`) | `designTheme`, `mergeTokens`, `colorToken`, `glassTokens`, `glassMaterial`, `type DesignStyle`, `type DesignTokens` | Dual-language from single `data/design.json` + Rust `Recipes.glassMaterial` | Zero `Shader`/liquid keys in `glassTokens`; `mergeTokens` preserves exact left-to-right semantics across light/dark & custom host tokens (`ai-narrative*`). |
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

## 4. `cargo tree` Feature Graph & `wasm32-unknown-unknown` Size Delta

### 4.1 Dependency & Feature Hygiene (`cargo tree`)

Verified on `feat/d5-features-audit` (`CARGO_TARGET_DIR=/home/antigravity/aimpact-inc/nsh-design/target`):

```text
$ cargo tree -e features -i nsh-base
nsh-base v0.9.0
└── nsh-design v0.4.0 (/home/antigravity/worktrees/d5-features-audit)
    ├── nsh-design feature "default" (command-line)
    ├── nsh-design feature "fonts"
    │   └── nsh-design feature "default" (command-line)
    └── nsh-design feature "icons"
        └── nsh-design feature "default" (command-line)
```

- **`nsh-base v0.9.0` features enabled:** **none** (`default-features = false` under every feature combination, both host `x86_64-unknown-linux-gnu` and `wasm32-unknown-unknown`).
- **`nsh-core v0.9.0` features enabled:** `default` only (no `shader`, no `svg` optional crates beyond core).
- **Forbidden crate scan** (`cargo tree -e features -e no-dev` and `--target wasm32-unknown-unknown -e features -e no-dev`, grepping `quickjs|nsh-js|naga|wgpu|shader|resvg|ropey|syntect|vte|imara-diff`):
  - Host (`x86_64-unknown-linux-gnu`): **0 matches**
  - `wasm32-unknown-unknown`: **0 matches**

### 4.2 `wasm32-unknown-unknown --release` Feature Matrix Size Deltas

Measured on the same machine (`rustc 1.100.0`, `wasm32-unknown-unknown`, standard `--release` profile) across all four feature combinations:

#### A. Library Artifact (`libnsh_design.rlib`)

| Cargo Feature Combination | `.rlib` Raw Size | Raw Delta vs Default | `.rlib` Gzip-9 Size | Gzip Delta vs Default | `wOF2` Markers | `SIL OFL` Markers | `lucide-static` Markers |
| --- | ---: | ---: | ---: | ---: | :---: | :---: | :---: |
| `default` (`fonts`, `icons`) | `9,178,218 B` | — | `2,421,285 B` | — | `6` | `6` | `2` |
| `--no-default-features --features fonts` | `8,787,256 B` | `-390,962 B` (`-4.26%`) | `2,333,075 B` | `-88,210 B` (`-3.64%`) | `6` | `6` | **`0`** |
| `--no-default-features --features icons` | `8,786,360 B` | `-391,858 B` (`-4.27%`) | `2,111,053 B` | `-310,232 B` (`-12.81%`) | **`0`** | **`0`** | `2` |
| `--no-default-features` | **`8,484,724 B`** | **`-693,494 B` (`-7.56%`)** | **`2,033,318 B`** | **`-387,967 B` (`-16.02%`)** | **`0`** | **`0`** | **`0`** |

*(Note: Rust `.rlib` archives embed object code, LLVM bitcode, and crate metadata, hence 3× `wOF2` occurrences for 2 WOFF2 faces. `examples/gallery-rs` compiles to `681,402 B` `libnsh_design_gallery_rs.rlib` on `wasm32-unknown-unknown --release`.)*

#### B. Linked `wasm32-unknown-unknown --release` `.wasm` Binary Delta

To measure actual final linked WASM payload savings (after dead-code elimination, excluding `.rlib` bitcode/metadata), a standalone `cdylib` probe crate referencing `ensure_fonts`, `FONTS`, `icon_svg_current_color`, `cached_icon_src`, `ICON_CATALOG`, `design_theme`, `theme_to_tokens`, `card_style`, `button_style`, `input_style`, and `card_variants` was linked across all four feature combinations:

| Cargo Feature Combination | Linked `.wasm` Raw Size | Raw Delta vs Default | Linked `.wasm` Gzip-9 Size | Gzip Delta vs Default | `wOF2` Headers in `.wasm` |
| --- | ---: | ---: | ---: | ---: | :---: |
| `default` (`fonts`, `icons`) | `942,356 B` | — | `342,073 B` | — | `2` (`Inter` + `JetBrains Mono`) |
| `--no-default-features --features fonts` | `892,754 B` | `-49,602 B` (`-5.26%`) | `325,382 B` | `-16,691 B` (`-4.88%`) | `2` |
| `--no-default-features --features icons` | `836,033 B` | `-106,323 B` (`-11.28%`) | `248,048 B` | `-94,025 B` (`-27.49%`) | **`0`** |
| `--no-default-features` | **`786,327 B`** | **`-156,029 B` (`-16.56%`)** | **`231,081 B`** | **`-110,992 B` (`-32.45%`)** | **`0`** |

- Disabling `fonts` alone removes **`106,323 B` raw (`-11.28%`) / `94,025 B` gzip (`-27.49%`)** — matching the two pre-compressed WOFF2 binaries (`48,368 + 40,404 = 88,772 B`) plus font registration code and metadata.
- Disabling `icons` alone removes **`49,602 B` raw (`-5.26%`) / `16,691 B` gzip (`-4.88%`)** — removing all 197 Lucide SVG strings and the per-runtime SVG cache machinery.
- Disabling both (`--no-default-features`) saves **`156,029 B` raw (`-16.56%`) / `110,992 B` gzip (`-32.45%`)** in a minimal Rust `wasm32` consumer while retaining 100% of theme presets, token helpers, control defaults, and typed `.apply(...)` style recipes.

### 4.3 4-Combination Verification Matrix (`tests/d5_features.rs` + Full Suite)

All commands executed with `CARGO_TARGET_DIR=/home/antigravity/aimpact-inc/nsh-design/target` and `-j 1`:

| Feature Combination | `cargo clippy --all-targets -- -D warnings` | `cargo test --test d5_features` | `cargo check --target wasm32-unknown-unknown` | Runtime Assertion (`RuntimeHooksFixture`) |
| --- | :---: | :---: | :---: | --- |
| `--no-default-features` | **PASS (0 warnings)** | **4 passed / 0 failed** | **PASS** | `fonts=[] reg=0 icons=0` (isolated across 2 engines) |
| `--no-default-features --features fonts` | **PASS (0 warnings)** | **4 passed / 0 failed** | **PASS** | `fonts=[Inter,JetBrains Mono] reg=1 icons=0` (isolated across 2 engines) |
| `--no-default-features --features icons` | **PASS (0 warnings)** | **4 passed / 0 failed** | **PASS** | `fonts=[] reg=0 icons=2` (isolated across 2 engines) |
| `default` (`fonts`, `icons`) | **PASS (0 warnings)** | **4 passed / 0 failed** | **PASS** | `fonts=[Inter,JetBrains Mono] reg=1 icons=2` (isolated across 2 engines) |

Default-feature full suite (`cargo test -j 1`): **50 passed, 0 failed** across all 7 integration test files.

---

## 5. Downstream Verification: `aimpact-inc/gen-ui` (`gen-ui-nsh`)

Audited strictly read-only against `/home/antigravity/aimpact-inc/gen-ui` at commit `473807b` (`gen-ui-nsh v0.2.0`, `gen-ui-core v0.2.0`):

1. **Standalone installability preserved (`gen-ui#58`, `ADR-0001`):**
   - `cargo tree --locked --offline --manifest-path /home/antigravity/aimpact-inc/gen-ui/Cargo.toml -p gen-ui-nsh` confirms **zero dependency on `nsh-design`** and **`nsh-base v0.9.0` with zero features**.
   - `cargo check -j 1 --locked --offline -p gen-ui-nsh` passes cleanly on both host (`x86_64-unknown-linux-gnu`) and `wasm32-unknown-unknown`.
2. **Optional `nsh-design = { default-features = false }` integration verified:**
   - A combined consumer linking `gen-ui-nsh` together with `nsh-design = { default-features = false }` compiles cleanly for both host and `wasm32-unknown-unknown`.
   - `cargo tree -e features -i nsh-base` on the combined consumer confirms `nsh-base v0.9.0` remains at **zero features** (no Cargo feature unification bloat) and **0 forbidden crates** (`quickjs`, `nsh-js`, `naga`, `wgpu`, `shader`, `resvg`, `ropey`, `syntect`, `vte`, `imara-diff`).
   - `nsh_design::card_variants(CardVariant::Muted, CardSize::Xs, &ControlDefaults::default())` plugs directly into `gen_ui_nsh::DesignRecipe { card_class: Some(...), .. }` while leaving `gen-ui-nsh`'s own `Box` view, `test_id`, `role`, and accessibility props intact (`crates/gen-ui-nsh/src/standard_catalog.rs:324-355`).
3. **`ai-narrative*` host token preservation & typed `.apply(...)` contract (`tests/d5_features.rs`):**
   - `gen-ui-nsh` reads `ai-narrative`, `ai-narrative-foreground`, and `ai-narrative-rule` from `nsh_base::theme()` (`standard_catalog.rs:53-68`, falling back to `muted`/`foreground`/`border` when absent).
   - `tests/d5_features.rs::pure_rust_theme_and_recipe_builders_work_under_every_feature_combo` proves under all four feature combinations (including `--no-default-features`) that:
     - All 4 presets (`Soft`, `Blueprint`, `Studio`, `Lime`) preserve host `ai-narrative`, `ai-narrative-foreground`, and `ai-narrative-rule` tokens through `design_theme`, `theme_to_tokens`, live `apply_design_theme`, and `reset_theme()`.
     - Typed `.apply(...)` recipes (`card_style`, `badge_style`, `button_style`, `input_style`, `checkbox_style`, `switch_style`, `radio_group_style`, `radio_item_style`, `progress_style`, `meter_style`, `alert_style`) render and interact cleanly without requiring bundled fonts or icons, and preserve mounted control state across live theme switches and resets.
4. **Per-engine state isolation:**
   - `tests/d5_features.rs::runtime_font_and_icon_hooks_deduplicate_or_noop_cleanly` starts two independent `Headless` engines sequentially and verifies each maintains its own scoped `FontRegistrationState` and `IconCache` via `nsh_core::prelude::global::<T>()` with zero process-global leakage.

---

## 6. Downstream Checklist: `aimpact-inc/nsh-dev-ui` & Single Font/Icon Cache Verification Design

`nsh-dev-ui` (`0.5.0`, permanently TSX-first per `nsh-dev-ui#10`) currently pins `"nsh-design": "^0.3.0"`. Bumping `nsh-design` to `0.4.0` protects `^0.3.0` installs from an unexpected Rust toolchain prerequisite until `nsh-dev-ui` explicitly upgrades.

### 6.1 Complete Direct + Transitive `nsh-dev-ui` Import Checklist

| `nsh-design` Entrypoint | Symbols Used / Re-exported by `nsh-dev-ui` | `0.4.0` Status & Compatibility Notes |
| --- | --- | --- |
| `nsh-design` (root) | `IconButton`, `Meter`, `Switch` (`src/parts.tsx`) | All 3 backed by native Rust (`IconButton` D1/D3 parity, `Meter` `[0, 100]` clamping & track/indicator classes, `Switch` `32×18` / `44×24` `size="lg"` `hitSlop=8`, `onChange(checked: boolean)`). |
| `nsh-design/icons` | `Icon`, `iconNames`, `type IconName` (re-exported via `export *`; 25+ files) | Backed by native Rust `Icon` + `DesignRuntime.iconNames()`. `IconName` is type-only (`src/generated/lucide.ts`); untinted icons inherit `Foreground()`. |
| `nsh-design/typography` | `Text`, `Input`, `fonts`, `loadFonts`, `ensureFonts` (re-exported as `DevText`, `devFonts`, `loadDevFonts`; 30+ files) | Backed by native Rust `Text` + `TypographyInput` (unstyled font-aware `Input`, strictly distinct from root styled `Input`) + `DesignRuntime.{loadFonts,ensureFonts}`. |
| `nsh-design/themes` | `designTheme` (`devTheme`), `mergeTokens`, `colorToken`, `type DesignStyle` (`DevStyle`), `type DesignTokens` | Shared `data/design.json` contract preserved; supports live theme switching and `setTheme(null)` reset without remounting `Workflow`/`Whiteboard` surfaces. |
| `nsh-design/motion` | `motion` (`src/parts.tsx`) | Single-language TSX export preserved identically (`color`, `press`, `thumb`, `popup`, `popupHidden`). |
| `nsh-design/liquid` | **Not imported** | Verified unreachable from all other 5 entrypoints; must never be pulled into `nsh-dev-ui` or its consumers transitively. |

### 6.2 Single Font Registration & Icon Cache Verification Design (Wave 2 Gallery Test)

When a host app imports **both** `nsh-design` directly (e.g., `Card`, `Button`, `loadFonts`, `Icon`) **and** `nsh-dev-ui` transitively (which re-exports `IconButton`, `Meter`, `Switch`, `Icon`, `Text`, `Input`, `ensureFonts`, `motion`, `themes`), NSH resolves both to one locked `nsh-design` package and one `nsh-design/native` runtime module:

1. **Rust runtime guarantee (verified in `tests/d5_features.rs`):**
   - `FontRegistrationState` lives in `nsh_core::prelude::global::<FontRegistrationState>()`. Multiple calls to `ensure_fonts()` / `load_fonts()` from direct host imports and transitive library helpers execute `register_font(...)` **at most once** per engine runtime (`font_registration_count() == 1`), detaching the registration task via `Owner::detached()` so unmounting the first caller never cancels in-flight font loading.
   - `IconCache` lives in `nsh_core::prelude::global::<IconCache>()`. Requesting `"check"` from a direct `<Icon name="check" />` and from a transitive `<IconButton icon="check" />` hits the exact same cached `ImageSrc` entry (`cached_icon_count()` equals the count of distinct rendered icon names, never `197` and never doubled).
   - Separate engine instances get completely fresh `global::<T>()` storage (zero cross-runtime contamination).
2. **Wave 2 gallery TSX integration check design (`examples/gallery`):**
   - Add a dedicated fixture/test simulating a host + transitive `dev-ui` adapter module importing the full `nsh-dev-ui` surface (`IconButton`, `Meter`, `Switch`, `Icon`, `iconNames`, typography `Text` + unstyled `Input`, `fonts`, `loadFonts`, `ensureFonts`, `designTheme`, `mergeTokens`, `colorToken`, `motion`) alongside direct `nsh-design` imports:
     - Invoke `ensureFonts()` and `await Promise.all([loadFonts(), loadFonts()])` from both direct and adapter paths and assert both resolve identically to `["Inter", "JetBrains Mono"]`.
     - Render both root styled `<Input />` and `nsh-design/typography`'s unstyled `<Input />` side-by-side and assert the typography input carries prose font styling without root border/height chrome.
     - Render `IconButton`, `Meter` (including out-of-range/NaN clamping), `Switch`, and shared `Icon` glyphs across a live `setTheme(designTheme("blueprint"))` → `setTheme(null)` cycle, verifying state and focus survive.
     - Run `nsh build --release` on the fixture and assert `nsh_feature_shader` / `sample_backdrop` are **absent** (`leave out shader`) and zero base64 WOFF2 or raw Lucide SVG path strings exist in `bundle.js` / `bundle.nshc`.

---

## 7. `0.4.0` Upgrade Notes & Rollback to `0.3.2`

### 7.1 Upgrading Consumers from `0.3.2` to `0.4.0`

1. **Rust toolchain prerequisite (TSX & Rust consumers):**
   - Starting in `0.4.0`, `nsh-design` registers `#[native_module("nsh-design/native")]`. **Every** direct or transitive TSX consumer (including typography-only and helper-only apps) requires `cargo` and `rustc` (Rust edition `2024`, tested on `1.100.0`) on `PATH` for `nsh check`, `nsh test`, `nsh build`, and `nsh package`.
   - Packaging targets:
     - `nsh package --target web`: requires the `wasm32-unknown-unknown` rustup target, plus `clang` and `llvm-ar` (`llvm`) on Linux for `zstd-sys`.
     - `nsh package --target linux`: requires GTK4, glib, and WebKitGTK development headers (the prebuilt `nsh-linux-app` runner cannot host third-party native modules).
2. **Optional Cargo features for pure-Rust / `wasm32` consumers:**
   - Default `nsh-design = "0.4.0"` enables `fonts` and `icons`.
   - Theme/recipe-only hosts (such as optional `gen-ui-nsh` integrations or size-sensitive `wasm32` apps supplying their own fonts/icons) should use:
     ```toml
     nsh-design = { version = "0.4.0", default-features = false }
     ```
     or selectively opt in with `features = ["fonts"]` or `features = ["icons"]` (saving `156 KiB` raw / `111 KiB` gzip in linked `wasm32` when both are omitted).
3. **CI caching:**
   - Cache `~/.nsh/builds` alongside `$CARGO_HOME` in CI workflows. On a 2-vCPU runner, cold first compilation of the shared native workspace takes ~7 minutes (`~1.9 GiB` cache footprint), whereas warm shared-cache builds drop to `~1.5 s` (`nsh check`) and `~1.1–1.3 s` (`nsh build --release`).
4. **OTA update model:**
   - Migrated Rust controls compile into the host native binary / Web WASM module rather than JS-only `.nshpkg` OTA bundles. Updates to native control implementations require a host binary/WASM rebuild; pure-TSX app screens, theme tokens, and localization changes continue to ship via JS OTA.
5. **Lockfile & version-keyed cache hygiene:**
   - Always update `nsh.json` and commit the regenerated `nsh.lock` together, verifying `"module": "nsh-design/native"` appears on the `nsh-design` lock entry.
   - Maintainers sharing any code-changing Git revision MUST bump **both** `Cargo.toml` and `nsh.json` versions in lockstep because NSH 0.9.0 can restore a locked package into a version-keyed cache directory.
6. **Real-device verification scope:**
   - Automated CI runs headless Linux Rust tests and NSH gallery checks. Real-device rendering, IME, safe-area, and refraction checks on physical iOS, Android, macOS, Windows, and Chromium Web targets are tracked as manual release follow-ups.

### 7.2 Rollback Procedure (`0.4.0` → `0.3.2`)

#### Consumer Rollback (Instant, Zero Rust Required)

Because `0.3.2` (`d764f8d`) remains untouched as a pure-TSX package with no `#[native_module]`:

1. Restore the prior `nsh.json` pin (`^0.3.0` / `0.3.2` or `--rev d764f8d2da8cbe19d0d55c240b17502075b8c0c2`) **and** restore the matching `nsh.lock` together (for example via `git checkout <last-known-good-commit> -- nsh.json nsh.lock`).
2. Confirm the `nsh-design` entry in `nsh.lock` no longer contains `"module": "nsh-design/native"`.
3. Remove the app-local `.nsh/` build directory if switching back to prebuilt NSH hosts (`rm -rf .nsh`), then re-verify with `nsh check && nsh test`.

#### Maintainer Rollback

- Never force-push or move the `v0.4.0` tag in place (version-keyed consumer caches in `~/.nsh/nshms` will not invalidate).
- Revert the regressing control PR on `main`, re-run the full Rust + feature-matrix + gallery verification gates, bump both `Cargo.toml` and `nsh.json` to a fresh version (`0.4.1`), and publish a new release tag.
