# Proposal for shared Rust and TSX controls

[Migration tracker](https://github.com/aimpact-inc/nsh-design/issues/11) · [Current public API](../README.md#what-belongs-here) · [Baseline 0.3.2](https://github.com/aimpact-inc/nsh-design/tree/d764f8d2da8cbe19d0d55c240b17502075b8c0c2)

Start with one card containing a badge, a button, an icon and text. A Rust app should be able
to render it on desktop and the web without embedding QuickJS. A TSX app should be able to
keep its existing imports, children and brand. Both should get the same sizes, colors,
interaction defaults and accessibility behavior.

The [current crate](../src/lib.rs) packages a pure TSX `nshm`. This proposal leaves 0.3.2
unchanged. The first implementation decision is how a Rust-backed `nshm` satisfies both
consumers under NSH 0.9.0's actual packaging, toolchain and OTA rules before expanding to
forms.

## Who owns each decision

| Owner | Responsibility |
| --- | --- |
| NSH core and base | Native rendering, focus, input, accessibility primitives, keyboard handling and platform services |
| NSH Design | Presets, typography, asset selection, control variants, touch defaults, labels, layout and composition behavior |
| Rust control | Implement each migrated control once on NSH primitives (`nsh-core`, `nsh-base`) and expose both its Rust builder API and its `#[native_module]` declarations |
| TSX entry | Preserve public names and subpath exports, pass props and events, compose JSX children and contexts (`Foreground`, `CardSizeContext`, `TabsContext`, `DialogContext`), and expose Tailwind class helpers to host views |
| App | Install a theme, supply localized strings, choose brand and density, own business state and actions |
| Catalog or domain library | Interpret its protocol, bind data, decide which blocks to show and render domain content |

Dependencies point from the app to its chosen libraries. NSH Design depends only on the
primitives and assets it needs (`nsh-core = "0.9"` and
`nsh-base = { version = "0.9", default-features = false }`). It must build with no catalog,
application or finance package installed. A native app calls the Rust controls directly. A
TSX app reaches the same controls through NSH. Neither path needs a second control renderer.

## Integration paths and ecosystem boundaries

1. **Direct kit usage (Rust or TSX).** A kit user renders `Card` with `CardHeader`,
   `CardTitle`, `Badge`, `Icon` and `Button`. Keep the current size context, label
   foreground, title wrapping and icon ordering. The TSX adapter may own the JSX
   arrangement, while reading the shared size and variant definitions used by the native
   control.
2. **TSX catalog host recipe injection.** A TSX catalog host already owns a view with a ref,
   accessibility role and test ID. It obtains a Tailwind class recipe such as
   `cardVariants({ size: "xs", variant: "muted" })` and passes it as `cardClass` at
   registration (existing paths in [gen-ui PR #58](https://github.com/aimpact-inc/gen-ui/pull/58)
   and [fin-ui PR #81](https://github.com/aimpact-inc/fin-ui/pull/81)). Omit the override to
   use the catalog's own appearance.
3. **Optional pure-Rust convergence (`gen-ui #64`, `fin-ui #88`).**
   [gen-ui's Rust renderer](https://github.com/aimpact-inc/gen-ui/issues/64) and
   [fin-ui's Rust base integration](https://github.com/aimpact-inc/fin-ui/issues/88) can
   proceed in parallel with zero mandatory dependency on NSH Design. To converge cleanly
   without duplicating generic controls in Rust:
   - Expose typed Rust style recipes (e.g. `card_style`, `badge_style`, `button_style`) and
     composable Rust builders (returning `nsh_base` / `nsh_core` elements) alongside the TSX
     class helpers so Rust hosts and optional Cargo feature integrations in `gen-ui-nsh`
     (D0–D2 controls: `Card`, `Badge`, `Button`, `Text`, `Input`, `Checkbox`, `Switch`,
     `RadioGroup`, `Progress`) and `fin-ui` (`Card`, `Badge`, plus D3 `Tabs` for segmented
     controls) do not have to parse Tailwind strings.
   - `nsh-design` does **not** own a domain `Table` component; table layout stays in
     `fin-ui` and `gen-ui` catalogs.
   - [nsh-dev-ui](https://github.com/aimpact-inc/nsh-dev-ui/issues/10) stays TSX-first and
     consumes `nsh-design` directly (including `IconButton`, `Meter`, `Switch`, `Icon`,
     `Text`, `Input`, `ensureFonts`, `motion`, and `themes`).
   - Related ecosystem tracks: [gen-ui #61](https://github.com/aimpact-inc/gen-ui/issues/61),
     [fin-ui #87](https://github.com/aimpact-inc/fin-ui/issues/87),
     [nsh-dev-ui #10](https://github.com/aimpact-inc/nsh-dev-ui/issues/10) and
     [byok-sdk #3224](https://github.com/aimpact-inc/byok-sdk/issues/3224).

## Shared data, runtime state and Rust/TSX bridges

- **Design data and variant specs.** Keep one editable definition for the four presets,
  shared variant/size specifications and asset selections. Extend
  [the existing generator](../tools/generate.mjs) where generation helps. Check in the
  projections needed for offline installation and update `Cargo.toml` `include` accordingly.
  Keep font and icon licenses alongside the shipped assets. For Rust, embed raw `.woff2`
  bytes (~87 KB for Inter + JetBrains Mono) directly rather than base64 strings (~116 KB),
  and keep optional asset/effect features (`fonts`, `icons`, `liquid`) inspectable so minimal
  `wasm32` apps avoid paying for unused assets.
- **Typed Rust styles vs TSX Tailwind recipes.** In NSH 0.9.0, Rust components use typed
  `Style` builders (`nsh_core`) and `nsh_base::theme()`, not Tailwind class strings, whereas
  public TSX helpers (`cardVariants`, `buttonVariants`, `buttonText`, `fieldFrame`,
  `popupSurface`, `popupItem`) return Tailwind class strings. Drive both projections from
  one shared variant/size spec and verify computed-style parity (colors, radii, padding,
  heights, hover and disabled states) across light and dark schemes. Keep `cn` as TSX
  composition and append caller layout classes via `.app_class(...)` in the current order.
- **Theme resolution and manifest reset.** Preserve [layer order](../src/themes.ts): a later
  common token clears earlier light and dark overrides for that key, and an
  appearance-specific value in that same later layer then wins. Reuse `nsh_base::theme`
  parsing for `var(--...)` and `color-mix(...)` in Rust rather than building a second CSS
  color parser. Because `nsh_core::set_tokens` has no built-in equivalent to TSX's
  `setTheme(null)` (`built_theme` lives in `nsh-js`), capture the initial `tokens()`
  snapshot in per-engine state before the first override so Rust exposes an explicit
  `reset_theme()` that matches `setTheme(null)`. Test with a host extension, a CJK font
  fallback list and a live reset.
- **Runtime scope.** Preserve [control defaults](../src/controls.ts), live translations
  (`UiStrings`), theme snapshot and overlay count per engine runtime using
  `nsh_core::global::<T>()` in Rust and per-runtime signals in TSX. Never use process-global
  mutable statics. Changing brand must leave a mounted field's edit, focus and selection
  intact.
- **Cross-boundary Context and JSX children.** In NSH 0.9.0, TSX `context()` (`nsh-js`) and
  Rust `provide_context()`/`use_context()` (`nsh-core`) do not cross the JS/Rust boundary,
  and Rust `Prop<Children>` does not wrap bare JSX text nodes in `<Text>`. Therefore:
  - Rust controls rely on NSH's native text-style inheritance and `svg` `currentColor` (so
    Rust `Icon` follows its enclosing control automatically, matching `nsh-omarchy`).
  - Thin TSX wrappers keep `Foreground.Provider` (a public export tested in
    `controls.test.tsx`), `CardSizeContext`, `TabsContext`, `DialogContext` and
    `renderContent` so `<Button><Icon name="check" />Add</Button>` and custom children reading
    `Foreground()` keep exact 0.3.2 behavior.
- **Floating button refraction hook.** Today `Button(variant="floating")` mounts the optional
  WGSL lens inside the button through [refraction.ts](../src/refraction.ts) without
  importing [liquid.tsx](../src/liquid.tsx). D1's Rust `Button` must provide an explicit
  backdrop/decoration slot (or keep the refraction layer hook in the thin TSX `Button`
  wrapper) so `examples/gallery/material.test.tsx` (`lens.fixture.tsx`) remains green at D1
  cutover while keeping `Shader` strictly opt-in.
- **Stateful controls and modal accessibility.** NSH handles native behavior. Keep one
  owner for each local selection and each open overlay so Rust and TSX never double-count
  `overlayOpen()`. Preserve callbacks exactly once per interaction, including dismissal and
  unmount. In D4, preserve [modal.tsx](../src/modal.tsx)'s hidden, non-focusable scrim
  backdrop workaround (`byok-sdk#2516`) so Windows UI Automation / Narrator never lands on
  an unnamed focusable backdrop button.

## Export ownership and work order

Every public entry in [nsh.json](../nsh.json) and every module in [src/index.ts](../src/index.ts)
is accounted for below so no control is left unclassified until release:

| Phase | Migrated to Rust (`#[native_module]` + Rust builders) | Thin TSX composition / helpers kept at boundary | Evidence before expanding |
| --- | --- | --- | --- |
| [D0](https://github.com/aimpact-inc/nsh-design/issues/12) | Shared preset/token/variant data contract, raw `.woff2` & Lucide inputs, Rust theme/defaults/reset foundation | `designTheme`, `mergeTokens`, `colorToken`, `glassTokens`, `glassMaterial`, `setControlDefaults` | Baseline recorded in `docs/evidence/d0-baseline-0.3.2.md`, preset/asset checks, dual-language token fixtures |
| [D1](https://github.com/aimpact-inc/nsh-design/issues/13) | `Card`, `Badge`, `StatusIcon`, `Button` (with floating decoration slot), `Icon` (`nsh-design/icons`), `Spinner`, font-aware `Text` for Rust callers | `nsh-design/typography` `Text`, `CardHeader`/`Title`/`Description`/`Action`/`Content`/`Footer`, `cardVariants`, `buttonVariants`, `buttonText`, `Foreground`, `renderContent`, `loadFonts`/`ensureFonts`/`fonts` | Installed consumer comparison against D0, desktop + `wasm32` checks, `cargo tree` gate, explicit packaging decision |
| [D2](https://github.com/aimpact-inc/nsh-design/issues/14) | Root styled `Input`, font-aware `TypographyInput` for Rust callers, `Textarea`, `Checkbox`, `RadioGroup`/`RadioGroupItem`, `Switch`, `Progress`, `ProgressSegments`, `Meter`, `Label`, `Alert`, `Avatar`, `Kbd`, `Skeleton` | `nsh-design/typography` `Input`, `fieldFrame`, `fieldText`, `Field*`, `InputGroup*`, `AlertTitle`/`Description` | Focus, IME composition, single-delivery events, phone row sizes, `dev-ui` re-export parity (`Meter`, `Switch`) |
| [D3](https://github.com/aimpact-inc/nsh-design/issues/15) | `Select`, `Tabs`/`TabsList`/`TabsTrigger`/`TabsContent`, `Tooltip`, `Separator`, `Toggle`/`ToggleGroup`, `Collapsible`, `IconButton`, `ResizablePanelGroup`/`ResizablePanel`, `ScrollArea` | `CollapsibleTrigger`, `scrollbarTheme`, pure-layout JSX composites (`Item*`, `Empty*`, `Sidebar*` kept thin over shared recipes & Rust atoms) | Pointer/keyboard parity, typeahead, grouped select titles, `dev-ui` `IconButton` parity, generated `.d.ts` check |
| [D4](https://github.com/aimpact-inc/nsh-design/issues/16) | Shared overlay tracking (`overlayOpen`), modal backdrop layer (preserving `byok-sdk#2516`), `Dialog`, `showAlertDialog`, `Sheet`, `Popover`, `DropdownMenu*`, `ContextMenu*`, `HoverCard`, `Toaster`/`Toast` | `DialogHeader`/`Title`/`Description`/`Footer`/`Body`, `SheetHeader`/`Title`/`Description`/`Content`/`Footer`, `popupSurface`, `popupItem` | Nested Escape order, focus restoration, Windows UIA backdrop policy, 375 pt safe areas, live `UiStrings` |
| [D5](https://github.com/aimpact-inc/nsh-design/issues/17) | Optional Cargo features audit (`fonts`, `icons`, default-off `liquid` if exposed to Rust), feature hygiene & release readiness | `nsh-design/liquid` (`liquidGlassTokens`, `canRefract`), `nsh-design/motion` (`motion`, `dialogAnimation`), `cn`, `focusRing`, `focusWithinRing`, `setUiStrings`/`uiStrings` | Final feature graph, bundle/build deltas vs D0, downstream verification across Rust + TSX + `dev-ui` + catalogs, `0.4.0` release & rollback notes |

In TSX, `nsh-design/typography` `Text` and `Input` render the NSH host elements with the shared
font styles. Their types accept every host prop, and a native component receives only its declared
props and `ComponentHostProps`, so it would drop presses, gestures and key events without an error.

The tracker holds status and evidence. Keep each implementation PR small enough to switch
one control or a tightly coupled group. Remove the superseded TSX implementation when its
public export switches, while retaining thin TSX wrappers that own distinct JSX behavior.

## NSH 0.9.0 packaging constraints and D1 decision

NSH 0.9.0 enforces concrete rules on hybrid Rust + TSX `nshm` packages
(`crates/nsh-cli/src/nshm/manifest.rs` and `website/docs/nshm.md`):

1. **No specifier collision between `nsh.json` and `#[native_module]`.** `Manifest::finish`
   rejects any `nsh.json` `"exports"` key that matches the crate's `#[native_module("...")]`
   specifier. To keep `"nsh-design": "./src/index.ts"` plus `/icons`, `/typography`,
   `/themes`, `/motion` and `/liquid` as the six public TSX entrypoints, the Rust crate must
   declare a distinct native specifier such as `#[native_module("nsh-design/native")]`.
2. **Linking Rust changes every TSX consumer's toolchain and OTA model.** In 0.3.2,
   `src/lib.rs` registers no `#[native_module]`, so NSH classifies `nsh-design` as a pure
   TSX `nshm` that builds with prebuilt hosts and ships inside `.nshpkg` OTA bundles. As
   soon as `nsh-design` registers any non-empty `#[native_module]`, NSH links the Rust crate
   for **every** app that depends on `nsh-design` (directly or transitively via `dev-ui`),
   even if the app only imports `nsh-design/themes` or `cardVariants`. Those apps then
   require a Rust toolchain in dev/CI and cannot deliver updates to migrated Rust controls
   through JS-only OTA bundles.
3. **Semver transition (`0.4.0`).** Existing consumers such as `nsh-dev-ui` depend on
   `nsh-design` with `"^0.3.0"`. Introducing native Rust compilation requirements is a
   breaking build change under 0.x semver and must ship as **`0.4.0`** (never `0.3.x`), so
   existing `0.3.x` TSX-only apps do not unexpectedly pull a Rust-requiring package on
   `nsh update`.
4. **Web per-component tree-shaking.** NSH 0.9.0 splits unused Rust components out of web
   bundles only when `#[native_module("nsh-design/native")]` registers each component as a
   flat, top-level `registry.register::<...>()` statement (never inside helper functions,
   loops or `cfg` blocks). Follow that flat registration layout from D1 onward.
5. **Minimal `nsh-base` features and scanner hygiene.** Always depend on
   `nsh-base = { version = "0.9", default-features = false }` (never default features, which
   pull in `editor`, `highlight`, `plot`, `rich-editor` and `term`). Also note that NSH
   0.9.0's `rust_code_features` scans `.rs` source files in local path dependencies for
   substrings (`shader`, `plot`, `chart`, `terminal`, `editor`, `markdown`, `math`), so D0/D1
   must measure both path and unpacked/published crate installs and guard the resolved
   dependency tree in CI with `cargo tree`.

### D1 packaging options to decide with measured evidence

Build the same small consumer app against 0.3.2 and the D1 candidate on the same machine and
NSH version, comparing text-only, ordinary controls and explicit `nsh-design/liquid` apps.
Record commands, target, toolchain, clean/warm build times, release binary size, `wasm32`
size, resolved Cargo features and OTA/CI impact, then make an explicit choice before D2:

- **Option A (Preferred default): Single hybrid `nsh-design` `0.4.0` package** with
  `#[native_module("nsh-design/native")]` and the six preserved `nsh.json` TSX exports.
  Accepts that all `nsh-design >=0.4.0` consumers use the Rust toolchain (with `~/.nsh/builds`
  shared caching) and ship Rust controls in native binaries rather than JS-only OTA.
- **Option B (Split fallback if Option A's cost is rejected):** Keep a pure-TSX token/recipe
  helper package (no `#[native_module]`) for consumers that only need themes/recipes without
  a Rust toolchain, while shipping the native controls in a sibling Rust `nshm`.

If package resolution breaks any of the six imports (including the distinct root styled
`Input` vs typography's font-aware `Input`), pulls QuickJS into a Rust-only `wasm32` build,
leaks `nsh-base` optional features or `shader` into default builds, or regresses
`material.test.tsx`, keep the public entry on its last working implementation while fixing
the prototype. Do not ship a permanent runtime selector.

## Verification and rollout

Start with [current CI](../.github/workflows/ci.yml) and the
[gallery checks](../README.md#verify-a-change). Add Rust unit/headless tests (`cargo test`),
a `wasm32-unknown-unknown` build check, a `cargo tree` feature hygiene guard, and a pure-Rust
consumer gallery when D1 lands. Capture real target coverage separately from headless
results.

| Surface | Regression to catch |
| --- | --- |
| Shared appearance | Exercise Soft, Blueprint, Studio and Lime in both schemes. Retain the gallery's 4.5 to 1 contrast checks for normal text and test live brand changes and manifest reset. |
| Interaction | Check keyboard focus, labels, disabled presses, one change per gesture, nested Escape handling, Windows UIA backdrop hiding (`byok-sdk#2516`) and focus return. |
| Phones | Preserve 44 pt iOS and 48 dp Android selection rows, the 4 pt default button hit extension (with `overlay` exact bounds), and safe areas on a 375 pt layout. |
| Assets and effects | Keep font registration scoped, retain the icon cache, honor reduced motion and zero blur, enforce `nsh-base default-features = false`, and keep `Shader` behind `nsh-design/liquid` / opt-in Cargo feature. |
| Consumers | Exercise Rust desktop and `wasm32` (Zero QuickJS), TSX desktop and phone, direct plus transitive `dev-ui` imports (`IconButton`, `Meter`, `Switch`, `ensureFonts`), and standalone plus styled catalog hosts (`gen-ui #64`, `fin-ui #88`). |

For every release that changes installed code, align the versions in
[Cargo.toml](../Cargo.toml) and [nsh.json](../nsh.json). Inspect the unpacked crate contents
and generated `.d.ts` declarations. Test a clean Git/crate install and an upgrade with the
previous version cached (avoiding NSH 0.9.0's version-keyed cache reuse). Verify the
resolved revision and lockfile. Publish the `0.4.0` migration notes, toolchain/OTA changes
and remaining platform gaps with the results.

To publish the crate, push the tag `v<version>` of a commit on `main`.
[publish.yml](../.github/workflows/publish.yml) runs CI on it, uploads it to crates.io and
checks that the crate there was built from the tagged commit. Write the GitHub release after
that.

If a consumer regresses, restore its last verified package pin and lockfile together.
Revert the affected control change in a follow-up PR and use a fresh version for a
corrected package. Keep implementation progress in the tracker until the consumer checks
pass.
