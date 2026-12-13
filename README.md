# NSH Design

Native TSX controls, typography, icons and color themes for [NSH](https://github.com/longbridge/nsh) 0.9.
Use the controls on their own or together with [NSH Dev UI](https://github.com/aimpact-inc/nsh-dev-ui)
for developer tools, workflows and whiteboards. NSH supplies the native primitives. This module adds
no Rust crate, React dependency or network service.

![NSH Design gallery with buttons, fields, selection controls, status, progress and a dialog](docs/gallery.png)

## Try the gallery

With the NSH 0.9.0 CLI and a checkout of this repository, run the [gallery](examples/gallery/App.tsx).

```sh
cd examples/gallery
nsh run
```

Edit the form, preview an invitation, or open a control's TSX with the code button.
**Icons** searches 197 Lucide vectors and copies a sized TSX snippet.
**Typography** shows Chinese and Latin text, tabular numbers and code.
The theme menu switches between Soft, Blueprint and Studio. Each has a light and a dark palette.

## Use in an app

From the app directory, install a sibling checkout with `nsh add --path ../nsh-design`.
For a reproducible Git dependency, set `REV` to the full commit you reviewed and commit
both `nsh.json` and `nsh.lock`.

```sh
nsh add github:aimpact-inc/nsh-design --rev "$REV"
nsh check
```

Enable `allowImportingTsExtensions` in your [tsconfig.json](examples/gallery/tsconfig.json).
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

## What belongs here

| Entry | Use |
| --- | --- |
| [`nsh-design`](src/index.ts) | Controls, `Icon`, layout helpers, class recipes, control defaults and translations |
| [`nsh-design/icons`](src/icon.tsx) | `Icon`, `IconName` and `iconNames()` for a picker |
| [`nsh-design/typography`](src/typography.tsx) | Font-aware `Text` and native `Input`, `fonts.sans`, `fonts.mono`, `loadFonts()` |
| [`nsh-design/themes`](src/themes.ts) | `designTheme("soft" \| "blueprint" \| "studio")` and `DesignStyle` |
| [`nsh-design/motion`](src/motion.ts) | `motion` and `dialogAnimation()` with reduced-motion behavior |

| Area | Controls |
| --- | --- |
| Actions and fields | Button, IconButton, Toggle, ToggleGroup, Field, Label, Input, InputGroup, Textarea, Checkbox, RadioGroup, Select, Switch |
| Layout and navigation | Card, Collapsible, Item, ResizablePanelGroup, ScrollArea, Separator, Sidebar, Tabs |
| Overlays | ContextMenu, Dialog, DropdownMenu, HoverCard, Popover, Sheet, Tooltip |
| Status and content | Alert, Avatar, Badge, Empty, Icon, Kbd, Meter, Progress, ProgressSegments, Skeleton, Spinner, StatusIcon, Toaster |

[Card](src/card.tsx), [Dialog](src/dialog.tsx), [Tabs](src/tabs.tsx) and other composite controls
export their parts. Use `cardVariants({ size: "xs", variant: "muted" })` or `buttonVariants()`
on a host view that needs its own ref, accessibility role or event bindings.

## Themes and typography

Importing the module leaves the host's theme and fonts alone. To opt into the bundled faces
and a preset, call these functions in the app entry before mounting. The typography entry's
`Text` and `Input` also register the fonts lazily on first use.

```tsx
import { setTheme } from "nsh";
import { designTheme } from "nsh-design/themes";
import { loadFonts } from "nsh-design/typography";

setTheme(designTheme("soft"));
void loadFonts().catch(() => console.warn("Using system fonts"));
```

The local Latin faces are Inter and JetBrains Mono. Chinese text falls back to installed
PingFang, Microsoft YaHei or Noto Sans CJK fonts. `Icon` follows its control's foreground
and size. Use `class="text-primary"` to change the tint or `size={18}` to change the size.
Icons are decorative by default. Give an icon-only button a label, or set
`accessibilityLabel` on a standalone image that carries meaning.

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

The [contrast tests](examples/gallery/contrast.test.tsx) check the actual foregrounds and fills
of status badges, secondary text and primary and destructive buttons across all presets.
They composite translucent fills over page, card and muted backgrounds. Normal-size text
must reach a contrast ratio of at least 4.5 to 1, including the tested hover states.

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
Only maintainers updating assets need Node and npm. Edit [the selection](tools/generate.mjs)
and regenerate the checked-in files from the pinned packages.

```sh
cd tools
npm ci --ignore-scripts
npm run generate
npm run check
```

## License

[Apache-2.0](LICENSE). See [NOTICE](NOTICE) and the [Repo Harness MIT license](LICENSE-MIT-repo-harness)
for component origins. [Lucide](src/generated/LICENSE-Lucide.txt) uses ISC and MIT.
[Inter](src/generated/LICENSE-Inter.txt) and [JetBrains Mono](src/generated/LICENSE-JetBrainsMono.txt)
use the SIL Open Font License.
