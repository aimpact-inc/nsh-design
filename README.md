# NSH Design

Rust and TSX controls, typography, icons and color themes for [NSH](https://github.com/longbridge/nsh) 0.12.
Use the controls on their own or together with [NSH Dev UI](https://github.com/aimpact-inc/nsh-dev-ui)
for developer tools, workflows and whiteboards. NSH supplies the native primitives. The controls
require no React dependency or network service.

![NSH Design gallery with buttons, fields, selection controls, status, progress and a dialog](docs/gallery.png)

## Try the gallery

Open it [in the browser](https://aimpact-inc.github.io/nsh-gallery/#design), or run it yourself:

With the NSH 0.12.0 CLI and a checkout of this repository, run the [gallery](examples/gallery/App.tsx).

```sh
cd examples/gallery
nsh run
```

Edit the form, preview an invitation, or open a control's TSX with the code button.
**Icons** searches 202 Lucide vectors and copies a sized TSX snippet.
**Typography** shows Chinese and Latin text, tabular numbers and code.
**Glass** compares an opaque button, the platform material and a tunable lens over a striped background.
The theme menu switches between Soft, Blueprint, Studio, Lime and [Grove](examples/gallery/brands.ts).
Grove lives in the example app. All five choices support light and dark mode.

The existing pure-Rust control gallery also has an NSH CLI entrypoint:

```sh
cd examples/gallery-rs
nsh run
# or run in a browser
nsh run --target web
```

It mounts the already-tested Rust `App` from `src/lib.rs` using NSH's generated
Rust runner, without QuickJS and without a second set of design controls.
The two gallery apps are consumer examples of the same controls; they are not
identical screens. See [NSH's Rust app structure](https://github.com/longbridge/nsh/blob/v0.12.0/website/docs/rust.md#an-app-written-in-rust).

## Use in an app

From the app directory, install a sibling checkout with `nsh add --path ../nsh-design`.
For a reproducible Git dependency, set `REV` to the full commit you reviewed and commit
both `nsh.json` and `nsh.lock`.

```sh
nsh add nsh-design
# Or a Git commit you reviewed
nsh add github:aimpact-inc/nsh-design --rev "$REV"
nsh check
```

Versions up to 0.4.0 also need `"allowImportingTsExtensions": true` in the `compilerOptions` of your `tsconfig.json`.
A minimal app can use its existing theme and system fonts.

```tsx
import { mount, signal, View } from "nsh";
import { Button, Card, Icon, Switch } from "nsh-design";

mount(() => {
  const sync = signal(false);
  return (
    <View class="flex-1 bg-background p-6">
      <Card size="sm">
        <Switch label="Auto sync" checked={sync()} onChange={sync.set} />
        <Button onPress={() => sync.set(true)} disabled={sync()}>
          <Icon name="cloud-upload" />Enable sync
        </Button>
      </Card>
    </View>
  );
});
```

### Packaging and toolchain (`>=0.4.0`)

Starting with **`0.4.0`**, `nsh-design` is a Rust-first hybrid package (`#[native_module("nsh-design/native")]`)
serving both pure-Rust apps (see [examples/gallery-rs](examples/gallery-rs)) and TSX apps through
the six `nsh.json` entrypoints.

- **Rust toolchain required for TSX consumers:** Every direct or transitive TSX consumer of
  `nsh-design >=0.4.0` needs `cargo` and `rustc` (edition 2024) on `PATH` for `nsh check`,
  `nsh test`, `nsh build`, and `nsh package` (plus `wasm32-unknown-unknown`, `clang`, and
  `llvm-ar` (`llvm`) on Linux for `--target web` (`zstd-sys`), and GTK4/glib/WebKitGTK dev
  headers for `--target linux`).
- **Cache `~/.nsh/builds` in CI:** First-time builds compile the shared native workspace in
  `~/.nsh/builds`; caching `~/.nsh/builds` (alongside Cargo's cache) in CI amortizes the cold
  compile and keeps subsequent warm builds fast.
- **OTA updates (NSH 0.12):** A TSX app can ship new composition, application logic,
  styles and imported images or fonts as a signed `.nshpkg`, even when it uses
  `nsh-design` native controls. The installed shell must already link compatible
  native modules and runtime parts. Rust control implementations, new native API
  requirements, Cargo features (including `kubai`), runtime changes and newly
  required platform capabilities need a new app build. Pure-Rust entrypoints are
  native code, not TSX packages. See [NSH OTA updates](https://github.com/longbridge/nsh/blob/v0.12.0/website/docs/ota-updates.md)
  and [native package requirements](https://github.com/longbridge/nsh/blob/v0.12.0/website/docs/signed-packages.md#native-code-a-package-needs).
  For reproducible updates, build against the installed shell's locked native
  dependencies. A compatible newer shell can also run such a package; do not
  change a native dependency in place under the same version.
- **`0.3.x` compatibility:** `0.3.2` remains untouched as a pure-TSX package with no Rust
  requirement for existing `^0.3` consumers (such as `nsh-dev-ui`).

### Rehearse a TSX-only update (macOS)

This is a local consumer rehearsal using [the existing TSX gallery](examples/gallery),
not a second implementation of the controls. In a disposable checkout, use the
NSH 0.12.0 CLI and leave the gallery's `nsh.lock`, Rust source and Cargo features
unchanged throughout. The build requires the normal macOS NSH prerequisites.
No production keys, feed or release are needed.

```sh
cd examples/gallery
keys="$(mktemp -d)"
id=io.aimpact.nshdesign.otaprobe
nsh keygen "$keys/root"
nsh keygen "$keys/release"
nsh keygen "$keys/update"
nsh certify --root "$keys/root.secret" --key "$keys/release.pub" --apps "$id" -o "$keys/release.cert"

jq --arg id "$id" --arg root "$(cat "$keys/root.pub")" \
  --arg update "$(cat "$keys/update.pub")" \
  '.id = $id | .name = "NSH Design OTA Probe" | .version = "1.0.0" | .build = 1 |
   .updater = {publicKey: $update, packages: {roots: [$root], source: "runtime"}}' \
  nsh.json > "$keys/nsh.json"
mv "$keys/nsh.json" nsh.json
nsh package --target macos
```

Install and launch the resulting test app, check its title and interact with a
native control, then quit it. Change only the visible `NSH Design` text in
`App.tsx` (the node with `testID="brand"`) to `NSH Design OTA`; keep the same app
manifest except for the new release version and build:

```sh
jq '.version = "1.0.1" | .build = 2' nsh.json > "$keys/nsh.json"
mv "$keys/nsh.json" nsh.json
nsh publish --key "$keys/release.secret" --cert "$keys/release.cert" -o "$keys/next.nshpkg"
nsh verify "$keys/next.nshpkg" --root "$keys/root.pub"
mkdir -p "$keys/dist"
nsh update-manifest --package "$keys/next.nshpkg" --key "$keys/update.secret" -o "$keys/dist"
jq '.package | {version, build, minRuntime, requires, parts}' "$keys/dist/latest.json"

updates="$HOME/Library/Application Support/$id/updates"
mkdir -p "$updates"
cp "$keys/next.nshpkg" "$updates/next.nshpkg"
```

Open the *same installed app* again without rebuilding it. The expected result
is the new title, with the native controls still working. Leave it running
for at least ten seconds past the first frame; `$updates/current.nshpkg` should
then exist. To read both build numbers in the gallery, import
`runningPackage` and `shellInfo` from `nsh/updater` when making the TSX-only
change, and include `runningPackage()?.build` and `shellInfo().build` in the
updated title. Expect 2 and 1 respectively. `nsh verify` checks the signature, not whether an installed
shell satisfies every native requirement; the manifest and the actual launch
are separate evidence. If the runtime or native module differs, use a new
app build or publish against the installed app's matching lockfile. See the
[official local OTA procedure](https://github.com/longbridge/nsh/blob/v0.12.0/website/docs/ota-updates.md#try-it-locally).
This rehearsal covers a macOS TSX consumer only, not a physical-device or
production release check.

## What belongs here

| Entry | Use |
| --- | --- |
| [`nsh-design`](src/index.ts) | Controls, `Icon`, layout helpers, class recipes, control defaults and translations |
| [`nsh-design/icons`](src/icon.tsx) | `Icon`, `IconName` and `iconNames()` for a picker |
| [`nsh-design/typography`](src/typography.tsx) | Font-aware `Text` and native `Input`, `fonts.sans`, `fonts.mono`, `loadFonts()` |
| [`nsh-design/themes`](src/themes.ts) | `designTheme`, `mergeTokens`, `colorToken`, `glassTokens`, `glassMaterial`, `DesignTokens` and `DesignStyle` |
| [`nsh-design/motion`](src/motion.ts) | `motion` and `dialogAnimation()` with reduced-motion behavior |
| [`nsh-design/liquid`](src/liquid.tsx) | `liquidGlassTokens`, `canRefract` and the lens they turn on. Adds NSH's `shader` feature to the app |

| Area | Controls |
| --- | --- |
| Actions and fields | Button, IconButton, CopyButton, Toggle, ToggleGroup, Toolbar, Field, Label, Input, InputGroup, NumberInput, OtpInput, Textarea, Checkbox, RadioGroup, Rating, Select, Combobox, Slider, Switch, Calendar, DatePicker, TimeField, ColorPicker |
| Layout and navigation | Accordion, Breadcrumb, Card, Carousel, Collapsible, Item, Link, Pagination, ResizablePanelGroup, ScrollArea, Separator, Sidebar, Stepper, Tabs, Tree |
| Overlays | AlertDialog, Command, CommandDialog, ContextMenu, Dialog, DropdownMenu, HoverCard, Popover, Sheet, Tooltip |
| Status and content | Alert, Avatar, Badge, DescriptionList, Empty, Icon, Kbd, Meter, Progress, ProgressCircle, ProgressSegments, Skeleton, Spinner, StatusIcon, Tag, Toaster |

[Card](src/card.tsx), [Dialog](src/dialog.tsx), [Tabs](src/tabs.tsx) and other composite controls
export their parts. Use `cardVariants({ size: "xs", variant: "muted" })` or `buttonVariants()`
on a host view that needs its own ref, accessibility role or event bindings.

### On phones

On iOS and Android, labeled checkboxes, radio items and menu and select rows are at least 44 or 48 pt tall. Buttons
take presses 4 pt outside their box; `hitSlop` changes that. `Sheet`, `Dialog` and `Toaster` keep clear of the notch
and the home indicator. `Input` and `Textarea` take `keyboardType`, `returnKeyType`, `autoCapitalize`, `autoCorrect`
and `autoComplete`. Desktops keep the compact sizes. Use `<Switch size="lg">` where a finger presses it.

## Themes and typography

### Choose a brand in the app

NSH supplies the native primitives and the active theme. NSH Design reads its tokens for
reusable controls, typography and icons. The app chooses a brand once at its entry point.
Workflow, Whiteboard and catalog registrations can stay mounted when that choice changes.

| Starting point | App entry |
| --- | --- |
| Your existing NSH theme | Keep `theme.cssVars` in `nsh.json`. There is no setup call. |
| A built-in palette | Call `setTheme(designTheme("soft"))` with Soft, Blueprint, Studio or Lime. |
| Your tokens over a preset | Call `setTheme(designTheme("soft", featureTokens, brand))`. |
| Only your token maps | Call `setTheme({ cssVars: mergeTokens(featureTokens, brand) })`. |
| Return to the original app theme | Call `setTheme(null)`. |

Each token map has the same `theme`, `light` and `dark` fields as the app's `cssVars`.
Maps apply from left to right. A shared `theme` key replaces both earlier palette values.
Within a map, a specific light or dark value wins over the shared value. The inputs are
left untouched. The default preset is Soft.

```tsx
import { setTheme } from "nsh";
import { designTheme, type DesignTokens } from "nsh-design/themes";

const brand = {
  theme: { "font-sans": "system-ui", "font-mono": "monospace", radius: "8px" },
  light: { primary: "#12614a", "primary-foreground": "#ffffff" },
  dark: { primary: "#71dcad", "primary-foreground": "#071e18" },
} satisfies DesignTokens;

setTheme(designTheme("soft", brand));
```

NSH replaces the running theme on each `setTheme` call. Include tokens used by optional
packages in that call too. For example, keep the catalog's narrative colors and the
finance app's price colors in `featureTokens`. Declare custom names used in classes in
the app manifest so the NSH class compiler recognizes them. For a canvas, read
`colorToken("my-grid", token("border"))` inside the draw callback. It resolves an
optional host color in the current appearance and falls back to the standard border.

| Tokens | Consumers |
| --- | --- |
| `font-sans`, `font-mono`, `tracking-body` | Prose, code, editable text and body letter spacing in the typography entry |
| `radius`, `card`, `muted`, `foreground`, `border` | Surfaces and their content |
| `primary`, `primary-foreground`, `ring` | Actions, icons and focus |
| `destructive`, `destructive-foreground`, `success`, `warning` | Actions and status |
| `chart-1` through `chart-5` | Ordered series colors. The first defaults to `var(--primary)`. |
| `scrim`, `switch-thumb` | Backdrop and large switch thumb |

### Floating actions

Use `variant="floating"` for individual controls that sit above a changing background.
It uses a solid card surface by default. Opt in to [glass](src/material.ts) at the app
entry point, keeping the same button, label, focus handling and event bindings.

```tsx
import { setTheme } from "nsh";
import { Button } from "nsh-design";
import { designTheme, glassTokens, type DesignTokens } from "nsh-design/themes";

function applyBrand(brand: DesignTokens, reduceTransparency: boolean) {
  const preference = reduceTransparency ? { theme: { "glass-blur": 0 } } : {};
  setTheme(designTheme("soft", glassTokens, brand, preference));
}

function Action(props: { next: () => void }) {
  return <Button variant="floating" size="lg" class="h-12" onPress={props.next}>Next</Button>;
}
```

Keep `glassTokens` in your own `mergeTokens` call to use the same effect without a preset.
The app owns the preference, including power saving or an accessibility override. A missing
or zero `glass-blur` removes the backdrop effect. Other button variants stay unchanged.

| NSH 0.9 target | What `glassMaterial()` selects when enabled |
| --- | --- |
| iOS 26+ and macOS 26+ | `native` uses Apple's regular glass. Supply `glass-native-tint` to tint it. |
| Android 12+ (API 31+), earlier Apple systems, Windows and web | `blur` requests background blur with `glass-blur`, `glass-tint` and `glass-edge`. The device or browser controls actual rendering. |
| Android through API 30, Linux, terminals or unknown targets | `solid` keeps card colors and skips the effect. |

`glass-foreground` controls the text and icon on the glass surface. Check contrast with
the actual background. On Android, [NSH's RenderNode path](https://github.com/longbridge/nsh/blob/v0.9.0/crates/nsh-platform-android/java/com/longbridge/nsh/Backdrop.java)
blurs the backdrop while keeping the label sharp.

### Optional refraction

Use `liquidGlassTokens` in place of `glassTokens` to bend the background at the edge of
the same floating button. Importing `nsh-design/liquid` gives the button its lens. Without
that import the glass tokens select the platform material only, and a release build leaves
out NSH's `shader` feature with the crates behind it. The preset includes the platform fallback. A host can tune it
with its own token maps, with or without an official color theme.

```ts
import { setTheme } from "nsh";
import { liquidGlassTokens } from "nsh-design/liquid";
import { mergeTokens, type DesignTokens } from "nsh-design/themes";

function applyLens(brand: DesignTokens, reduceTransparency: boolean) {
  const preference = reduceTransparency ? { theme: { "glass-blur": 0 } } : {};
  setTheme({ cssVars: mergeTokens(liquidGlassTokens, brand, preference) });
}

applyLens({ theme: { "glass-depth": "9px", "glass-index": 1.33 } }, false);
```

| Token | Default | Effect |
| --- | --- | --- |
| `glass-depth` | `13px` | Displacement strength, capped at 64 points. Zero or omission uses the platform material. |
| `glass-index` | `1.48` | Refractive index from 1 to 3. At 1 the rays stay straight. |
| `glass-rim` | `1.35px` | Highlight width from 0 to 8 points. |
| `glass-sheen` | `0.88` | Highlight strength from 0 to 1. |

`glass-tint`, `glass-edge` and `glass-foreground` carry the brand colors into the lens.
A missing or nonpositive `glass-blur` always disables both blur and refraction. Its
positive value sets the fallback blur radius. The lens itself uses one backdrop sample
per fragment and no animation clock. A selected button keeps its accent fill.

On iOS and macOS, both presets keep the system material in the table above.
On Android API 29+, Windows, Linux and web, `canRefract()` checks whether the renderer
can try the [WGSL lens](src/liquid.tsx). `glassMaterial()` continues to report the platform
fallback. It stays visible until the first shader frame and on a pipeline refusal.
The [gallery](examples/gallery/Materials.tsx) uses the optional `onRefractionChange`
callback to show when the lens is actually drawing. Only a mounted `Button` renders
this layer. The `buttonVariants()` class helper returns the platform styling.

Use refraction on a few small floating actions. NSH 0.9's [Android backdrop reader](https://github.com/longbridge/nsh/blob/v0.9.0/crates/nsh-platform-android/java/com/longbridge/nsh/Pictures.java)
reads pixels through an `ImageReader`. Moving content under the button can trigger new
captures even with a stationary lens. Compare missed frame deadlines on target devices
while scrolling or panning. Set `glass-depth` to zero for the lower-cost platform path.

### Fonts and control defaults

Importing the module leaves the host's theme and fonts alone. The typography entry's
`Text` and `Input` read the active font tokens and lazily register the bundled faces
when selected. Use the following setup to warm up both faces for native controls.

```tsx
import { setTheme } from "nsh";
import { designTheme } from "nsh-design/themes";
import { loadFonts } from "nsh-design/typography";

setTheme(designTheme("soft"));
void loadFonts().catch(() => console.warn("Using system fonts"));
```

The local Latin faces are Inter and JetBrains Mono. Register a custom font in the host
before choosing its family. Read `fonts.sans` and `fonts.mono` in render expressions so
they follow changes. With no font tokens the system faces are used.

A font token can be one family or a list. For a host with its own CJK fallback
lists, pass its original `{ sans, mono }` tokens as `fontStacks` in `setControlDefaults`.
The typography entry uses a list only while its first family matches the first family of the
active token. Without such a list, a token that starts with Inter or JetBrains Mono gets the
bundled CJK stack.
Switching to a different brand releases the old fallback list.
Under the presets, Chinese text falls back to installed
PingFang, Microsoft YaHei or Noto Sans CJK fonts. `Icon` follows its control's foreground
and size. Use `class="text-primary"` to change the tint or `size={18}` to change the size.
Icons are decorative by default. Give an icon-only button a label, or set
`accessibilityLabel` on a standalone image that carries meaning.

The Cargo feature `kubai` draws the same icon names from
[Kubai Icons](https://icons.kubai.design/) (line) instead of Lucide. An icon in a button, a tab,
a toggle, a menu row or a sidebar row then plays its motion while that control is hovered; other
icons keep still, and all do under reduced motion. `Rating` and the SVG helpers (`icon_svg`,
`cached_icon_src`) stay Lucide. `kubai-icons-nsh` 0.40 does not compile for the web, so neither
does this feature.

For an existing app, keep the palette, font registration, language, brand assets and
application components in the app's UI entry. Re-export the controls there. The components
use NSH semantic tokens. Declare the `success` and `warning` status colors in both schemes
of [the app manifest](examples/gallery/nsh.json) if you use status controls. The `info` badge
uses `info` for its wash. The included presets map this to the primary color.
[Control defaults](src/controls.ts) are set per JavaScript runtime. Calling
`setControlDefaults({})` resets them. Use `setUiStrings(() => translations())`
to supply localized close, loading, select and dismiss labels.

```ts
import { setControlDefaults } from "nsh-design";

setControlDefaults({ titleFont: "font-serif", cardRadius: "xl" });
export * from "nsh-design";
```

In pure-Rust root components, initialize scoped defaults with
`provide_control_defaults(...)` and `provide_ui_strings(...)` inside the root
component body instead of `set_control_defaults` or `set_ui_strings` (which write
a signal during body execution and trigger `nsh-core`'s debug warning). Event
handlers inside the provided subtree can continue calling `set_control_defaults`,
`set_ui_strings`, and their `reset_*` counterparts to update them reactively.

Choose `statusColors: "separate-text"` for a host with dedicated `success-text`,
`warning-text`, `danger-text`, `info-text` and `brand-text` tokens.
Choose `progressColor: "progress"` when the host supplies a dedicated `progress` fill.
The default controls use the shared status colors and primary progress fill.

## Verify a change

When sharing a new Git revision that changes the installed code, give it a new
version in `nsh.json`. NSH 0.9.0 can restore a locked Git package into a directory
named after its version. Two revisions with the same version can reuse the first
installation. Check the consumer's lockfile and test both a fresh install and an
upgrade with the previous version still cached.

The [brand tests](examples/gallery/brand.test.tsx) check switching in place, native token
precedence and retention of input state. The [contrast tests](examples/gallery/contrast.test.tsx)
check the actual foregrounds and fills
of status badges, secondary text and primary and destructive buttons across all presets.
They composite translucent fills over page, card and muted backgrounds. Normal-size text
must reach a contrast ratio of at least 4.5 to 1, including the tested hover states.
The fills of primary and destructive buttons must also change visibly on hover in every preset.

```sh
cd examples/gallery
nsh check
nsh test
nsh build
# With a local Chromium installation
nsh test --target web --browser /usr/bin/chromium
# With a Linux desktop and the NSH native build dependencies
nsh test --target linux
```

NSH 0.9 expects static image and font imports inside the app. The module embeds the selected
SVG shapes and WOFF2 bytes in TypeScript for both Git and local path installs.
Only maintainers updating shared design data or assets need Node and npm. Edit
[data/design.json](data/design.json) or [data/assets.json](data/assets.json)
and regenerate the checked-in TypeScript and Rust files from the pinned packages.

```sh
cd tools
npm ci --ignore-scripts
npm run generate
npm run check
```

## License

[Apache-2.0](LICENSE). See [NOTICE](NOTICE) and the [Repo Harness MIT license](LICENSE-MIT-repo-harness)
for component origins. [Lucide](src/generated/LICENSE-Lucide.txt) uses ISC and MIT.
Kubai Icons, with the `kubai` feature, use MIT.
[Inter](src/generated/LICENSE-Inter.txt) and [JetBrains Mono](src/generated/LICENSE-JetBrainsMono.txt)
use the SIL Open Font License.
