# Proposal for shared Rust and TSX controls

[Migration tracker](https://github.com/aimpact-inc/nsh-design/issues/11) · [Current public API](../README.md#what-belongs-here) · [Baseline 0.3.2](https://github.com/aimpact-inc/nsh-design/tree/d764f8d2da8cbe19d0d55c240b17502075b8c0c2)

Start with one card containing a badge, a button and text. A Rust app should be able to
render it on desktop and the web without embedding QuickJS. A TSX app should be able to
keep its existing imports, children and brand. Both should get the same sizes, colors,
interaction defaults and accessibility behavior.

The [current crate](../src/lib.rs) packages a TSX library. This proposal leaves 0.3.2
unchanged. The first implementation decision is whether a packaged Rust control can
satisfy both consumers at an acceptable build cost. Measure that before migrating forms.

## Who owns each decision

| Owner | Responsibility |
| --- | --- |
| NSH core and base | Native rendering, focus, input, accessibility primitives, keyboard handling and platform services |
| NSH Design | Presets, typography, asset selection, control variants, touch defaults, labels, layout and composition behavior |
| Rust control | Implement each migrated control once on NSH primitives and expose its Rust API and NSH declarations |
| TSX entry | Preserve public names, pass props and events, compose JSX children and expose class helpers to host views |
| App | Install a theme, supply localized strings, choose brand and density, own business state and actions |
| Catalog or domain library | Interpret its protocol, bind data, decide which blocks to show and render domain content |

Dependencies point from the app to its chosen libraries. NSH Design depends only on the
primitives and assets it needs. It should build with no catalog, application or finance
package installed. A native app can call the Rust controls directly. A TSX app reaches the
same controls through NSH. Neither path needs a second control renderer.

## One card, two integration paths

1. A kit user renders `Card` with `CardHeader`, `CardTitle`, a badge and a button.
   Keep the current size context, label foreground, title wrapping and icon ordering.
   The TSX adapter may own the JSX arrangement. It reads the shared size and variant
   definitions used by the native control.
2. A catalog host already has a view with a ref, accessibility role and test ID. It
   obtains a style recipe and passes it at registration. The catalog keeps that view,
   its children and its event handlers. The same recipe must work without instantiating
   a second card or adding a wrapper.

The second path already exists in the [standard catalog](https://github.com/aimpact-inc/gen-ui/pull/58)
and [finance catalog](https://github.com/aimpact-inc/fin-ui/pull/81). A TSX host can use
`cardVariants({ size: "sm", variant: "muted" })` as its `cardClass`. Omit the override
to use the catalog's own appearance. Keep all style input under the host's control.

[gen-ui's Rust renderer](https://github.com/aimpact-inc/gen-ui/issues/64) can proceed
independently. Keep its dependency tree free of NSH Design. A host that uses both packages
can translate a recipe into the renderer's supported style or class input. Prove that
handoff in a consumer fixture. This plan leaves the renderer's Rust API to its maintainers.
The [developer kit](https://github.com/aimpact-inc/nsh-dev-ui/pull/2) remains a TSX consumer.

## Shared data and runtime state

- **Design data.** Keep one editable definition for the four presets, shared variant
  values and asset selections. Extend [the existing generator](../tools/generate.mjs)
  where generation helps. Check in the projections needed for offline installation.
  Keep font and icon licenses alongside the shipped assets.
- **Theme resolution.** Preserve [layer order](../src/themes.ts). A later common token
  clears earlier light and dark overrides for that key. An appearance-specific value in
  that same later layer then wins. Test that case with a host extension, a CJK font
  fallback list and a reset to the app manifest.
- **Runtime scope.** Preserve [control defaults](../src/controls.ts) and live translations
  per app runtime. Rust consumers should own equivalent scoped settings. Avoid
  process-global mutable defaults. Changing brand must leave a mounted field's edit,
  focus and selection intact.
- **Recipes.** Share variant and size decisions between each control and its helpers.
  Keep `cn` as TSX composition. Append caller layout classes in the current order.
  Test the resolved result under both color schemes, including hover and disabled states.
- **Stateful controls.** NSH handles native behavior. Keep one owner for each local
  selection and each open overlay. The host retains a controlled value. Preserve
  callbacks exactly once per interaction, including dismissal and unmount.

## Work order

| Phase | Deliverable | Evidence before expanding |
| --- | --- | --- |
| [D0](https://github.com/aimpact-inc/nsh-design/issues/12) | Share design data and capture the 0.3.2 baseline | Preset and asset checks, current API fixtures, cold and warm build measurements |
| [D1](https://github.com/aimpact-inc/nsh-design/issues/13) | Card, Badge, Button and font-aware Text in Rust and TSX | Installed consumer comparison, native desktop and wasm32 checks, explicit packaging decision |
| [D2](https://github.com/aimpact-inc/nsh-design/issues/14) | Fields, choices, switches and progress | Focus, input method composition, event and phone checks |
| [D3](https://github.com/aimpact-inc/nsh-design/issues/15) | Select, Tabs, Tooltip and Separator | Keyboard and pointer parity, stable child identity and selection |
| [D4](https://github.com/aimpact-inc/nsh-design/issues/16) | Dialogs, sheets, menus, popovers and toasts | Nested dismissal, focus restoration, safe areas and live labels |
| [D5](https://github.com/aimpact-inc/nsh-design/issues/17) | Audit effects, remaining exports and release readiness | Feature and dependency inspection, downstream results and upgrade instructions |

The tracker holds status and evidence. Keep each implementation PR small enough to switch
one control or a tightly coupled group. Remove the superseded implementation when its
public export switches. Retain a TSX composition when it still owns distinct JSX behavior.

## D1 packaging decision

Prefer one versioned `nsh-design` package with native controls and thin TSX entries.
Preserve the root, `/icons`, `/typography`, `/themes`, `/motion` and `/liquid` imports.
The root styled `Input` and typography's font-aware `Input` have different contracts.

Build the same small app against 0.3.2 and the candidate on the same machine and NSH
version. Include a fresh TSX consumer that currently uses prebuilt hosts. Record the
commands, target, toolchain, extra build prerequisites, clean and warm elapsed times,
release size, wasm32 size and resolved Cargo features. Compare text only, ordinary
controls and explicit liquid glass. Check whether importing a helper alone changes
the toolchain required by that consumer.

If package resolution breaks existing imports, the native build pulls in QuickJS, or
opt-in features reach the default build, keep the public entry on its last working
implementation while fixing the prototype. If native compilation becomes necessary
for existing TSX consumers, document the measured cost and proposed version transition
for review before changing defaults. Do not ship a permanent runtime selector.

## Verification and rollout

Start with [current CI](../.github/workflows/ci.yml) and the
[gallery checks](../README.md#verify-a-change). Add Rust tests and a native consumer
when the implementation lands. Capture real target coverage separately from headless
results.

| Surface | Regression to catch |
| --- | --- |
| Shared appearance | Exercise Soft, Blueprint, Studio and Lime in both schemes. Retain the gallery's 4.5 to 1 contrast checks for normal text and test live brand changes. |
| Interaction | Check keyboard focus, labels, disabled presses, one change per gesture, nested Escape handling and focus return. |
| Phones | Preserve 44 pt iOS and 48 dp Android selection rows, the 4 pt default button hit extension, exact overlay bounds and safe areas on a 375 pt layout. |
| Assets and effects | Keep font registration scoped, retain the icon cache, honor reduced motion and zero blur, and keep the shader behind the liquid entry. |
| Consumers | Exercise Rust desktop and wasm32, TSX desktop and phone, direct plus transitive developer-kit imports, and standalone and styled catalog hosts. |

For every release that changes installed code, align the versions in
[Cargo.toml](../Cargo.toml) and [nsh.json](../nsh.json). Inspect the package contents and
generated declarations. Test the unpacked crate, a clean Git install and an upgrade with
the previous version cached. Verify the resolved revision and lockfile. Publish the
migration notes and remaining platform gaps with the results.

If a consumer regresses, restore its last verified package pin and lockfile together.
Revert the affected control change in a follow-up PR and use a fresh version for a
corrected package. Keep implementation progress in the tracker until the consumer checks
pass.
