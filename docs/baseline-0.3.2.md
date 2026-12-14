# NSH Design 0.3.2 Baseline

Measured against the unchanged `0.3.2` runtime and asset tree ([`d764f8d`](https://github.com/aimpact-inc/nsh-design/tree/d764f8d2da8cbe19d0d55c240b17502075b8c0c2), evaluated on `main` at `7d0ea39` right after PR #18 added `docs/rust-first-controls.md` with zero changes to `Cargo.toml`, `nsh.json`, `src/`, `tools/`, or `examples/gallery/`).

This baseline anchors the D1 packaging comparison (`docs/rust-first-controls.md`) before introducing any native Rust `#[native_module]` code into `nsh-design`.

## 1. Environment and toolchain

| Tool / Target | Version / Value |
| --- | --- |
| Host platform | Linux `x86_64-unknown-linux-gnu` (Ubuntu 24.04) |
| `nsh` CLI | `nsh 0.9.0 (24aaed6)` (`nsh-linux-x86_64.tar.gz`, sha256 `d6fd87bed647299bafbe81da9b1f5d65a035e4c8af420a237c285cbd632cd200`) |
| `nsh` web runtime | `v0.9.0` (`nsh-web.tar.gz`, sha256 `25b0b940799c221c70b54a1e4716808fce2d1c844f84216d46f3bdda8ecfb32f`) |
| `rustc` | `rustc 1.100.0 (0ef1bc386 2026-11-09)` |
| `cargo` | `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| `node` / `npm` | `v22.23.5` / `12.2.2` |
| `jq` | `jq-1.7` |

### Consumer toolchain requirements at 0.3.2

- **Pure TSX `nshm`:** `src/lib.rs` contains only `#![doc = include_str!("../README.md")]` and registers no `#[native_module]`. Consumers running `nsh check`, `nsh test`, `nsh build`, and `nsh package --target web` need **only** the `nsh` 0.9.0 CLI — no Rust compiler and no Node/npm installation.
- **TypeScript configuration:** Because `nsh-design` uses explicit `.ts`/`.tsx` relative extensions inside `src/`, a fresh `nsh init` app must add `"allowImportingTsExtensions": true` under `compilerOptions` in `tsconfig.json` (otherwise `nsh check` fails with `TS5097`).
- **Offline asset regeneration (maintainers only):** `tools/` requires Node/npm only when updating pinned `@fontsource-variable/inter` (`5.3.2`), `@fontsource-variable/jetbrains-mono` (`5.3.1`), or `lucide-static` (`1.91.0`).
- **Linux desktop custom runner note:** On a headless Linux machine without `glib-2.0` / `libwebkitgtk-6.0` system dev headers, `nsh package --target linux` still performs feature pruning, fails to build/link a trimmed native Linux runner, and falls back to the prebuilt Linux runner (~79.3 MB directory + `.tar.gz`).

## 2. Crate packaging and Cargo dependency tree at 0.3.2

Command:

```sh
cargo package --no-verify
cargo tree --prefix depth
```

| Metric | Value |
| --- | --- |
| Crate version (`Cargo.toml` & `nsh.json`) | `0.3.2` |
| Packaged files (`cargo package`) | 67 files |
| Uncompressed crate size | `327.4 KiB` |
| Compressed `.crate` size | `154,757 B` (`151.1 KiB`) |
| `cargo tree` dependencies | `0nsh-design v0.3.2` (zero Rust crate dependencies) |
| Generated assets in `src/generated/` | `fonts.ts` (`116 KiB` base64), `lucide.ts` (`32 KiB`, 197 shapes), `LICENSE-Inter.txt`, `LICENSE-JetBrainsMono.txt`, `LICENSE-Lucide.txt` |

## 3. Public API inventory across all six `nsh.json` exports

`nsh.json` exposes six entrypoints:

| Specifier | Source file | Value exports | Type exports |
| --- | --- | ---: | ---: |
| `nsh-design` | `./src/index.ts` | 134 | 63 |
| `nsh-design/icons` | `./src/icon.tsx` | 2 | 2 |
| `nsh-design/typography` | `./src/typography.tsx` | 5 | 0 |
| `nsh-design/themes` | `./src/themes.ts` | 5 | 2 |
| `nsh-design/motion` | `./src/motion.ts` | 2 | 0 |
| `nsh-design/liquid` | `./src/liquid.tsx` | 2 | 0 |

### Highlighted exports tracked across the migration

- `ensureFonts`, `loadFonts`, `fonts`, `Text`, `Input` (font-aware native `Input`) — `nsh-design/typography` (distinct from `nsh-design`'s styled `Input`)
- `Foreground`, `cn`, `focusRing`, `focusWithinRing`, `renderContent`, `setUiStrings`, `uiStrings` — `nsh-design` (`src/utils.tsx`)
- `IconButton` (`IconButtonProps`) — `nsh-design` (`src/icon-button.tsx`)
- `Meter`, `Progress`, `ProgressSegments` (`ProgressProps`, `ProgressSegment`) — `nsh-design` (`src/progress.tsx`)
- `StatusIcon` (`StatusIconProps`, `StatusTone`) — `nsh-design` (`src/badge.tsx`)
- `showAlertDialog` (`AlertDialogOptions`) — `nsh-design` (`src/dialog.tsx`)
- `setControlDefaults` (`ControlDefaults`) — `nsh-design` (`src/controls.ts`)
- `designTheme`, `mergeTokens`, `colorToken`, `glassTokens`, `glassMaterial` (`DesignStyle`, `DesignTokens`) — `nsh-design/themes`
- `liquidGlassTokens`, `canRefract` — `nsh-design/liquid` (the **only** entrypoint importing `Shader` from `"nsh"`)

### Complete export list by entrypoint

- **`nsh-design` (`./src/index.ts`)**
  - **Values (134):** `Alert`, `AlertDescription`, `AlertTitle`, `Avatar`, `Badge`, `Button`, `Card`, `CardAction`, `CardContent`, `CardDescription`, `CardFooter`, `CardHeader`, `CardTitle`, `Checkbox`, `Collapsible`, `CollapsibleTrigger`, `ContextMenu`, `ContextMenuCheckboxItem`, `ContextMenuItem`, `ContextMenuLabel`, `ContextMenuSeparator`, `ContextMenuShortcut`, `ContextMenuSub`, `Dialog`, `DialogBody`, `DialogDescription`, `DialogFooter`, `DialogHeader`, `DialogTitle`, `DropdownMenu`, `DropdownMenuCheckboxItem`, `DropdownMenuItem`, `DropdownMenuLabel`, `DropdownMenuSeparator`, `DropdownMenuShortcut`, `DropdownMenuSub`, `Empty`, `EmptyContent`, `EmptyDescription`, `EmptyHeader`, `EmptyMedia`, `EmptyTitle`, `Field`, `FieldContent`, `FieldDescription`, `FieldError`, `FieldGroup`, `FieldLabel`, `FieldLegend`, `FieldSet`, `Foreground`, `HoverCard`, `Icon`, `IconButton`, `Input`, `InputGroup`, `InputGroupAddon`, `InputGroupButton`, `InputGroupInput`, `InputGroupTextarea`, `Item`, `ItemActions`, `ItemContent`, `ItemDescription`, `ItemGroup`, `ItemHeader`, `ItemMedia`, `ItemSeparator`, `ItemTitle`, `Kbd`, `Label`, `Meter`, `Popover`, `Progress`, `ProgressSegments`, `RadioGroup`, `RadioGroupItem`, `ResizablePanel`, `ResizablePanelGroup`, `ScrollArea`, `Select`, `Separator`, `Sheet`, `SheetContent`, `SheetDescription`, `SheetFooter`, `SheetHeader`, `SheetTitle`, `Sidebar`, `SidebarContent`, `SidebarFooter`, `SidebarGroup`, `SidebarGroupLabel`, `SidebarHeader`, `SidebarMenu`, `SidebarMenuBadge`, `SidebarMenuButton`, `SidebarSeparator`, `Skeleton`, `Spinner`, `StatusIcon`, `Switch`, `Tabs`, `TabsContent`, `TabsList`, `TabsTrigger`, `Textarea`, `TextareaBase`, `Toast`, `Toaster`, `Toggle`, `ToggleGroup`, `Tooltip`, `buttonText`, `buttonVariants`, `cardVariants`, `cn`, `dialogAnimation`, `fieldFrame`, `fieldText`, `focusRing`, `focusWithinRing`, `iconNames`, `motion`, `overlayOpen`, `popupItem`, `popupSurface`, `renderContent`, `scrollbarTheme`, `setControlDefaults`, `setUiStrings`, `showAlertDialog`, `trackOverlay`, `uiStrings`
  - **Types (63):** `AlertDialogOptions`, `AlertProps`, `AlertVariant`, `AvatarProps`, `AvatarSize`, `BadgeProps`, `BadgeVariant`, `ButtonProps`, `ButtonSize`, `ButtonVariant`, `CardProps`, `CardSize`, `CardVariant`, `CheckboxProps`, `CollapsibleProps`, `CollapsibleTriggerProps`, `ContextMenuProps`, `ControlDefaults`, `DialogProps`, `DropdownMenuCheckboxItemProps`, `DropdownMenuItemProps`, `DropdownMenuProps`, `DropdownMenuSubProps`, `FieldProps`, `HoverCardProps`, `IconButtonProps`, `IconName`, `IconProps`, `InputGroupAddonProps`, `InputGroupProps`, `InputProps`, `ItemProps`, `ItemSize`, `ItemVariant`, `KeyboardProps`, `LabelProps`, `PopoverProps`, `ProgressProps`, `ProgressSegment`, `RadioGroupItemProps`, `RadioGroupProps`, `ResizablePanelGroupProps`, `ScrollAreaProps`, `SelectOption`, `SelectProps`, `SheetProps`, `SidebarMenuButtonProps`, `SpinnerProps`, `StatusIconProps`, `StatusTone`, `SwitchProps`, `TabsListProps`, `TabsListVariant`, `TabsProps`, `TabsTriggerProps`, `TextareaProps`, `ToastData`, `ToastNotify`, `ToastType`, `ToasterProps`, `ToggleProps`, `TooltipProps`, `UiStrings`
- **`nsh-design/icons` (`./src/icon.tsx`)**
  - **Values (2):** `Icon`, `iconNames`
  - **Types (2):** `IconName`, `IconProps`
- **`nsh-design/typography` (`./src/typography.tsx`)**
  - **Values (5):** `Input`, `Text`, `ensureFonts`, `fonts`, `loadFonts`
- **`nsh-design/themes` (`./src/themes.ts`)**
  - **Values (5):** `colorToken`, `designTheme`, `glassMaterial`, `glassTokens`, `mergeTokens`
  - **Types (2):** `DesignStyle`, `DesignTokens`
- **`nsh-design/motion` (`./src/motion.ts`)**
  - **Values (2):** `dialogAnimation`, `motion`
- **`nsh-design/liquid` (`./src/liquid.tsx`)**
  - **Values (2):** `canRefract`, `liquidGlassTokens`

## 4. Consumer fixtures and measurement commands

Three temporary consumer apps were created outside the repository under `/tmp/nsh-design-baseline-run/`:

1. **`text-only`** — imports `{ Text, Input, loadFonts, ensureFonts, fonts } from "nsh-design/typography"` (exercises bundled WOFF2 font registration without UI controls or `Shader`).
2. **`ordinary-controls`** — imports `{ Badge, Button, Card, CardContent, CardHeader, CardTitle, Icon, Input, Progress, Switch } from "nsh-design"` and `{ designTheme } from "nsh-design/themes"`.
3. **`liquid`** — imports `{ Button } from "nsh-design"`, `{ designTheme } from "nsh-design/themes"`, and `{ canRefract, liquidGlassTokens } from "nsh-design/liquid"`.

Each consumer was initialized with `nsh init`, given status tokens (`success`, `warning`) in `nsh.json` and `"allowImportingTsExtensions": true` in `tsconfig.json`, and measured across two install modes:

- **Path install:** `nsh add --path /home/antigravity/aimpact-inc/nsh-design`
- **Packaged crate install:** unpack `target/package/nsh-design-0.3.2.crate` to `/tmp/nsh-design-baseline-run/unpacked/nsh-design-0.3.2` and run `nsh add --path <unpacked-dir>` (testing the exact packaged file set without `tools/` or `examples/`)
- **Git install sanity check:** `nsh add github:aimpact-inc/nsh-design --rev d764f8d2da8cbe19d0d55c240b17502075b8c0c2` (completed in `64.6 ms`, pinning commit `d764f8d2da8cbe19d0d55c240b17502075b8c0c2` into `nsh.lock` and installing under `~/.nsh/nshms/github.com/aimpact-inc/nsh-design/d764f8d2da8c`).

Exact commands timed per fixture:

```sh
nsh check
rm -rf .nsh/out && nsh build -v          # clean dev build
nsh build                                # warm dev build
rm -rf .nsh/out-rel && nsh build --release -o .nsh/out-rel   # clean release build
nsh build --release -o .nsh/out-rel                          # warm release build
rm -rf .nsh/web && nsh package --target web -v -o .nsh/web   # clean web/wasm32 package
nsh package --target web -o .nsh/web                         # warm web/wasm32 package
rm -rf .nsh/linux-feat && nsh package --target linux -v -o .nsh/linux-feat  # feature pruning report
```

## 5. Measured build times, bundle sizes, and `wasm32` sizes

### 5.1 Path install (`nsh add --path ../nsh-design`)

| Consumer | `nsh check` | Dev build (clean / warm) | Release build (clean / warm) | Release `bundle.js` | Release `bundle.nshc` | Web package (clean / warm) | `nsh.*.wasm` raw / `.br` / `.gz` | `app.*.js` raw / `.br` | Web site total (uncompressed) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- | ---: |
| `text-only` | 217 ms | 80 / 89 ms | 77 / 78 ms | 120,362 B | 121,430 B | 15.0 / 15.5 s | 4,144,868 B / 1,041,273 B / 1,402,610 B *(+ `nsh-woff.wasm` 274,858 B)* | 120,434 B / 89,988 B | 5.7 MB |
| `ordinary-controls` | 225 ms | 111 / 107 ms | 114 / 107 ms | 49,821 B | 57,471 B | 18.2 / 17.7 s | 4,720,145 B / 1,145,871 B / 1,555,858 B | 49,917 B / 12,980 B | 6.1 MB |
| `liquid` | 234 ms | 114 / 120 ms | 112 / 110 ms | 45,579 B | 50,989 B | 20.7 / 20.6 s | 5,667,759 B / 1,370,738 B / 1,857,688 B | 45,675 B / 12,387 B | 7.0 MB |

*(Dev `bundle.js` / `bundle.nshc`: `text-only` 122,159 B / 125,241 B; `ordinary-controls` 66,187 B / 105,311 B; `liquid` 57,486 B / 73,286 B.)*

### 5.2 Packaged crate install (unpacked `nsh-design-0.3.2.crate`)

| Consumer | `nsh check` | Dev build (clean / warm) | Release build (clean / warm) | Release `bundle.js` | Release `bundle.nshc` | Web package (clean / warm) | `nsh.*.wasm` raw / `.br` / `.gz` | `app.*.js` raw / `.br` | Web site total (uncompressed) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- | ---: |
| `text-only` | 180 ms | 76 / 80 ms | 93 / 83 ms | 120,362 B | 121,430 B | 21.4 / 26.3 s | 4,144,868 B / 1,041,273 B / 1,402,610 B *(+ `nsh-woff.wasm` 274,858 B)* | 120,434 B / 89,988 B | 5.7 MB |
| `ordinary-controls` | 411 ms | 218 / 196 ms | 185 / 241 ms | 49,821 B | 57,471 B | 28.8 / 28.7 s | 4,720,145 B / 1,145,871 B / 1,555,858 B | 49,917 B / 12,980 B | 6.1 MB |
| `liquid` | 407 ms | 143 / 218 ms | 188 / 220 ms | 45,579 B | 50,989 B | 36.3 / 23.4 s | 5,667,759 B / 1,370,738 B / 1,857,688 B | 45,675 B / 12,387 B | 7.0 MB |

### 5.3 Key baseline observations (path vs packaged install)

1. **Byte-identical outputs across path and packaged-crate installs:** Release `bundle.js`, `bundle.nshc`, `app.*.js`, and trimmed `nsh.*.wasm` hashes/sizes are **100% identical** between path install and unpacked `.crate` install at 0.3.2 (dev `bundle.js` differs by ~400 B solely from shorter relative source-path comments).
2. **Base64 font payload in `text-only`:** Importing `nsh-design/typography` embeds `Inter` + `JetBrains Mono` as base64 in JS (`~116 KiB`), which is why `text-only`'s `bundle.js` (`120.4 KB`) is larger than `ordinary-controls`'s (`49.8 KB`, which uses system fonts unless `nsh-design/typography` is imported) and adds `nsh-woff.wasm` (`274.9 KB` raw / `79.4 KB` brotli) for WOFF2 decoding.
3. **Opt-in `Shader` cost in `wasm32`:** Importing `nsh-design/liquid` adds **`+947,614 B` (`+925.4 KiB` raw / `+224,867 B` (`+219.6 KiB`) brotli / `+301,830 B` (`+294.8 KiB`) gzip)** to `nsh.*.wasm` compared to `ordinary-controls` (`+1,522,891 B` / `+1.45 MiB` vs `text-only`), bringing `naga` and `wgpu` shader compilation into the web runtime.
4. **No Rust compilation yet:** Because `src/lib.rs` defines no `#[native_module]`, NSH 0.9.0 does not link `nsh-design` as a Rust `nshm` and does not run `rust_code_features` scanning over `src/`. D1 must re-measure both path and unpacked-crate installs once `#[native_module("nsh-design/native")]` is introduced.

## 6. Feature pruning and `Shader` exclusion verification

From `nsh package --target linux -v` (identical for both path and packaged-crate installs) and binary inspection of the packaged `nsh.*.wasm` and `bundle.js`:

| Consumer | NSH kept features | `shader` decision | `editor` / `rich-editor` / `plot` / `term` / `highlight` / `math` | `naga` / `wgpu` / `sample_backdrop` in `.wasm` | WGSL `sample_backdrop` in `bundle.js` |
| --- | --- | --- | --- | --- | --- |
| `text-only` | `js`, `net`, `svg`, `webp` | `leave out 'shader': nothing reachable uses it` | all left out | `false` / `false` / `false` | `false` |
| `ordinary-controls` | `js`, `net`, `svg`, `webp` | `leave out 'shader': nothing reachable uses it` | all left out | `false` / `false` / `false` | `false` |
| `liquid` | `js`, `net`, `svg`, `webp`, **`shader`** | `keep 'shader': the app links 'nsh_feature_shader'` | all left out | `true` / `true` / `true` | `true` |

Other optional NSH features (`emoji-picker`, `zlib`, `crypto`, `websocket`, `updater`, `webview`, `sound`, `media`) are also left out in all three consumers. Default entrypoints (`nsh-design`, `nsh-design/icons`, `nsh-design/typography`, `nsh-design/themes`, `nsh-design/motion`) are confirmed free of `Shader`.

## 7. `examples/gallery` baseline status

Commands run from `examples/gallery/` (plus `tools/`):

```sh
cd tools && npm ci --ignore-scripts && npm run check
cd examples/gallery && nsh check && nsh test && nsh build && git diff --exit-code -- nsh.lock
```

| Check | Result | Timing / Output |
| --- | --- | --- |
| `tools`: `npm ci --ignore-scripts && npm run check` | PASS | 3 devDependencies, 0 vulnerabilities, all generated assets verified |
| `examples/gallery`: `nsh check` | PASS | `354 ms` |
| `examples/gallery`: `nsh test` | PASS | **39 passed, 0 failed** (`8.2 s`) — `brand.test.tsx` (5), `contrast.test.tsx` (2), `controls.test.tsx` (3), `gallery.test.tsx` (9), `material.test.tsx` (7), `overlays.test.tsx` (13) |
| `examples/gallery`: `nsh build` (clean / warm) | PASS | `138 ms` / `127 ms` (`235.0 KB` js, `429.5 KB` bytecode) |
| `examples/gallery`: `nsh build --release` | PASS | `143 ms` (`195.4 KB` js, `212.8 KB` bytecode) |
| `examples/gallery`: `git diff --exit-code -- nsh.lock` | PASS | Clean (no lockfile drift) |
