# NSH 0.9.0 Architecture & Ecosystem Blueprint for `aimpact-inc/nsh-design` (D0–D5)

Prepared by `nsh-research` (read-only) from primary source inspection of:
- `longbridge/nsh` tag `v0.9.0` (`crates/nsh-core`, `crates/nsh-base`, `crates/nsh-cli`, `crates/nsh-bundler`, `docs/dev/*`, `website/docs/*`, `examples/rust-exports`, `examples/gallery-rs`)
- `aimpact-inc/nsh-design` (`main@d764f8d`, PR #18 `docs/rust-first-controls.md`, issues #11–#17)
- `aimpact-inc/gen-ui` (`main`, PR #58, issues #61 & #64)
- `aimpact-inc/nsh-dev-ui` (`main`, issues #10–#12)

---

## 1. Executive Summary & Migration Scope (#11–#17, PR #18)

| Phase | Issue | Scope | Key Gate |
|---|---|---|---|
| **D0** | #12 | Single language-neutral design data source (4 presets, tokens, font stacks, control defaults), extended `tools/generate.mjs` + check mode, pure Rust data/theme/asset crate (zero NSH runtime deps, **no `#[native_module]`**), TS projection refactor, cross-language fixtures, 0.3.2 baseline measurements. | Identical resolved tokens in Rust & TSX; `npm run check` fails on TS or Rust drift; offline `cargo package`; TSX consumers remain on prebuilt hosts (`nsh.lock` unchanged). |
| **D1** | #13 | `Card` (+ `CardHeader`/`CardTitle`/etc.), `Badge` (+ `StatusIcon`), `Button` (+ `IconButton` if coupled / recipe), font-aware `Text` in Rust + thin TSX entries; shared recipes (`cardVariants`, `buttonVariants`, `buttonText`); host-owned style handoff fixture for `gen-ui#64`. | Native Rust desktop + `wasm32-unknown-unknown` (Zero QuickJS, no shader); explicit **packaging decision** based on measured cold/warm build & toolchain delta vs D0 baseline. |
| **D2** | #14 | `Input`, `Textarea`, `Checkbox`, `RadioGroup`, `Switch`, `Progress` (+ `ProgressSegments`, `Meter`); keep `nsh-design/typography` font-aware `Input` distinct from styled root `Input`. | Focus, IME composition, phone keyboard props, 44 pt iOS / 48 dp Android rows, standalone checkbox hit-slop, live brand switch preserving edit/focus/selection. |
| **D3** | #15 | `Select`, `Tabs`, `Tooltip`, `Separator`. | Pointer/keyboard parity, grouped select duplicate-title disambiguation (`Group › Title`), trigger `testID`, typeahead, single-event delivery, reduced motion, no extra tooltip focus stop. |
| **D4** | #16 | `Dialog`, `AlertDialog`, `Popover`, `Sheet`, `DropdownMenu`, `ContextMenu`, `HoverCard`, `Toaster` (`Sonner`). | Single-owner `overlayOpen()` bookkeeping across Rust & TSX, nested Escape dismissal order, custom screen-reader-hidden backdrop (`ModalLayer`), focus return, 375 pt phone safe areas. |
| **D5** | #17 | Remaining exports (`motion`, `material`, `liquid`, composites), feature/size audit, downstream validation (`gen-ui`, `fin-ui`, `nsh-dev-ui`, desktop/web/phone), release readiness. | Zero QuickJS for Rust-only; lens shader strictly opt-in behind `nsh-design/liquid`; single font registration & icon cache with direct + transitive `dev-ui` imports. |

---

## 2. NSH 0.9.0 Crate, Manifest & Dual-Consumer Mechanics

### 2.1 Core Crates, Sources & Feature Hygiene

In `longbridge/nsh` `v0.9.0`, the public crates are published to **crates.io** at version `0.9.0` (verified in `crates/nsh-cli/src/init.rs` and `crates/nsh-cli/src/rust_app.rs` `Nsh::Registry`):

| Crate | Role | Consumer Dependency Form | Critical Feature Notes |
|---|---|---|---|
| `nsh-core` | Platform-independent shadow tree, reactive graph (`Graph<RustHost>`), Tailwind class resolver, styling, layout (`taffy`), `#[component]`/`#[module]`/`#[class]` runtime, `Tokens`, `Overlay`, `Input`, `Text`, `Svg`, `ShaderView`, `register_font`, `global::<G>()`, `provide_context`/`use_context`. | `nsh-core = "0.9"` | **No QuickJS** (`nsh-js` is separate). Optional features off by default: `shader` (`naga`), `svg` (`resvg`), `declarations`, `loader`, `websocket`, `updater`, `animation`. **Never enable `shader` by default in `nsh-design`.** |
| `nsh-base` | Unstyled behavioral primitives (`Button`, `Checkbox`, `Radio`, `RadioGroup`, `Switch`, `Progress`, `Select`, `Tab`, `Tabs`, `Tooltip`, `Popover`, `Sheet`, `Menu`, `ContextMenu`, `MenuItem`, `MenuSeparator`, `Submenu`, `HoverCard`, `Toast`, `ToastStack`, `ToastManager`, `AlertDialog`, `dialog()`, `Theme`, `theme()`). | **`nsh-base = { version = "0.9", default-features = false }`** | **CRITICAL:** `nsh-base`'s `default` enables `["editor", "highlight", "plot", "rich-editor", "term"]` (pulling `ropey`, `syntect`, `two-face`, `vte`, `imara-diff`). Cargo feature unification would leak those into `excelrs`/`gen-ui-nsh` WASM bundles if `nsh-design` forgot `default-features = false`! Every primitive needed for D1–D4 lives in `nsh-base` with `default-features = false`. |
| `nsh-macros` | Re-exported by `nsh-core::prelude::*`: `#[component]`, `#[derive(Props)]`, `#[derive(Event)]`, `#[derive(PropEnum)]`, `#[module]`, `#[class]`, `#[native_module("...")]`, `#[native_components(...)]`, `asset!`, `assets!`. | Transitive via `nsh-core` | Do not depend directly unless needed. |
| `nsh-platform-{macos,linux,windows,ios,android,web,tui}` | Native/web runners & embedding hosts (used only by apps/examples, **never** by `nsh-design` itself). | App / native gallery dev-dep only | Keeps `nsh-design` platform-agnostic and `wasm32-unknown-unknown`-clean. |
| `nsh-engine` / `nsh-testing` | Headless Rust test runner (`nsh-testing = { version = "0.9", default-features = false }`). | `[dev-dependencies]` only | `default-features = false` runs Rust component tests headless **without QuickJS** (cf. `crates/nsh-base/Cargo.toml`). |

**Version retargeting in NSH 0.9.0 (`crates/nsh-cli/src/nshm/manifest.rs` + `rust_app.rs`):**
- `nsh-cli` checks `nsh-core`'s version requirement in an nshm's `Cargo.toml` (`check_nsh_core`).
- An nshm requiring `nsh-core = "0.9"` is accepted by NSH `0.9.0` and automatically retargeted to future NSH releases (`write_retargeted`); only a requirement strictly newer than the running `nsh` CLI is rejected.
- `nsh-core` `"declarations"` feature is turned on automatically only by `nsh-cli`'s generated `describe` binary and headless runner; release apps and web runtimes compile without declaration strings.

### 2.2 How `nsh.json` + `Cargo.toml` + `src/lib.rs` Work (`nshm` Package Model)

Source: `crates/nsh-cli/src/nshm/manifest.rs`, `crates/nsh-cli/src/nshm/mod.rs`, `crates/nsh-cli/src/rust_app.rs`, `crates/nsh-bundler/src/nshm.rs`, `crates/nsh-cli/src/init.rs`.

NSH 0.9.0 supports **three** nshm shapes from one unified package format (`Cargo.toml` + `nsh.json`):

1. **Pure TSX nshm (carried via Cargo/crates.io or Git — `nsh-design` 0.3.2 & D0):**
   - Has `Cargo.toml` + `nsh.json` with non-empty `"exports"`.
   - `src/lib.rs` has **no** `#[native_module("...")]` (or an empty `#[native_module]` body with no other items).
   - `Manifest::read` sets `module = None`.
   - **Result:** TSX apps bundle `"exports"` directly with zero Rust compilation and stay on prebuilt NSH hosts. Native Rust apps can STILL add `nsh-design` in their `Cargo.toml` and import its Rust modules/functions directly!
   - **CRITICAL TRAP (`rust_app.rs:2247` `specifier_of`):** `specifier_of(dir)` performs a **raw line-by-line string scan** of `src/lib.rs` (or `[lib] path`) for any trimmed line starting with `#[` containing `native_module` followed by `("...")`. It does **not** parse Rust AST or evaluate `#[cfg(...)]`!
     - In **D0**: NEVER include any line starting with `#[` containing `native_module("...")` in `src/lib.rs` (not even in a multiline raw string literal or `#[cfg_attr(...)]`).
     - In **D1**: You **cannot** hide `#[native_module("...")]` behind a Cargo feature flag in `src/lib.rs` to keep TSX consumers off Rust builds; if `#[native_module("...")]` exists in `src/lib.rs`, `nsh-cli` unconditionally classifies the package as a Rust nshm.

2. **Hybrid Rust + TSX nshm (`nsh-design` D1–D5 candidate):**
   - Has `Cargo.toml` + non-empty `#[native_module("nsh-design/native")]` in `src/lib.rs` + `nsh.json` with `"exports"`.
   - **Exact alignment rules enforced by `Manifest::read`:**
     - `Cargo.toml` `[package].name` MUST equal `nsh.json` `"name"` (`"nsh-design"`).
     - `Cargo.toml` `[package].version` MUST equal `nsh.json` `"version"`.
     - Every key in `nsh.json` `"exports"` MUST equal `name` or start with `"{name}/"`, point to an existing relative file inside the package, and **MUST NOT collide with `#[native_module("...")]`** (`manifest.rs:179`: `if Some(specifier) == module.as_ref() { bail!(...) }`).
     - Therefore, the Rust native module specifier **MUST be distinct** from all 6 existing TSX export keys (`nsh-design`, `/icons`, `/typography`, `/themes`, `/motion`, `/liquid`) — recommended specifier: **`"nsh-design/native"`**.
   - **Type declarations (`.nsh/types/`):**
     - `nsh-cli` runs the generated `describe` binary against `nsh-design`'s `#[native_module("nsh-design/native")]` and writes `.nsh/types/nsh-design/native.d.ts` directly from Rust's `#[component]`, `#[module]`, `#[class]`, `Props`, `Event`, and doc comments.
     - For each of the 6 `"exports"` in `nsh.json`, `nsh-cli` (`init.rs:425`) writes `.nsh/types/<specifier>.d.ts` pointing at the installed TSX source file, so `nsh check` typechecks both the consumer AND the thin TSX adapters against `.nsh/types/nsh-design/native.d.ts`.
   - **Per-component Web tree-shaking (`website/docs/rust.md`, `rust_app.rs`):**
     - On `--target web`, NSH 0.9.0 splits `#[native_module("nsh-design/native")]` per component registration statement so a web TSX app only links the Rust components it imports!
     - **Style rule for `#[native_module("nsh-design/native")]`:** Keep the function body strictly a flat sequence of direct `registry.register::<Foo>()` / `registry.module::<Bar>()` calls (no early returns, no local type/const/macro definitions, no rebinding `registry`, no `#[cfg]` wrapping non-method statements, no helper functions hiding `register::<T>()`), otherwise NSH disables per-component splitting and links the whole set on web.

3. **Native Rust apps (Desktop + `wasm32-unknown-unknown`, Zero QuickJS):**
   - A pure Rust NSH app declares `"root": "App"` in `nsh.json` (or calls `nsh_platform_<os>::run_app(AppSource::Rust(...))`) and depends on `nsh-design` directly in its `Cargo.toml` (via crates.io, git, or path).
   - `nsh-cli` builds `rust-<platform>` runners with **no `nsh-js` / QuickJS** (`rust_app.rs:34`).
   - On web (`wasm32-unknown-unknown`), `nsh-platform-web` compiles without `browser-core` (`nsh_start_rust`, `rust_app!`), containing only the Rust engine, reactive graph, core, `nsh-base`, `nsh-design`, layout, and DOM backend — **zero JS VM**.
   - Note: `nsh-design`'s `#[native_module]` is harmless for pure Rust consumers (it only generates a hidden `__nsh_native_module` entry point); Rust consumers call `nsh_design::card()`, `badge()`, `button()`, `text()`, etc. directly via normal Rust `pub use` items.

4. **Offline Assets & `Cargo.toml` `include`:**
   - NSH 0.9 requires static `.svg`/`.woff2` imports in TSX to live inside the consuming app's directory (`tools/generate.mjs` comment), which is why `nsh-design` embeds WOFF2 fonts and Lucide SVG path strings as generated source modules under `src/generated/`.
   - For Rust, generated static data (`src/generated/*.rs`, or `include_bytes!`/`include_str!` of checked-in files) compiles directly into the crate with zero network or Node/generator step required at install time.
   - `Cargo.toml` `include` currently lists only `["/Cargo.toml", "/README.md", "/LICENSE*", "/NOTICE", "/nsh.json", "/src/**/*"]`. Any checked-in `data/` or `fixtures/` read at compile time or by `cargo test` in an unpacked `.crate` MUST be added to `include` (alongside all `LICENSE-*.txt` files in `src/generated/`).

### 2.3 Rust Component Styling, Class Merging, Runtime State & Cross-Graph Boundary

These four NSH 0.9.0 mechanisms directly govern how D1–D4 components must be authored:

1. **First-class Tailwind `.app_class(...)` on Rust elements (`crates/nsh-core/src/element/builder.rs:1251`, `core/components.rs:4593`, `core/classes.rs:1590`):**
   - Every Rust element (`view()`, `text()`, `input()`, `nsh_base::button()`, etc.) supports `.app_class(impl IntoReactive<Option<SharedString>>)`.
   - `Core::apply_el_styles` parses the Tailwind class string using NSH Core's native Tailwind engine (supporting theme tokens, `dark:`, `hover:`, `active:`, `focus-visible:`, `selected:`, `checked:`, `disabled:`, `motion-reduce:`, `color-mix(...)`, `var(--...)`, arbitrary values).
   - **Exact precedence guarantee:** `Core::apply_el_styles` applies the element's own typed styles first, then its `.app_class(...)` recipe, then `outer` (any `class="..."` passed by the TSX caller or outer Rust `.app_class(...)` via `merge_user(Some(app), outer)`). Thus caller layout overrides (`class="mt-4 w-full"`) automatically win in exact `cn(recipe, props.class)` order!
   - **Live theme reactivity:** `Core::class_tokens_changed` automatically re-resolves every node in `self.components.app_classes` whenever `set_tokens(...)` or `setTheme(...)` updates tokens.
   - **Massive win for `nsh-design`:** One Rust recipe function (`card_variants(...)`, `button_variants(...)`, `button_text(...)`, `badge_variants(...)`) can return the **exact same Tailwind class string** used BOTH by `.app_class(move || ...)` inside the Rust control AND exported via a `#[module]` (or shared data) for TSX `cardVariants()` / `buttonVariants()` / `buttonText()` and `gen-ui`'s host-owned `cardClass`! No style duplication or drift between typed Rust styles and Tailwind recipes!

2. **Per-runtime state via `nsh_core::prelude::global::<G>()` (`crates/nsh-core/src/element/ambient.rs:657`):**
   - `pub fn global<G: Default + 'static>() -> Signal<G>` stores **one reactive signal per engine/surface**, NOT process-global state! Every app instance and every headless test gets a fresh `G::default()`.
   - `try_global::<G>()` returns `Option<Signal<G>>` so pure unit tests outside an engine do not panic.
   - Use `global::<T>()` (and optional `provide_context` overrides) for:
     - `ControlDefaults` (replaces TS `signal<ControlDefaults>({})` in `src/controls.ts`)
     - `UiStrings` (replaces TS `signal<{ read: () => UiStrings }>` in `src/utils.tsx`)
     - `OverlayStack` / `OverlayCount` (single-owner `overlayOpen()` counter shared across Rust & TSX in D3–D4!)
     - `FontRegistrationState` (ensures `register_font` runs **once per runtime** — never process-global `OnceLock`)
   - In **D0** (before `nsh-core` is added), expose `ControlDefaults` as a plain owned Rust struct (`#[derive(Debug, Clone, Default, PartialEq, Eq)]`) with pure helper methods — zero `static` / `Mutex` / `OnceLock` mutable globals. In D1, wrap that exact struct in `nsh_core::prelude::global::<ControlDefaults>()`.

3. **Two Separate Reactive Graphs Across the Rust↔TSX Boundary (`docs/dev/reactive-components.md`):**
   - JS (`Graph<JsHost>`) and Rust (`Graph<RustHost>`) maintain separate reactive graphs; the boundary is props and events (`#[component]`), sync/async calls (`#[module]`), and opaque handles (`#[class]`).
   - **Implication for `context()`:** Rust `provide_context`/`use_context` does **not** propagate into arbitrary TSX children reading a TSX `context()`, and TSX `<Ctx.Provider>` does **not** propagate into Rust components reading Rust `use_context`.
   - **Concrete design pattern for D1–D4:**
     - Native Rust controls use Rust `provide_context` / `use_context` (`CardSize`, `Foreground`, `TabsState`, `RadioGroupState`, `DialogState`) so Rust-only apps have full ergonomic compound components.
     - Thin TSX adapters (`src/card.tsx`, `src/badge.tsx`, `src/button.tsx`, `src/tabs.tsx`, `src/radio-group.tsx`, `src/dialog.tsx`) wrap the Rust primitives/controls and preserve TSX `CardSizeContext.Provider`, `Foreground.Provider`, `renderContent(...)`, `ref` forwarding, and opt-in `refraction()` `<Lens />` slots where TSX children expect them.
     - Shared runtime stores (`setControlDefaults`, `setUiStrings`, `overlayOpen`) bridge via a synchronous `#[module]` (`DesignRuntime`) backed by Rust's `global::<T>()` + a thin TSX mirror signal (or `Accessor`) so both Rust controls and TSX helpers read identical live values.

4. **Theme & Font Interop (`crates/nsh-base/src/theme.rs`, `crates/nsh-core/src/element/tokens.rs`):**
   - `nsh-base::Theme::from_json(json)` parses `{ "cssVars": { "theme": {...}, "light": {...}, "dark": {...} } }`.
   - Native Rust apps swap themes with `nsh_core::prelude::set_tokens(theme.into_tokens())` (and reset to app manifest via host/app tokens).
   - **Font family quirk in NSH 0.9.0:** `nsh_base::Theme` parses CSS font-family lists in `cssVars.theme["font-sans"]` / `"font-mono"` down to the **first non-generic family** (`theme().font_sans` returns e.g. `Some("Inter")`, and TSX `token("font-sans")` likewise returns `"Inter"`). That is why `nsh-design/src/typography.tsx` checks `controlDefaults().fontStacks` against the active primary family and restores the full CJK fallback stack (`'PingFang SC', 'PingFang TC', 'Microsoft YaHei UI', 'Noto Sans CJK SC', 'Noto Sans CJK TC'`). Rust `Text` (`src/typography.rs`) MUST preserve this exact stack resolution and apply `.font_family(...)`, `.letter_spacing(px(tracking))`, and `.font_smoothing(FontSmoothing::Antialiased)`!
   - **Custom tokens in Rust:** `nsh_core::prelude::tokens()` exposes `.color(name) -> Option<AdaptiveColor>`, `.number(name) -> Option<f32>`, `.font(name) -> Option<&Arc<str>>`, and `nsh_base::theme()` exposes `.color(name)`, `.number(name)`, `.font(name)` plus typed shadcn fields (`background`, `foreground`, `card`, `primary`, `destructive`, `border`, `input`, `ring`, `radius`, etc.).

### 2.4 Toolchain & Build Cost Impact on TSX Consumers (D1 Packaging Decision)

Verified from `crates/nsh-cli/src/runtime_nshm.rs`, `crates/nsh-cli/src/rust_app.rs`, and `crates/nsh-cli/src/nshm/mod.rs`:

- **Prebuilt host whitelist (`runtime_nshm.rs:146` `serves()`):** NSH 0.9.0's prebuilt macOS/Linux/Windows/web hosts ONLY serve `nsh-extra` (official) and `nsh-icon` (`^0.2`) + `ICON_SETS`. **No third-party Rust nshm is served by prebuilt hosts.**
- **What happens when `nsh-design` adds a non-empty `#[native_module("nsh-design/native")]`:**
  1. **Every** TSX app listing `nsh-design` in `nsh.json` `"dependencies"` — directly (`examples/gallery`, `gen-ui/tests/catalogs/standard/nsh`) OR transitively (`nsh-dev-ui` consumers) — even if it only imports `cardVariants`, `designTheme`, or `nsh-design/typography`, switches from `rust_app::of == None` (prebuilt host) to `rust_app::of == Some(RustApp)`!
  2. **New consumer prerequisites:** Local `cargo` + `rustc` (Rust 2024 edition), plus `wasm32-unknown-unknown` target for `nsh build/package --target web`, plus platform build deps (GTK/WebKit headers on Linux if WebView is used, Xcode on macOS/iOS, NDK on Android).
  3. **Mitigations built into NSH 0.9.0:**
     - **Shared build cache (`RustApp.shared`, `rust_app.rs:1813`):** For TSX apps depending on an installed (crates.io or Git) `nsh-design` with no app-local `"rust"` crate, NSH builds ONE shared Cargo workspace under `~/.nsh/builds/<hash>` reused across every app on the machine. (Path deps like `examples/gallery` build in `.nsh/rust`.)
     - **Web per-component splitting:** On `--target web`, unused Rust components in `#[native_module("nsh-design/native")]` are pruned into side chunks and omitted from bundles that don't import them.
     - **Linux dev WebKitGTK skip (`dev_host_web_view`):** Apps not referencing `WebView` skip building WebKitGTK.
     - **`nsh.lock` change:** Adds `"module": "nsh-design/native"` alongside `"exports"`.
- **D1 Packaging Decision Matrix (required before replacing 0.3.2 defaults):**
  - **Candidate A (Preferred per PR #18):** One versioned hybrid `nsh-design` crate (`#[native_module("nsh-design/native")]` + all 6 `nsh.json` exports) shipped as a breaking minor bump (`0.4.0`) with documented Rust toolchain prerequisite and measured cold/warm build & artifact size deltas against D0's 0.3.2 baseline.
  - **Fallback B (If Candidate A's cold build / toolchain cost on helper-only TSX consumers like `gen-ui` test host or `nsh-dev-ui` is rejected on review):** Because `specifier_of` ignores `#[cfg]`, a single crate cannot optionally disable `#[native_module]` via Cargo features; keeping zero-Rust-toolchain TSX installs would require splitting pure-TSX/data exports (`nsh-design` or `nsh-design-tokens`) from the native Rust nshm (`nsh-design-native`), while native Rust apps depend directly on the Rust crate. D1 MUST measure Candidate A first on: (1) minimal root consumer, (2) text-only consumer (`nsh-design/typography`), (3) helper-only consumer (`cardVariants` + `designTheme`), and (4) `nsh-design/liquid` consumer, comparing fresh vs cached `~/.nsh/builds/` timings, release binary size, and `wasm32` size.

---

## 3. NSH 0.9.0 Native Primitive Inventory (D1–D4 Mapping)

All primitives below exist in `nsh-core 0.9` or `nsh-base 0.9` with **`default-features = false`** (zero `editor`, `highlight`, `plot`, `rich-editor`, `term`, `emoji-picker`, `math`, or `shader` features).

| `nsh-design` Control | Phase | NSH 0.9 Native Primitive | `nsh-base` Part | Key Parity & Platform Quirks to Preserve |
|---|---|---|---|---|
| `Card`, `CardHeader`, `CardTitle`, `CardDescription`, `CardAction`, `CardContent`, `CardFooter`, `cardVariants` | D1 | `nsh_core::prelude::{view, text}` | none (`nsh-core`) | `CardSize` (`default`/`sm`/`xs`) context (`CardTitle` `text-base` vs `text-sm`, `role="header"`, `accessibilityLevel=2`); `CardVariant` (`default`/`muted`/`warning`); `controlDefaults().cardRadius` (`lg` vs `xl`); `CardHeader` flex-row when `action` prop passed vs relative container; `cardVariants()` must work standalone on host-owned views without wrapper. |
| `Badge`, `StatusIcon` | D1 | `nsh_core::prelude::{view, text}` + `Icon` | none (`nsh-core`) | 9 variants (`default`/`secondary`/`destructive`/`outline`/`ghost`/`success`/`warning`/`danger`/`info`); `accessible`, optional `accessibilityLabel`; `overPicture` opaque `bg-card` underlay with `<testID>-underlay`; `Foreground` sets `size-3` + variant text color; `StatusIcon` uses `statusText()` tokens (4.5:1 contrast) + Lucide icon `size-3.5`. |
| `Button`, `buttonVariants`, `buttonText` | D1 | `nsh_base::button()` (`ButtonProps`, `ButtonEvent`) | `core` | 8 variants (`default`/`destructive`/`outline`/`secondary`/`ghost`/`link`/`overlay`/`floating`); 8 sizes (`default`/`xs`/`sm`/`lg`/`icon`/`icon-xs`/`icon-sm`/`icon-lg`); `loading` sets `disabled` + `busy` + prepends `<Spinner />`; `hitSlop` defaults to `4` on non-desktop **except** `variant="overlay"` (`undefined` — exact box!); `darkSelection === "input"` applies `dark:selected:bg-input` except on `link`/`overlay`; `floating` checks `glassMaterial()` (`native`/`blur`/`solid`) + opt-in `refraction()` `<Lens />` slot (never imports `Shader` statically!). |
| `IconButton` | D1/D5 | `nsh_base::button()` + `Tooltip` + `Icon` | `core` + `overlays` | 44 pt (`size-11`) or compact 36 pt (`size-9`), tooltip + `accessibilityLabel` = `label`, optional `shortcut`. |
| `Text` (`nsh-design/typography`) | D1 | `nsh_core::prelude::text` + `register_font` | none (`nsh-core`) | Distinguishes `\bfont-mono\b` (`fonts.mono`) vs prose (`fonts.sans` + `fontSmoothing: "antialiased"` + `letterSpacing: token("tracking-body")`); checks `controlDefaults().fontStacks` matching active primary family before falling back to bundled Inter/JetBrainsMono CJK stack; registers bundled WOFF2 once per runtime lazily when bundled family is active. |
| `Icon`, `iconNames` (`nsh-design/icons`) | D1/D5 | `nsh_core::prelude::{image, svg}` | none (`nsh-core`) | 197 Lucide icons; lazy cache (do not eagerly retain all SVG strings when unused); inherits `Foreground` color (`text-*` → `tint-*`) and size (`size-4` default unless explicit `size` prop or `size-/w-/h-` class); `pointerEvents: "none"`, decorative unless `accessibilityLabel` set. In Rust: `svg()` uses `currentColor` on web & `resvg` on native (when host enables `nsh-core/svg`), or `image("data:image/svg+xml,...")` with `tint_color` matching TSX. |
| `Input` (root & typography), `Textarea`, `TextareaBase` | D2 | `nsh_core::prelude::input()` (`Input`) | none (`nsh-core`) | **Distinct contracts:** `nsh-design/typography` `Input` is unstyled font-aware `BaseInput` (`prose()` style only); root `Input` adds `fieldFrame(invalid)`, `fieldText()`, `size` (`h-9`/`h-8`), `type="password"` (`masked`), `mono`, `readonly \|\| disabled`, `accessibilityState={{ disabled, invalid }}`, `accessibilityDescribedBy`, keyboard props (`keyboardType`, `returnKeyType`, `autoCapitalize`, `autoCorrect`, `autoComplete`), `on_composition_change` (IME). `Textarea` adds `multiline`, `submitBehavior`, `onKeyPress`. |
| `Checkbox` | D2 | `nsh_base::checkbox()` (`CheckboxProps`, `CheckboxEvent`) | `core` | 16 pt indicator box with `check`/`minus` icon; standalone (no `label`) gets `touchSlop(16)` (14 pt iOS / 16 dp Android); labeled gets `touchRow` (`min-h-11` iOS / `min-h-12` Android, empty desktop). |
| `RadioGroup`, `RadioGroupItem` | D2 | `nsh_base::{radio_group, radio}` | `core` | `touchRow` on phones; `controlDefaults().radioIndicator` (`"solid"` vs `"ring"`); `<testID>-disc` & `<testID>-dot` hidden from screen readers; `leading`, `description`, trailing `children`. |
| `Switch` | D2 | `nsh_base::switch()` | `core` | `default` (32×18 pt) and `lg` (44×24 pt, `hitSlop: 8`, `switch-thumb` token); `motion.color` + `motion.thumb`. |
| `Progress`, `ProgressSegments`, `Meter` | D2 | `nsh_base::progress()` + `view()` | `core` | `Progress`: `role="progressbar"`, `accessibilityValue={{ min: 0, max: 100, now, text: valueText }}`, `controlDefaults().progressColor` (`"primary"` vs `"progress"`), `tone` (`default`/`warning`), `size` (`default`/`sm`), indeterminate pulse (none under `reduce_motion()`). `ProgressSegments` filters nonfinite/nonpositive values; `Meter` clamps `[0, 100]`. |
| `Select` | D3 | `nsh_base::select()` (`SelectProps`, `SelectItem`, `SelectEvent`) | `select` | Tracks `overlayOpen()` via `onOpenChange`; uncontrolled `picked` state; group-qualified display title (`"{group} › {title}"`) when duplicate titles exist across groups; **`testID` MUST go on the trigger view** (Windows UI Automation `AutomationId`!), with `<testID>-chevron` on the chevron; `popupSurface` + `popupItem` (`touchRow \|\| "min-h-8"`). |
| `Tabs`, `TabsList`, `TabsTrigger`, `TabsContent` | D3 | `nsh_base::{tabs, tab}` | `core` | Variants `default` (segmented pill), `line` (underline), `chips`; native roving focus + animated `indicatorClass` (`View::follow` spring); `Foreground` switches `text-foreground` / `text-muted-foreground` reactively. |
| `Tooltip` | D3 | `nsh_core` `tooltip` prop + `nsh_base::tooltip()` | `overlays` | Inverted `bg-foreground text-background`, optional mono `shortcut`, `offset: 4`; describes trigger on hover + keyboard focus without adding a focus stop. |
| `Separator` | D3 | `nsh_core::prelude::view` | none (`nsh-core`) | `accessibilityElementsHidden`, `h-px w-full` or `h-full w-px`, `bg-border`. |
| `Dialog`, `AlertDialog`, `Sheet`, `ModalLayer` | D4 | `nsh_base::dialog()` (`nsh_core::element::Dialog`) + `nsh_base::AlertDialog` | `core` + `overlays` | **CRITICAL (byok-sdk#2516):** `nsh-design` intentionally builds `Dialog` AND `Sheet` on `ModalLayer` (`nsh/base`'s `Dialog` + custom `accessibilityElementsHidden focusable={false}` scrim backdrop) rather than `nsh/base`'s `backdropClass` or `nsh/base::Sheet` backdrop, because `nsh/base`'s built-in backdrop exposes an unnamed focusable Button to Windows UI Automation/Narrator! Preserves `computed(() => open)` deduplication, `initialFocusRef` → `closeButton` fallback focus, `onReturnFocus`, `dismissible`, `closeOnBackdropPress`, `controlDefaults().titleFont`, phone safe-area gutters (`pt/pb/pl/pr-[env(safe-area-inset-*)]`), `dialogAnimation()` (`"none"` under `reduce_motion()`), and single-owner `overlayOpen()`. |
| `Popover`, `DropdownMenu`, `ContextMenu`, `HoverCard` | D4 | `nsh_base::{popover, menu, context_menu, menu_item, menu_separator, submenu, hover_card}` | `overlays` + `menu` | `DropdownMenu` & `ContextMenu` omit `popupEndingClass` intentionally so menus leave immediately and do not swallow Escape from a dialog opened by a menu item! All interactive overlays register once with single-owner `overlayOpen()` (HoverCard & Tooltip do not block Escape). |
| `Toaster` (`Sonner`), `Toast` | D4 | `nsh_core::prelude::overlay` + `nsh_base::{toast_stack, toast, ToastManager}` | `toast` | Bottom-right `ToastStack` with `closeOnEscape={false}`, safe-area bottom inset `pb-[calc(env(safe-area-inset-bottom)+16px)]`, max-w-90 (360 pt desktop, full-width on 375 pt phone), swipe dismiss (`swipingClass="transition-none"`), reactive `title`/`description` functions for live locale changes, `uiStrings().dismiss(title)` + `touchSlop(24)` on close button. |
| **Platform Services** | D1–D4 | `nsh_core::prelude::{os, os_version, platform_name, idiom, is_desktop, dark, reduce_motion, safe_area, input_modality, shaders_available, register_font, tokens, set_tokens, global, provide_context, use_context, on_key, on_back_press}` | `nsh-core` | Exact Rust counterparts for every `nsh` TSX environment API used in `touch.ts`, `motion.ts`, `material.ts`, `typography.tsx`, `dialog.tsx`, `sheet.tsx`, `sonner.tsx`. |

---

## 4. Downstream Ecosystem Import Map & Recipe Handoff

### 4.1 `aimpact-inc/gen-ui` (PR #58, Issues #61 & #64)

- **Package manifest:** `nsh-gen-ui` `0.2.0` (`nsh.json` + `Cargo.toml`, pure TSX nshm today). **Zero runtime dependency on `nsh-design` in root `nsh.json` or `Cargo.toml`.**
- **Exact `nsh-design` usage in `gen-ui`:**
  - `tests/catalogs/standard/nsh/nsh.json`: dev/test dependency `"nsh-design": { "github": "aimpact-inc/nsh-design", "rev": "bf3a6aa2544a6e1651a83be46ad61e98af79875b" }`
  - `tests/catalogs/standard/nsh/App.tsx`:
    - `import { cardVariants } from "nsh-design";`
    - `import { designTheme } from "nsh-design/themes";`
  - **Pattern established by PR #58 (`catalogs/standard/nsh/catalog.tsx`):**
    ```tsx
    const cardClass = cardVariants({ variant: "muted", size: "xs" });
    registry.register(standardCatalog({ strings, openLink, cardClass }));
    ```
    - Inside `standardCatalog`: `<Box ctx={ctx} class={cardClass}>` keeps `gen-ui`'s own `Box` view, ref, accessibility role, `testID`, children, and event handlers — **no wrapper, no second card, no runtime dependency on `nsh-design`**.
    - Host switches theme at runtime via `setTheme(designTheme("soft", { light: domainColors(light), dark: domainColors(dark) }))` and restores via `setTheme(null)` without re-registering or remounting the catalog.
- **Rust Renderer Handoff (`gen-ui#64` `crates/gen-ui-nsh`):**
  - `gen-ui-nsh` depends on `gen-ui-core`, `nsh-core = "0.9"`, and `nsh-base = { version = "0.9", default-features = false }` — **never** a mandatory dependency on `nsh-design`.
  - To support the same host-owned recipe handoff in Rust (D1 acceptance criterion):
    - `nsh-design` exposes `pub fn card_variants(options: CardVariantOptions, defaults: &ControlDefaults) -> String` (plus a runtime convenience `card_class(options)` reading `global::<ControlDefaults>()`).
    - A Rust host using both `gen-ui-nsh` and `nsh-design` calls `nsh_design::card_variants(...)` and passes the resulting class string into the host-owned catalog view (`.app_class(card_class)` on the catalog's own `view()` that owns its `test_id`, `element_ref`, `role`, and children), proving identical styling without wrapping or adding a dependency from `gen-ui-nsh` to `nsh-design`.
    - Optional feature integration in `gen-ui-nsh` (later, for D0–D2 controls) can also reuse `nsh-design`'s Rust `Card`/`Badge`/`Button`/`Text`/form controls behind an optional Cargo feature while keeping standalone `gen-ui-nsh` free of `nsh-design`.

### 4.2 `aimpact-inc/nsh-dev-ui` (Issues #10–#12)

- **Package manifest:** `dev-ui` `0.5.0` (`nsh.json` + `Cargo.toml`, permanently **TSX-first** per ADR-0001 / #10).
- **Dependency in `nsh-dev-ui/nsh.json`:** `"nsh-design": { "github": "aimpact-inc/nsh-design", "tag": "v0.3.0", "version": "^0.3.0" }`.
- **Exact complete set of `nsh-design` imports across `nsh-dev-ui/src/` & `examples/`:**
  1. `nsh-design` (root): `export { IconButton, Meter, Switch } from "nsh-design";` (`src/parts.tsx`)
  2. `nsh-design/icons`: `Icon`, `iconNames`, `type IconName` (re-exported via `export * from "nsh-design/icons"` in `src/index.ts`; used across 25+ files)
  3. `nsh-design/typography`: `Text`, `Input`, `fonts`, `loadFonts`, `ensureFonts` (re-exported as `DevText`, `devFonts`, `loadDevFonts` in `src/index.ts`; used across 30+ files — **critically relies on `nsh-design/typography`'s unstyled font-aware `Input`!**)
  4. `nsh-design/themes`: `designTheme` (re-exported as `devTheme`), `mergeTokens`, `colorToken`, `type DesignStyle` (as `DevStyle`), `type DesignTokens` (`src/themes.ts`, `src/data.tsx`, `src/range.tsx`, `src/board.tsx`, `src/chart.tsx`, `src/extended/charts.tsx`)
  5. `nsh-design/motion`: `motion` (`src/parts.tsx`)
  6. `nsh-design/liquid`: **not imported** by `nsh-dev-ui` (must never be pulled in transitively!).
- **Critical constraint for D1/D5:** When a host imports BOTH `nsh-design` directly and `dev-ui` (which depends on `nsh-design` transitively), both resolve to the **one** locked `nsh-design` version, sharing a **single per-runtime font registration** (`loadFonts`/`ensureFonts`) and **single icon cache**. And because `dev-ui` stays TSX-first (#10, #12), any native Rust build requirement added to `nsh-design` in D1 directly impacts `dev-ui` consumers — making D1's packaging cost measurement essential before cutover!

---

## 5. Concrete Blueprint for D0 (#12) & D1 (#13)

### 5.1 D0 Crate & Data Contract (`feat/d0-shared-data`)

1. **Single Language-Neutral Source of Truth (`data/`):**
   - `data/design-data.json` (or split `data/themes.json`, `data/typography.json`, `data/controls.json`, `data/assets.json`):
     - `base` light & dark semantic tokens + shared `var(--...)`/`color-mix(...)` base map.
     - Four presets (`soft` radius `12`, `blueprint` radius `5`, `studio` radius `16`, `lime` radius `8`) with exact light & dark overrides.
     - Typography constants: `faces` (`Inter`, `JetBrains Mono`), `native` (`system-ui`, `monospace`), `cjk` fallback list, `fonts.sans`, `fonts.mono`, `tracking: -0.12`.
     - Control default options & status text maps (`shared` vs `separate-text`), glass tokens (`glassTokens`).
     - Pinned Lucide icon list (197 sorted names) and font packages/versions metadata.
2. **Generator (`tools/generate.mjs`):**
   - Generates **both** TS (`src/generated/design-data.ts`, `src/generated/lucide.ts`, `src/generated/fonts.ts`) AND Rust (`src/generated/design_data.rs`, `src/generated/lucide.rs`, `src/generated/fonts.rs`) plus copied `LICENSE-Lucide.txt`, `LICENSE-Inter.txt`, `LICENSE-JetBrainsMono.txt`.
   - `npm run check` (`node generate.mjs --check`) byte-compares **every** generated TS, Rust, and LICENSE file — mutating any one fails `npm run check`.
   - Keeps `src/liquid.tsx` WGSL shader completely separate from default generated inputs.
3. **Rust Crate Layout in D0 (Zero `nsh-core` / `nsh-base` runtime deps; NO `#[native_module]`):**
   - `Cargo.toml`:
     - `version = "0.3.2"` (aligned with `nsh.json`).
     - `[dependencies]`: **empty** (pure `std`, `wasm32-unknown-unknown`-compatible, zero QuickJS, zero heavy deps).
     - `[dev-dependencies]`: `serde = { version = "1", features = ["derive"] }`, `serde_json = "1"` (for cross-language fixture verification only).
     - `include = ["/Cargo.toml", "/README.md", "/LICENSE*", "/NOTICE", "/nsh.json", "/data/**/*", "/fixtures/**/*", "/src/**/*"]` (so unpacked `.crate` builds & passes `cargo test` offline without `tools/generate.mjs`).
   - `src/lib.rs` (must contain **NO `#[native_module(...)]` line**):
     - `pub mod assets;` (font metadata/WOFF2 bytes + Lucide icon names/SVG bodies + license notices)
     - `pub mod controls;` (`ControlDefaults`, `CardRadius`, `RadioIndicator`, `StatusColors`, `ProgressColor`, `DarkSelection`, `FontStacks`, `StatusTextClasses` — owned struct, no process-global mutable state)
     - `pub mod themes;` (`DesignStyle` (`Soft`, `Blueprint`, `Studio`, `Lime`), `TokenValue` (`String`/`Number`), `TokenMap` (`BTreeMap`), `DesignTokens` (`theme`, `light`, `dark`), `DesignTheme` (`css_vars`), `merge_tokens(&[DesignTokens])`, `design_theme(style, layers)`, `resolve_appearance(tokens, Scheme::Light | Scheme::Dark)` + `to_css_vars_json()` ready for `nsh_base::Theme::from_json` in D1)
     - `pub mod typography;` (`FACES`, `NATIVE_FONTS`, `CJK_FALLBACK`, `FONT_SANS`, `FONT_MONO`, `TRACKING`, `resolve_font_family(...)`)
     - `mod generated;`
   - Exact `merge_tokens` semantics verified in both languages:
     - For each layer left-to-right: every key present in `layer.theme` first removes that key from accumulated `light` and `dark`; then `layer.theme`, `layer.light`, and `layer.dark` are inserted in order, so a same-layer `light`/`dark` value overrides the same-layer `theme` value while clearing any earlier scheme-specific override.
4. **Shared Cross-Language Fixture (`fixtures/d0-theme-fixtures.json`):**
   - Tested verbatim by `cargo test` AND `examples/gallery` (`nsh test`).
   - Cases: all 4 presets in light & dark; layered `mergeTokens` where later `theme` clears earlier `light`/`dark` AND same-layer `dark` wins; CJK fallback stack preservation & brand switch drop; host extension token (`brand-accent` / `ai-narrative`); runtime theme reset (`setTheme(null)`) verifying mounted input value/focus survives intact.

### 5.2 D1 Native Control & TSX Binding Architecture (#13 — Ready to Launch Immediately After D0)

Once D0 merges and baseline measurements are locked, D1 builds on D0's modules without rewriting them:

1. **`Cargo.toml` additions in D1:**
   ```toml
   [dependencies]
   nsh-core = "0.9"
   nsh-base = { version = "0.9", default-features = false }

   [dev-dependencies]
   nsh-core = { version = "0.9", features = ["declarations"] }
   nsh-engine = { version = "0.9", default-features = false }
   nsh-testing = { version = "0.9", default-features = false }
   serde = { version = "1", features = ["derive"] }
   serde_json = "1"
   ```
   - Keep `nsh-core` free of `shader` and `svg` features by default (optional `liquid` feature later in D5 if Rust liquid glass is added).
   - Verify `cargo tree -e features` has **zero** `nsh-js`, `quickjs*`, `naga`, `ropey`, `syntect`, `vte`, `imara-diff`.

2. **Hybrid `#[native_module("nsh-design/native")]` Registration in `src/lib.rs`:**
   ```rust
   #[native_module("nsh-design/native")]
   fn native(registry: &mut Registry) {
       registry
           .module::<DesignRuntime>()
           .module::<Recipes>()
           .register::<Card>()
           .register::<Badge>()
           .register::<Button>()
           .register::<Text>();
   }
   ```
   - **Flat statements only** so NSH 0.9.0 splits components per-import on `--target web`.
   - **Distinct specifier `"nsh-design/native"`** so `Manifest::read` never rejects a collision with `nsh.json`'s 6 TSX exports.

3. **Shared Recipe Layer (`src/recipes.rs` — single authority for Rust controls, TSX helpers & `gen-ui` host handoff):**
   - `card_variants(variant, size, defaults) -> String`
   - `badge_box(variant)` & `badge_text(variant, defaults, destructive_fg)`
   - `button_variants(variant, size, defaults, material)` & `button_text(variant, size, selected, material, glass_fg, destructive_fg)`
   - Exposed both as plain Rust functions (`nsh_design::card_variants(...)`) AND via `#[module] pub struct Recipes` to TSX (`Recipes.cardVariants(...)`, `Recipes.buttonVariants(...)`, `Recipes.buttonText(...)`), so `src/card.tsx` and `src/button.tsx` delete duplicate class tables and delegate directly to Rust!

4. **Per-Runtime Scoped State (`src/runtime.rs`):**
   - `nsh_core::prelude::global::<ControlDefaults>()` (synced via `DesignRuntime::set_control_defaults(...)` / `control_defaults()`).
   - `nsh_core::prelude::global::<UiStrings>()` (reactive translations).
   - `nsh_core::prelude::global::<FontState>()` (lazy one-time `register_font(WOFF2_BYTES)` per runtime for Inter and JetBrains Mono).
   - Theme application helper for native Rust apps: `apply_design_theme(style, layers)` → `Theme::from_json(&theme.to_css_vars_json())` → `set_tokens(t.into_tokens())` (plus `reset_theme(manifest_tokens)`).

5. **The 4 D1 Controls — Exact Rust vs Thin TSX Ownership Split:**
   - **`Card` (`src/native/card.rs` + thin `src/card.tsx`):**
     - Rust `#[component] Card`: renders `view().app_class(move || card_variants(...)).child(props.children)` + `provide_context(CardSizeCtx(props.size))` so Rust `CardHeader`/`CardTitle`/`CardDescription`/`CardAction`/`CardContent`/`CardFooter` work natively with inherited `CardSize`.
     - Caller `class` passed from TSX or Rust automatically merges *after* `.app_class(...)` via `Core::apply_el_styles`.
     - Thin `src/card.tsx`: wraps native `<NativeCard>` with TSX `<CardSizeContext.Provider>` so TSX `<CardTitle>` keeps reading inherited size, and re-exports `cardVariants` from Rust `Recipes`.
   - **`Badge` (`src/native/badge.rs` + thin `src/badge.tsx`):**
     - Rust `#[component] Badge`: renders pill (`accessible(true)`, optional `label`, `.app_class(move || badge_box(...))`), handles `over_picture` opaque `bg-card` underlay (`test_id` = `<id>-underlay`), provides Rust `Foreground` (`size-3` + variant text color).
     - Thin `src/badge.tsx`: wraps `<NativeBadge>` with TSX `Foreground.Provider` + `renderContent(...)` for mixed TSX `<Icon /> + text` children.
   - **`Button` (`src/native/button.rs` + thin `src/button.tsx`):**
     - Rust `#[component] Button`: wraps `nsh_base::button()`, applies `.app_class(move || button_box(...))`, `.disabled(disabled || loading)`, `.busy(loading)`, `.selected(...)`, `.expanded(...)`, `.has_popup(...)`, `.role(...)`, `.hit_slop(hit_slop_or_default)` (preserving `4 pt` non-desktop default and **`None` for `variant == Overlay`**!), `.glass_tint_color(...)` for native floating glass, emits `ButtonEvent::Press`.
     - Thin `src/button.tsx`: keeps `refraction()` `<Lens />` slot (strictly opt-in via `nsh-design/liquid`, zero `Shader` import in default entry!), `<Spinner />` when `loading`, TSX `Foreground.Provider` + `renderContent(...)`, and `ref` forwarding to the underlying button.
     - Note on `ref` forwarding: verify in D1 whether `ref` on a Rust `#[component]` wrapping `nsh_base::button()` resolves directly to the host root node (in NSH 0.9 `core/components.rs:6`, a component's host node IS the root of its expansion, so `ref` targets the `BaseButton` root directly!).
   - **Font-aware `Text` (`src/native/typography.rs` + thin `src/typography.tsx`):**
     - Rust `#[component] Text` (and builder `nsh_design::text(...)`): inspects class/mono flag, resolves active family via `tokens().font("font-sans" | "font-mono")` + `global::<ControlDefaults>().font_stacks` + bundled Inter/JetBrainsMono CJK fallback stack, lazily triggers per-runtime `register_font(...)` when bundled face is selected, sets `.font_family(...)`, `.font_smoothing(FontSmoothing::Antialiased)`, and `.letter_spacing(px(tracking))` for prose.
     - Thin `src/typography.tsx`: delegates `Text` to native `<NativeText>`, preserves `fonts.sans`, `fonts.mono`, `loadFonts()`, `ensureFonts()`, and keeps `nsh-design/typography`'s unstyled font-aware `Input` distinct from root `Input` (until D2 migrates inputs).

6. **D1 Verification Targets (before expanding to D2):**
   - Native Rust desktop example/gallery + `nsh-testing` headless Rust test suite (Zero QuickJS).
   - `cargo check --target wasm32-unknown-unknown` (and `cargo tree --target wasm32-unknown-unknown`) proving zero QuickJS, zero `naga`, zero `nsh-base` heavy features (`editor`, `highlight`, `plot`, `rich-editor`, `term`).
   - Host-owned `gen-ui#64` style-handoff test fixture: Rust view owning its own `test_id`, `element_ref`, `role`, children, styled solely by `nsh_design::card_variants(...)` via `.app_class(...)` with live theme switch & reset.
   - Fresh vs cached TSX consumer benchmarks (minimal root, `typography`-only, `cardVariants`+`designTheme`, `liquid`) compared directly against D0's 0.3.2 baseline to finalize the Candidate A vs Fallback B packaging decision.

---

## 6. Key Risks & Mitigations

1. **`specifier_of` raw-text scan trap (`rust_app.rs:2247`):** Do not write `#[native_module("...")]` anywhere in `src/lib.rs` in D0, and do not try to gate it behind `#[cfg(feature = ...)]` in D1 — `nsh-cli` ignores `#[cfg]` during manifest discovery.
2. **Prebuilt host loss for TSX consumers in D1:** Adding `#[native_module("nsh-design/native")]` makes every TSX consumer of `nsh-design` (including `nsh-dev-ui` and `gen-ui` tests) require `cargo`/`rustc` and compile a shared `~/.nsh/builds/<hash>` workspace. Measure and review this explicitly at D1 before switching defaults.
3. **`nsh-base` default-features leak:** Always specify `nsh-base = { version = "0.9", default-features = false }` in `nsh-design/Cargo.toml` and verify via `cargo tree -e features`.
4. **Windows Narrator backdrop regression (`byok-sdk#2516`):** In D4, keep `ModalLayer`'s custom `accessibilityElementsHidden` + `focusable={false}` scrim over `nsh_base::dialog()` rather than switching to `nsh_base`'s built-in `backdropClass` or `nsh_base::Sheet` backdrop unless upstream NSH fixes backdrop accessibility.
5. **Dual-graph context isolation:** Never rely on Rust `provide_context` to reach TSX `context()` consumers (or vice versa). Keep shared mutable state (`ControlDefaults`, `UiStrings`, `overlayOpen`) in Rust `global::<T>()` bridged through a `#[module]`, and keep JSX context providers (`CardSizeContext`, `Foreground`) in thin TSX adapters while Rust compound controls use Rust `provide_context`.
6. **Shader opt-in isolation:** `nsh-cli` enables the `shader` native feature whenever a bundle statically reaches `Shader` or Rust code spells `gpu_view`/`Shader` (`rust_app.rs:344` `rust_code_use` scans `.rs` files for `gpu_view`!). Keep the WGSL lens shader strictly out of default Rust modules and default TSX entries (`nsh-design/liquid` only).
