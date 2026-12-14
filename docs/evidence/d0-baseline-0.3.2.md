# NSH Design `0.3.2` (`d764f8d`) Baseline Report — D0 (#12)

Reproducible baseline capture for [`aimpact-inc/nsh-design`](https://github.com/aimpact-inc/nsh-design) at `main` commit `d764f8d` (version `0.3.2`), produced for [Issue #12 (D0)](https://github.com/aimpact-inc/nsh-design/issues/12) and the [D1 packaging decision (`docs/rust-first-controls.md`, PR #18)](https://github.com/aimpact-inc/nsh-design/pull/18).

All measurements were executed against a clean snapshot exported via `git archive d764f8d` into this scratch directory so the shared repository working tree was never modified.

---

## 1. Executive Summary

| Metric (0.3.2 @ `d764f8d`) | Measured Baseline |
| --- | --- |
| Package version alignment (`nsh.json` == `Cargo.toml`) | `0.3.2` == `0.3.2` (pass) |
| Public `nsh.json` exports | 6 entries (`nsh-design`, `/icons`, `/typography`, `/themes`, `/motion`, `/liquid`) |
| `Cargo.toml` dependencies / Cargo features | `0` dependencies, `0` features, doc-only `src/lib.rs` (39 B) |
| TSX consumer Rust toolchain required? | **No** (`nsh check`, `nsh build`, `nsh test`, `nsh package --target linux/web` all succeed with `rustc`/`cargo` removed from `PATH`) |
| `tools/` `npm ci --ignore-scripts` / `npm run check` | `7.965 s` clean install (`79 MB` `node_modules`) / `0.278 s` clean, `0.275 s` warm check |
| `cargo package` (67 files) | `0.324 s` clean, `0.170 s` warm · `327.4 KiB` unpacked (`154,757 B` `.crate` compressed) |
| `examples/gallery` `nsh check` / `nsh test` (39/39) | `nsh check`: `0.292 s` clean, `0.327 s` warm · `nsh test`: `7.873 s` clean, `7.864 s` warm |
| `examples/gallery` `nsh build` (dev / `--release`) | Dev: `0.147 s` clean, `0.130 s` warm (`240,668 B` JS / `439,813 B` `.nshc`) · Release: `0.142 s` clean, `0.146 s` warm (`200,063 B` JS / `217,883 B` `.nshc`) |
| Minimal root consumer (`nsh-design`) release bundle | `0.133 s` clean, `0.108 s` warm · `42,947 B` JS / `49,043 B` `.nshc` · Web WASM `4,720,145 B` (`1,145,871 B` br) · `shader`: **excluded** |
| Text-only consumer (`nsh-design/typography`) release bundle | `0.081 s` clean, `0.074 s` warm · `120,167 B` JS / `121,099 B` `.nshc` · Web WASM `4,144,868 B` (`1,041,273 B` br) + `nsh-woff` `274,858 B` · `shader`: **excluded** |
| Liquid consumer (`nsh-design/liquid`) release bundle | `0.128 s` clean, `0.104 s` warm · `45,503 B` JS / `50,956 B` `.nshc` · Web WASM `5,667,759 B` (`1,370,738 B` br) · `shader`: **included** (`+947,614 B` raw / `+224,867 B` br WASM vs `minimal-root`) |
| Helper-only consumer (`cardVariants`/`cn` + `themes`) | `0.102 s` clean, `0.102 s` warm · `5,277 B` JS / `6,142 B` `.nshc` · Web WASM `4,684,090 B` (`1,137,607 B` br) · `shader`, icons & fonts: **all excluded** |

---

## 2. Environment, Hardware & Tool Versions

Measured on `2026-12-14 UTC`:

| Component | Version / Details |
| --- | --- |
| OS / Kernel | Ubuntu 24.04.5 LTS · `Linux devbox 6.18.65 #1-DevBox SMP PREEMPT_DYNAMIC x86_64 GNU/Linux` |
| CPU / RAM | 2 vCPU (`Intel(R) Xeon(R) CPU @ 2.30GHz`), `7.8 GiB` RAM |
| `nsh` | `nsh 0.9.0 (24aaed6)` |
| `nsh` archive URL & SHA256 | `https://github.com/longbridge/nsh/releases/download/v0.9.0/nsh-linux-x86_64.tar.gz` · SHA256 `d6fd87bed647299bafbe81da9b1f5d65a035e4c8af420a237c285cbd632cd200` (verified OK; matches `.github/workflows/ci.yml`) |
| `nsh` install layout | Full release bundle unpacked at `/home/antigravity/.local/nsh/` (preserving sibling `runtime/linux/{nsh-linux-app,nsh-linux-host,nsh-linux-app.link}`), symlinked at `/home/antigravity/.local/bin/nsh -> /home/antigravity/.local/nsh/bin/nsh` |
| `nsh-web` (scratch only) | `https://github.com/longbridge/nsh/releases/download/v0.9.0/nsh-web.tar.gz` (SHA256 verified against `nsh-web.tar.gz.sha256`), unpacked into private scratch copy `$SCRATCH/nsh` for `nsh package --target web` measurements |
| `nsh check` TypeScript compiler | TypeScript 7.0.2 native binary cached by NSH at `~/.cache/nsh/typescript-7.0.2-linux-x64` |
| `rustc` | `rustc 1.100.0 (0ef1bc386 2026-11-09)` · host `x86_64-unknown-linux-gnu` · LLVM `23.1.5` |
| `cargo` | `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| `rustup` | `rustup 1.29.3 (edbc831ce 2026-11-02)` · active toolchain `stable-x86_64-unknown-linux-gnu` |
| Installed Rust targets | `x86_64-unknown-linux-gnu`, `wasm32-unknown-unknown` (added via `rustup target add wasm32-unknown-unknown`, succeeded) |
| `node` / `npm` | Node `v22.23.5` / npm `12.2.2` |
| `jq` / `git` | `jq-1.7` / `git version 2.56.1` |

> **Note on `nsh` TLS in this sandbox:** `nsh component add web` fails with `invalid peer certificate: UnknownIssuer` because NSH's bundled `rustls` does not trust the sandbox TLS proxy CA; `curl` trusts the system store and verified both `nsh-linux-x86_64.tar.gz` and `nsh-web.tar.gz` by SHA256.

---

## 3. Baseline Package & Asset Provenance (`d764f8d`)

Snapshot export command (zero mutation to `/home/antigravity/aimpact-inc/nsh-design`):

```sh
SCRATCH="/home/antigravity/.gemini/jetski/brain/v1/default/jetski_remote_agents_3p_devbox/06d85ba6-becf-4add-87f6-c82e4e2d6915/scratch/baseline-0.3.2"
git -C /home/antigravity/aimpact-inc/nsh-design archive d764f8d | tar -x -C "$SCRATCH/repo-d764f8d"
```

- **Manifests:**
  - `nsh.json`: `"name": "nsh-design"`, `"version": "0.3.2"`, `"nsh": ">=0.9"`, 6 explicit `"exports"`.
  - `Cargo.toml`: `name = "nsh-design"`, `version = "0.3.2"`, `edition = "2024"`, `license = "Apache-2.0"`, `include = ["/Cargo.toml", "/README.md", "/LICENSE*", "/NOTICE", "/nsh.json", "/src/**/*"]`, empty `[workspace]`, **zero `[dependencies]`**, **zero `[features]`**.
  - `src/lib.rs`: `#![doc = include_str!("../README.md")]` (39 bytes, 1 line). No `#[native_module(...)]` attribute, so NSH 0.9.0 treats `nsh-design` as a pure-TSX nshm (`module = None`).
- **Offline Embedded Assets (`src/generated/`, generated by `tools/generate.mjs`):**
  - `lucide-static@1.91.0` → `src/generated/lucide.ts` (`32 KiB`, **197** Lucide SVG icon bodies as `shapes`) + `src/generated/LICENSE-Lucide.txt` (`3,208 B`, ISC & MIT for Feather-derived icons).
  - `@fontsource-variable/inter@5.3.2` → base64 WOFF2 in `src/generated/fonts.ts` (`64,492` base64 chars = `48,368 B` raw WOFF2) + `src/generated/LICENSE-Inter.txt` (`4.4 KiB`, SIL OFL).
  - `@fontsource-variable/jetbrains-mono@5.3.1` → base64 WOFF2 in `src/generated/fonts.ts` (`53,872` base64 chars = `40,404 B` raw WOFF2) + `src/generated/LICENSE-JetBrainsMono.txt` (`4.5 KiB`, SIL OFL).
  - Total `src/generated/fonts.ts`: `116 KiB` (`118,479 B`). Total `src/`: `444 KiB`.
- **NSH Primitives Imported Across All of `src/`:**
  - From `"nsh"`: `Image`, `Overlay`, `Scroll`, `Shader` *(strictly `src/liquid.tsx` only)*, `Text`, `Theme`, `View`, `cleanup`, `computed`, `context`, `effect`, `platform`, `reduceMotion`, `registerFont`, `shadersAvailable` *(strictly `src/liquid.tsx` only)*, `signal`, `token`, `untracked`, plus types `ImageAsset`, `InputRef`, `JSX`, `PlatformInfo`, `SubmitBehavior`, `TextProps`, `Theme`, `ViewRef`.
  - From `"nsh/base"`: `AlertDialog`, `Avatar`, `Button`, `Checkbox`, `Collapsible`, `ContextMenu`, `Dialog`, `HoverCard`, `Input`, `Menu`, `MenuItem`, `MenuSeparator`, `Popover`, `Progress`, `Radio`, `RadioGroup`, `ResizablePanel`, `ResizablePanelGroup`, `ScrollbarTheme`, `Select`, `Submenu`, `Switch`, `Tab`, `Tabs`, `Toast`, `ToastStack`, `Toggle`, `ToggleGroup`, `Tooltip`, plus types `AlertDialogOptions`, `InputProps`, `SelectItem`, `ToastTransitionStatus`.
  - Zero external npm runtime dependencies; zero React; zero `nsh/desktop`, `nsh/mobile`, `nsh/updater`, `websocket`, `WebView`, `Sound`, `Editor`, `Plot`, or `Term` imports.

---

## 4. All 6 Current `nsh.json` Exports — Public API Surface, Types & Defaults

Full machine-extracted inventory is saved at [`exports-inventory.json`](./exports-inventory.json).

| Export Specifier | Entry File | Runtime Exports | Type Exports | Pulls Icons? | Pulls WOFF2 Fonts? | Pulls WGSL `Shader`? |
| --- | --- | ---: | ---: | :---: | :---: | :---: |
| `nsh-design` | `./src/index.ts` | 134 | 63 | Only if an icon-using component is retained | **No** | **No** |
| `nsh-design/icons` | `./src/icon.tsx` | 2 | 2 | Yes (`shapes`, 197 icons) | **No** | **No** |
| `nsh-design/typography` | `./src/typography.tsx` | 5 | 0 | **No** | Yes (`Inter` + `JetBrainsMono`) | **No** |
| `nsh-design/themes` | `./src/themes.ts` | 5 | 2 | **No** | **No** | **No** |
| `nsh-design/motion` | `./src/motion.ts` | 2 | 0 | **No** | **No** | **No** |
| `nsh-design/liquid` | `./src/liquid.tsx` | 2 (+ side effect) | 0 | **No** | **No** | **Yes** (`<Shader>` + `shadersAvailable`) |

### 4.1 `nsh-design` (`./src/index.ts`)

Re-exports 42 source files (9 internal/subpath files excluded from root: `families.ts`, `liquid.tsx`, `material.ts`, `modal.tsx`, `refraction.ts`, `themes.ts`, `tokens.ts`, `touch.ts`, `typography.tsx`).

- **Controls & Parts (by category):**
  - **Actions & Fields:** `Button`, `buttonVariants`, `buttonText`, `IconButton`, `Toggle`, `ToggleGroup`, `FieldSet`, `FieldLegend`, `FieldGroup`, `Field`, `FieldContent`, `FieldLabel`, `FieldDescription`, `FieldError`, `Label`, `Input` *(styled root input, distinct contract from `nsh-design/typography`'s unstyled font-aware `Input`)*, `fieldFrame`, `fieldText`, `InputGroup`, `InputGroupTextarea`, `InputGroupInput`, `InputGroupAddon`, `InputGroupButton`, `Textarea`, `TextareaBase`, `Checkbox`, `RadioGroup`, `RadioGroupItem`, `Select`, `Switch`.
  - **Layout & Navigation:** `Card`, `cardVariants`, `CardHeader`, `CardTitle`, `CardDescription`, `CardAction`, `CardContent`, `CardFooter`, `Collapsible`, `CollapsibleTrigger`, `Item`, `ItemMedia`, `ItemContent`, `ItemTitle`, `ItemDescription`, `ItemActions`, `ItemGroup`, `ItemSeparator`, `ItemHeader`, `ResizablePanelGroup`, `ResizablePanel`, `ScrollArea`, `scrollbarTheme`, `Separator`, `Sidebar`, `SidebarHeader`, `SidebarContent`, `SidebarFooter`, `SidebarSeparator`, `SidebarGroup`, `SidebarGroupLabel`, `SidebarMenu`, `SidebarMenuButton`, `SidebarMenuBadge`, `Tabs`, `TabsList`, `TabsTrigger`, `TabsContent`.
  - **Overlays:** `ContextMenu`, `ContextMenuItem`, `ContextMenuCheckboxItem`, `ContextMenuLabel`, `ContextMenuSeparator`, `ContextMenuShortcut`, `ContextMenuSub`, `Dialog`, `DialogHeader`, `DialogTitle`, `DialogDescription`, `DialogFooter`, `DialogBody`, `showAlertDialog`, `DropdownMenu`, `DropdownMenuItem`, `DropdownMenuCheckboxItem`, `DropdownMenuLabel`, `DropdownMenuSeparator`, `DropdownMenuShortcut`, `DropdownMenuSub`, `HoverCard`, `Popover`, `Sheet`, `SheetHeader`, `SheetTitle`, `SheetDescription`, `SheetContent`, `SheetFooter`, `Tooltip`, `overlayOpen`, `trackOverlay`, `popupSurface`, `popupItem`.
  - **Status & Content:** `Alert`, `AlertTitle`, `AlertDescription`, `Avatar`, `Badge`, `StatusIcon`, `Empty`, `EmptyHeader`, `EmptyMedia`, `EmptyTitle`, `EmptyDescription`, `EmptyContent`, `Icon`, `iconNames`, `Kbd`, `Meter`, `Progress`, `ProgressSegments`, `Skeleton`, `Spinner`, `Toast`, `Toaster`.
  - **Runtime Configuration, Utilities & Motion:** `setControlDefaults` (`ControlDefaults`), `setUiStrings`, `uiStrings` (`UiStrings`), `cn`, `focusRing`, `focusWithinRing`, `Foreground`, `renderContent`, `motion`, `dialogAnimation`.
- **Key Documented Variant/Size Unions & Defaults:**
  - `ButtonVariant`: `"default" | "destructive" | "outline" | "secondary" | "ghost" | "link" | "overlay" | "floating"` (default `"default"`).
  - `ButtonSize`: `"default" | "xs" | "sm" | "lg" | "icon" | "icon-xs" | "icon-sm" | "icon-lg"` (default `"default"`). `hitSlop`: `4` pt on phones (`undefined` on desktop and for `"overlay"`).
  - `CardVariant`: `"default" | "muted" | "warning"` (default `"default"`). `CardSize`: `"default" | "sm" | "xs"` (default `"default"`; `p-6`/`gap-6`, `p-4`/`gap-4`, `p-3`/`gap-2`; `CardTitle` reads `CardSizeContext` → `text-base` for `default`, `text-sm` for `sm`/`xs`, `accessibilityLevel` default `2`).
  - `BadgeVariant`: `"default" | "secondary" | "destructive" | "outline" | "ghost" | "success" | "warning" | "danger" | "info"` (default `"default"`); `overPicture?: boolean` wraps with opaque `bg-card` underlay (`<testID>-underlay`).
  - `StatusTone`: `"success" | "warning" | "destructive" | "info" | "accent" | "muted" | "unknown"`.
  - `AlertVariant`: `"default" | "destructive" | "success" | "warning"`. `AvatarSize`: `"xs" | "md"`. `ItemVariant`: `"default" | "outline" | "muted" | "warning"`; `ItemSize`: `"default" | "sm"`. `TabsListVariant`: `"default" | "line" | "chips"`. `ToastType`: `"info" | "success" | "warning" | "error"`.
  - `Input` (root): `type?: "text" | "password"`, `size?: "default" | "sm"` (`h-9` / `h-8`), `mono?: boolean`, `invalid?: boolean`, extends `KeyboardProps` (`keyboardType`, `returnKeyType`, `autoCapitalize`, `autoCorrect`, `autoComplete`).
  - `Switch`: `size?: "default" | "lg"` (`32×18 pt` default; `44×24 pt` with `hitSlop={8}` for `"lg"`).
  - `Dialog`: `dismissible` default `true`, `closeOnBackdropPress` default `true`, `showCloseButton` default `true`; `Sheet`: `side` default `"right"`, safe-area padding on phones.
  - Phone touch ergonomics (`src/touch.ts`): `44 pt` minimum row height (`min-h-11`) on iOS, `48 dp` (`min-h-12`) on Android, compact (`""`) on desktop; `buttonSlop` = `4` on phones, `undefined` on desktop.
  - **`ControlDefaults`** (per-JS-runtime reactive `signal<ControlDefaults>({})`, reset via `setControlDefaults({})`):
    - `titleFont?: string` (default `undefined`)
    - `fieldFont?: string` (default `undefined`)
    - `fontStacks?: { readonly sans?: string; readonly mono?: string }` (default `undefined`)
    - `cardRadius?: "lg" | "xl"` (default `"lg"`)
    - `radioIndicator?: "solid" | "ring"` (default `"solid"`)
    - `statusColors?: "shared" | "separate-text"` (default `"shared"`)
    - `progressColor?: "primary" | "progress"` (default `"primary"`)
    - `darkSelection?: "accent" | "input"` (default `"accent"`)
  - **`UiStrings`** (per-JS-runtime reactive signal, English defaults):
    - `close: "Close"`, `loading: "Loading"`, `select: "Select an option"`, `dismiss: (title) => "Dismiss " + title`.
  - **`Foreground`**: reactive `context<() => string>(() => "text-foreground")`.

### 4.2 `nsh-design/icons` (`./src/icon.tsx`)

- **Exports:** `Icon(props: IconProps)`, `iconNames(): readonly IconName[]`, `type IconName`, `interface IconProps`.
- **Behavior & Defaults:** Renders `<Image>` from an internal per-runtime `Map<IconName, string>` SVG data-URL cache (`24×24`, `stroke="#000"`, `stroke-width="1.9"`, `fadeDuration={0}`). Decorative by default (`accessible={Boolean(props.accessibilityLabel)}`, `accessibilityElementsHidden={!props.accessibilityLabel}`). Default size `size-4` unless explicit `size` prop or `size-*`/`w-*`/`h-*` class is passed; untinted icons inherit reactive `Foreground()` (`text-*` mapped to `tint-*`). 197 sorted Lucide icons.

### 4.3 `nsh-design/typography` (`./src/typography.tsx`)

- **Exports:** `loadFonts()`, `ensureFonts()`, `fonts` (`{ get sans(), get mono() }`), `Text(p: TextProps)`, `Input(p: InputProps)`.
- **Behavior & Defaults:**
  - Bundled faces (`src/families.ts`): `faces = { sans: "Inter", mono: "JetBrains Mono" }`, `native = { sans: "system-ui", mono: "monospace" }`, `tracking = -0.12` (`-0.12px`).
  - Default CJK fallback stacks:
    - `sans`: `Inter, 'PingFang SC', 'PingFang TC', 'Microsoft YaHei UI', 'Noto Sans CJK SC', 'Noto Sans CJK TC', system-ui, sans-serif`
    - `mono`: `'JetBrains Mono', ui-monospace, Menlo, Consolas, 'PingFang SC', 'PingFang TC', 'Microsoft YaHei UI', 'Noto Sans CJK SC', 'Noto Sans CJK TC', monospace`
  - Lazily decodes & calls `registerFont(bytes)` once on first render using bundled faces (or proactively via `loadFonts()`).
  - Honors `controlDefaults().fontStacks` only while the active NSH token's primary family matches the first family in the registered stack; switches automatically release old fallback stacks.
  - `Text` applies `fontSmoothing: "antialiased"`, `tracking-body` `letterSpacing` (if numeric), and switches to `fonts.mono` when `class` matches `/\bfont-mono\b/`.
  - `Input` wraps `nsh/base` `Input` directly with prose font styling only — **distinct contract** from root `nsh-design`'s styled `Input`.

### 4.4 `nsh-design/themes` (`./src/themes.ts`)

- **Exports:** `designTheme(style: DesignStyle = "soft", ...layers: DesignTokens[]): Theme`, `mergeTokens(...layers: DesignTokens[]): DesignTokens`, `colorToken(name: string, fallback: string): string`, `glassTokens`, `glassMaterial(target?: Target, blur?: unknown)`, `type DesignStyle`, `type DesignTokens`.
- **Presets (`DesignStyle = "soft" | "blueprint" | "studio" | "lime"`, default `"soft"`):**
  - Shared `theme` tokens: `font-sans` (Inter + CJK stack), `font-mono` (JetBrains Mono + CJK stack), `tracking-body: "-0.12px"`, `radius`: Soft `12px`, Blueprint `5px`, Studio `16px`, Lime `8px`.
  - Shared semantic `base` tokens in both light & dark: `ring: var(--primary)`, `link: color-mix(in srgb, var(--primary) 70%, var(--foreground))`, `progress: var(--primary)`, `info: var(--primary)`, `brand-text: var(--primary)`, `accent: var(--muted)`, `accent-foreground: var(--foreground)`, `secondary: var(--muted)`, `secondary-foreground: var(--foreground)`, `input: var(--border)`, `popover: var(--card)`, `popover-foreground: var(--foreground)`, `card-foreground: var(--foreground)`, `chart-1: var(--primary)`, `destructive-foreground: #ffffff`, `switch-thumb: #ffffff`, `scrim: #00000080`.
  - Base `light` / `dark` palettes + per-preset overrides in `src/themes.ts` (all 4 presets pass WCAG ≥ 4.5:1 contrast tests in both light and dark modes).
- **`mergeTokens` Layer Precedence Contract:**
  - Left-to-right composition without mutating inputs or presets.
  - A later layer's `theme` key deletes earlier `light` and `dark` overrides for that key; a `light` or `dark` override in that **same** later layer is assigned after and wins for its appearance.
- **`glassTokens` & `glassMaterial`:**
  - `glassTokens`: `theme: { "glass-blur": "12px", "glass-tint": "color-mix(in srgb, var(--card) 62%, transparent)", "glass-edge": "color-mix(in srgb, #ffffff 60%, transparent)", "glass-foreground": "var(--card-foreground)" }`, `dark: { "glass-tint": "color-mix(in srgb, var(--card) 70%, transparent)", "glass-edge": "color-mix(in srgb, #ffffff 32%, transparent)" }`.
  - `glassMaterial()` returns `"solid"` if blur ≤ 0 / non-finite / terminal, `"native"` on iOS/macOS ≥ 26, `"blur"` on iOS/macOS < 26, Android ≥ 31, Web, Windows, and `"solid"` on Android ≤ 30, Linux, or unknown.

### 4.5 `nsh-design/motion` (`./src/motion.ts`)

- **Exports:** `motion` (`color`, `press`, `thumb`, `popup`, `popupHidden` — all include `motion-reduce:*` overrides), `dialogAnimation(): "fade" | "none"` (returns `"none"` when `reduceMotion()` is true).

### 4.6 `nsh-design/liquid` (`./src/liquid.tsx`)

- **Exports:** `liquidGlassTokens`, `canRefract(target = platform, shaders = shadersAvailable()): boolean`.
- **Module-Load Side Effect:** Calls `installRefraction({ wanted: wantsRefraction, Layer: Lens })` on `src/refraction.ts`'s signal slot so `Button variant="floating"` renders `<Shader source={lens} ... />` without `src/button.tsx` ever importing `Shader`.
- **Defaults in `liquidGlassTokens`:** extends `glassTokens` with `glass-depth: "13px"` (clamped `0..64`), `glass-index: 1.48` (`1..3`), `glass-rim: "1.35px"` (`0..8`), `glass-sheen: 0.88` (`0..1`).
- **`canRefract()` policy:** `false` if `!shaders` or `idiom === "terminal"`; `true` on `android` API ≥ 29, `linux`, `web`, `windows`; `false` on `ios`, `macos`, and unknown targets (Apple keeps system materials).
- **WGSL Shader:** single backdrop sample (`sample_backdrop(ray)`), no animation clock.

---

## 5. Native Toolchain Requirements (`0.3.2` Baseline)

| Workflow | Tools Required in `0.3.2` | Rust / Cargo Required? | Node / npm Required? | Extra OS Libraries Required? |
| --- | --- | :---: | :---: | :---: |
| TSX consumer install (`nsh add`), `nsh check`, `nsh test` (headless), `nsh build` (dev & `--release`) | `nsh` 0.9.0 CLI only (TypeScript 7.0.2 auto-cached by `nsh check`); consumer `tsconfig.json` needs `"allowImportingTsExtensions": true` | **No** *(verified with `rustc`/`cargo` removed from `PATH`)* | **No** | **No** |
| TSX consumer `nsh package --target web` | `nsh` 0.9.0 CLI + `web` prebuilt runtime component (`nsh-web.tar.gz`) | **No** *(verified without `rustc`/`cargo`)* | **No** | **No** |
| TSX consumer `nsh package --target linux` (prebuilt runner) | `nsh` 0.9.0 CLI (bundles `runtime/linux/nsh-linux-app`) | **No** *(verified without `rustc`/`cargo`; falls back cleanly to prebuilt runner)* | **No** | **No** |
| TSX consumer `nsh package --target linux` (feature-pruned runner) | `nsh` 0.9.0 CLI + Rust (`cargo`/`rustc`) + GTK4/glib/WebKitGTK dev libs | Optional (only to prune prebuilt runner size) | **No** | `glib-2.0`, `gtk4`, `webkitgtk-6.0` (absent on this headless VM) |
| Crate packaging (`cargo package`) | Rust 2024 toolchain (`rustc` + `cargo`) | Yes | **No** | **No** |
| Asset regeneration / verification (`tools/`) | Node.js + npm (`npm ci --ignore-scripts && npm run check`) | **No** | Yes (maintainers / CI only) | **No** |

**Important NSH 0.9.0 Lock/Upgrade Pin Note:** NSH 0.9.0 caches locked Git packages under directories keyed by package version (`nsh.json` `"version"`). Any release changing installed code must bump `Cargo.toml` and `nsh.json` together to a fresh version so cached consumers do not reuse an older revision.

---

## 6. Repository Baseline Measurements (`d764f8d`)

### 6.1 `tools/` Asset Verification

Commands run in clean snapshot `$SNAP/tools` (matching `.github/workflows/ci.yml`):

```sh
npm --prefix "$SNAP/tools" ci --ignore-scripts
npm --prefix "$SNAP/tools" run check
```

| Check | Clean Elapsed | Warm Elapsed | Result / Size |
| --- | ---: | ---: | --- |
| `npm ci --ignore-scripts` | `7.965 s` | — | 3 packages (`@fontsource-variable/inter@5.3.2`, `@fontsource-variable/jetbrains-mono@5.3.1`, `lucide-static@1.91.0`), 0 vulnerabilities, `79 MB` `node_modules` |
| `npm run check` (`node generate.mjs --check`) | `0.278 s` | `0.275 s` | Pass (verifies `lucide.ts`, `fonts.ts`, and all 3 `LICENSE-*.txt` files) |

### 6.2 `cargo package` & Rust Crate Baseline

Commands run in clean snapshot `$SNAP`:

```sh
test "$(jq -r .version nsh.json)" = "$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[0].version')"
cargo tree --edges all --format "{p} {f}"
cargo package
cargo check && cargo build --release
cargo check --target wasm32-unknown-unknown && cargo build --target wasm32-unknown-unknown --release
```

| Command | Clean Elapsed | Warm Elapsed | Output / Artifact Size |
| --- | ---: | ---: | --- |
| `cargo package` | `0.324 s` | `0.170 s` | **67 files**, `327.4 KiB` (`335,244 B` unpacked dir), **`154,757 B` (`151.1 KiB`)** `.crate` |
| `cargo check` (host `x86_64-unknown-linux-gnu`) | `0.190 s` | `0.039 s` | Pass (`0` deps, `0` features) |
| `cargo build --release` (host) | `0.096 s` | `0.040 s` | `libnsh_design.rlib`: `23,274 B` |
| `cargo check --target wasm32-unknown-unknown` | `0.110 s` | `0.045 s` | Pass (`0` deps, `0` features) |
| `cargo build --target wasm32-unknown-unknown --release` | `0.113 s` | `0.043 s` | `libnsh_design.rlib`: `21,704 B` |

- `cargo tree --edges all --format "{p} {f}"`: `nsh-design v0.3.2` (single root node; zero dependencies; zero features; zero QuickJS).
- `cargo package --list` (**67 files**):
  - Metadata & legal (9): `.cargo_vcs_info.json`, `Cargo.lock`, `Cargo.toml`, `Cargo.toml.orig`, `LICENSE`, `LICENSE-MIT-repo-harness`, `NOTICE`, `README.md`, `nsh.json`
  - Rust source (1): `src/lib.rs`
  - Generated assets & licenses (5): `src/generated/LICENSE-Inter.txt`, `src/generated/LICENSE-JetBrainsMono.txt`, `src/generated/LICENSE-Lucide.txt`, `src/generated/fonts.ts`, `src/generated/lucide.ts`
  - TypeScript/TSX sources (52): `src/{alert,avatar,badge,button,card,checkbox,collapsible,context-menu,dialog,dropdown-menu,empty,field,hover-card,icon-button,icon,input-group,input,item,kbd,label,liquid,modal,popover,progress,radio-group,resizable,scroll-area,select,separator,sheet,sidebar,skeleton,sonner,spinner,switch,tabs,textarea,toggle,tooltip,typography,utils}.tsx` and `src/{controls,families,index,material,motion,overlay,popup,refraction,themes,tokens,touch}.ts`.

### 6.3 `examples/gallery` Baseline

**Gallery Behavior & Test Coverage:**
- 4 interactive tabs (`Components`, `Icons`, `Typography`, `Glass`), 5 themes (4 presets: Soft, Blueprint, Studio, Lime + app-owned `Grove` in `examples/gallery/brands.ts`), light/dark toggle, clipboard capability (`capabilities.clipboard: true`), responsive breakpoints (`< 360`, `< 440`, `>= 820`).
- **6 headless test files · 39 tests (all 39 pass):**
  1. `brand.test.tsx` (5 tests): immutable `mergeTokens`/`designTheme` layer composition; live font/surface/radius switching without remount in light & dark while preserving typed field value; host `fontStacks` CJK fallback scoping; gallery Grove ↔ Soft switch preserving control selection.
  2. `contrast.test.tsx` (2 tests): WCAG ≥ 4.5:1 contrast check across all 5 themes in light & dark (secondary text, translucent floating glass over black/white, 5 badge variants, primary & destructive buttons at rest and hover over page/card/muted).
  3. `controls.test.tsx` (3 tests): `setControlDefaults` & reset without remounting `Card`; reactive `Foreground` & `Icon` independent tint/size overrides + `loadFonts()`; `ProgressSegments` filtering NaN/nonpositive values & `Meter` clamping.
  4. `gallery.test.tsx` (9 tests): field edit + dialog preview flow; switch/checkbox/radio/progress state sync; theme/scheme switch preserving open snippet & selection; icon catalog search/sizing/snippet/empty reset; typography CJK fallback & prose/code separation; layout bounds inside 320, 390, 760, and 1260 pt windows.
  5. `material.test.tsx` (7 tests): `glassMaterial()` platform matrix; `canRefract()` platform matrix; `liquidGlassTokens` tuning; selection/zero-depth/zero-blur precedence over lens; host glass color override & reduced transparency; floating button state/material across 320 & 1100 pt widths.
  6. `overlays.test.tsx` (13 tests): Dialog naming/backdrop/Escape; menu-opened Dialog taking first Escape; Sheet naming & focus on close button; Select combobox `testID` & uncontrolled trigger state; `DropdownMenuSub` naming & activation; phone ergonomics (44 pt iOS / 48 dp Android / compact macOS rows, phone toast width & home-indicator inset, desktop 360 pt toast, Sheet safe-area insets, Dialog phone gutter).

**Measured Timings & Output Sizes (`examples/gallery`, clean = `.nsh/` deleted; TS 7.0.2 already in `~/.cache/nsh`):**

| Command | Clean Elapsed | Warm Elapsed | Key Output / Sizes |
| --- | ---: | ---: | --- |
| `nsh check` | `0.292 s` | `0.327 s` | Exit 0 (0 errors; generates `.nsh/types/nsh-design*.d.ts`) |
| `nsh test` | `7.873 s` | `7.864 s` | `39 tests: 39 passed, 0 failed` (bundles 6 fixtures/app) |
| `nsh build` (dev, CI default) | `0.147 s` | `0.130 s` | `bundle.js`: `240,668 B` (`235.0 KB`), `bundle.nshc`: `439,813 B` (`429.5 KB`), `bundle.js.map`: `351,161 B`, `app.json`: `29 B`, `capabilities.json`: `175 B` |
| `nsh build --release` | `0.142 s` | `0.146 s` | `bundle.js`: `200,063 B` (`195.4 KB`), `bundle.nshc`: `217,883 B` (`212.8 KB`), `bundle.js.map`: `357,945 B` |
| `git diff --exit-code -- examples/gallery/nsh.lock` | — | — | Exit 0 (unchanged) |
| `nsh package --target linux` (prebuilt runner, no Rust) | `4.530 s` | — | `NSH Design.tar.gz`: `24,574,326 B` (`NSHDesign` runner: `54,747,192 B`, `bundle.nshc`: `217,883 B`) |
| `nsh package --target web` (pruned WASM, no Rust) | `22.379 s` | `24.443 s` | Total site `7.5 MB` (`13,634,720 B` incl. `.gz`/`.br`) · `nsh.*.wasm`: `5,999,162 B` (`1,936,087 B` gz / `1,426,121 B` br) · `nsh-woff.*.wasm`: `274,707 B` (`79,261 B` br) · `app.*.js`: `200,159 B` (`109,843 B` br) |

---

## 7. Minimal TSX Consumers Benchmark (`d764f8d`)

Four minimal fresh TSX apps were created in `$SCRATCH/consumers/` by [`bench_consumers.py`](./bench_consumers.py) (raw JSON output in [`consumers-baseline.json`](./consumers-baseline.json)):

1. **`minimal-root`** — imports `Badge, Button, Card, Icon, Switch` from `"nsh-design"` (matches README minimal app + D1 controls).
2. **`text-only`** — imports `fonts, Text` from `"nsh-design/typography"`.
3. **`liquid-glass`** — imports `Button` from `"nsh-design"`, `canRefract, liquidGlassTokens` from `"nsh-design/liquid"`, and `designTheme, mergeTokens` from `"nsh-design/themes"`.
4. **`helper-only`** *(bonus for PR #18 D1 packaging decision)* — imports only `cardVariants, cn` from `"nsh-design"` and `designTheme` from `"nsh-design/themes"` on a host-owned `<View>`.

### 7.1 Exact Setup & Benchmark Commands

For each consumer directory `<app>`:

```sh
nsh init --template ts --name "<Name>" "<app>"
# inside <app>:
nsh add --path "$SNAP"
# enable compilerOptions.allowImportingTsExtensions = true in tsconfig.json
# write App.tsx

# Clean = rm -rf .nsh before command; Warm = immediate second invocation
nsh check
nsh build
nsh build --release

# Zero-Rust verification (rustc/cargo stripped from PATH):
PATH="$NO_RUST_PATH" nsh check
PATH="$NO_RUST_PATH" nsh build --release
PATH="$NO_RUST_PATH" nsh package --target linux -o "$OUT_LINUX" .
PATH="$NO_RUST_PATH" "$NSH_WEB" package --target web -o "$OUT_WEB" .
```

Every consumer generates the same `nsh.lock` (`version: 2`) pinning `nsh-design@0.3.2` with its 6 exports and zero native Rust module metadata.

### 7.2 Elapsed Timings (Clean vs Warm)

| Consumer | `init` | `add` | `check` (clean / warm) | `build` dev (clean / warm) | `build --release` (clean / warm) | No-Rust `check` / `build --release` | `package --target linux` (no-Rust) | `package --target web` (clean / warm, no-Rust) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `minimal-root` | `0.061 s` | `0.009 s` | `0.222 s` / `0.239 s` | `0.113 s` / `0.106 s` | `0.133 s` / `0.108 s` | `0.251 s` / `0.139 s` | `4.716 s` | `17.654 s` / `17.187 s` |
| `text-only` | `0.067 s` | `0.012 s` | `0.238 s` / `0.181 s` | `0.082 s` / `0.085 s` | `0.081 s` / `0.074 s` | `0.158 s` / `0.074 s` | `4.625 s` | `14.691 s` / `15.839 s` |
| `liquid-glass` | `0.061 s` | `0.008 s` | `0.225 s` / `0.238 s` | `0.120 s` / `0.105 s` | `0.128 s` / `0.104 s` | `0.216 s` / `0.104 s` | `4.568 s` | `20.148 s` / `20.366 s` |
| `helper-only` | `0.065 s` | `0.008 s` | `0.248 s` / `0.222 s` | `0.114 s` / `0.116 s` | `0.102 s` / `0.102 s` | `0.311 s` / `0.104 s` | `4.466 s` | `16.443 s` / `16.402 s` |
| `examples/gallery` | — | — | `0.292 s` / `0.327 s` | `0.147 s` / `0.130 s` | `0.142 s` / `0.146 s` | — | `4.530 s` | `22.379 s` / `24.443 s` |

### 7.3 Bundle & Packaged Artifact Sizes (Bytes)

| Consumer | Dev `bundle.js` | Dev `bundle.nshc` | Release `bundle.js` | Release `bundle.nshc` | Linux `.tar.gz` (prebuilt runner) | Web `app.*.js` (raw / br) | Web pruned `nsh.*.wasm` (raw / gz / br) | Web `nsh-woff.*.wasm` (raw / br) | Web Site (uncomp.) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `minimal-root` | `53,966` | `77,996` | `42,947` | `49,043` | `24,462,284` | `43,043` / `11,038` | `4,720,145` / `1,555,858` / `1,145,871` | *(none)* | `6.1 MB` |
| `text-only` | `121,636` | `124,384` | `120,167` | `121,099` | `24,535,192` | `120,239` / `89,916` | `4,144,868` / `1,402,610` / `1,041,273` | `274,858` / `79,391` | `5.7 MB` |
| `liquid-glass` | `56,821` | `73,473` | `45,503` | `50,956` | `24,466,767` | `45,599` / `12,350` | **`5,667,759`** / `1,857,688` / **`1,370,738`** | *(none)* | `7.0 MB` |
| `helper-only` | `9,745` | `10,049` | `5,277` | `6,142` | `24,446,437` | `5,373` / `1,952` | `4,684,090` / `1,544,784` / `1,137,607` | *(none)* | `6.0 MB` |
| `examples/gallery` | `240,668` | `439,813` | `200,063` | `217,883` | `24,574,326` | `200,159` / `109,843` | `5,999,162` / `1,936,087` / `1,426,121` | `274,707` / `79,261` | `7.5 MB` |

> Prebuilt unpruned runtime reference sizes: `nsh-linux-app` = `54,747,192 B` (`52.2 MiB`), `nsh-browser.wasm` = `43 MB` (`nsh-dev.wasm` = `19 MB`).

### 7.4 Resolved Dependency & Native Feature Trees + Shader Isolation Proof

Verified both by inspecting the emitted `bundle.js` / `bundle.nshc` and by capturing NSH 0.9.0's own `nsh package --target linux -v` feature-resolution output (`crates/nsh-cli/src/native_features.rs`):

| Consumer | External `nsh/base` Imports in Bundle | Emitted Native Elements (`element(...)`) | Resolved NSH Runner Cargo Features (`--no-default-features --features ...`) | `shader` Feature Decision | WGSL `sample_backdrop` in `.js`/`.nshc` | Embedded WOFF2 Fonts (`d09GMgAB`) | Lucide SVG `shapes` |
| --- | --- | --- | --- | --- | :---: | :---: | :---: |
| `minimal-root` | `Button`, `Switch` | `image`, `text`, `view` | `js,svg,net,webp` | `leave out shader: nothing reachable uses it` | **No** | **No** | Yes *(via `Icon` & `Button`→`Spinner`)* |
| `text-only` | *(none)* | `text`, `view` | `js,svg,net,webp` | `leave out shader: nothing reachable uses it` | **No** | **Yes** (Inter + JetBrains Mono) | **No** |
| `helper-only` | *(none)* | `text`, `view` | `js,svg,net,webp` | `leave out shader: nothing reachable uses it` | **No** | **No** | **No** |
| `liquid-glass` | `Button` | `image`, **`shader`**, `text`, `view` | `js,shader,svg,net,webp` | **`keep shader: the app links nsh_feature_shader`** | **Yes** | **No** | Yes *(via `Button`→`Spinner`→`Icon`)* |
| `examples/gallery` | `Button`, `Checkbox`, `Dialog`, `Progress`, `Radio`, `RadioGroup`, `Select`, `Slider`, `Switch`, `Tab`, `Tabs`, `Tooltip` | `image`, `input`, `scroll`, **`shader`**, `text`, `view` | `js,shader,svg,net,webp` | **`keep shader: the app links nsh_feature_shader`** | **Yes** | **Yes** | Yes |

All 14 other optional NSH runner features (`editor`, `rich-editor`, `plot`, `term`, `emoji-picker`, `highlight`, `math`, `zlib`, `crypto`, `websocket`, `updater`, `webview`, `sound`, `media`) are `leave out` across all five apps.

**Key Findings Confirmed for D0 & D1:**
1. **Default & text-only shader isolation holds cleanly:** Neither `minimal-root` (`nsh-design`), `text-only` (`nsh-design/typography`), nor `helper-only` (`cardVariants`/`cn` + `nsh-design/themes`) pulls in `Shader`, `shadersAvailable`, WGSL `sample_backdrop`, or NSH's `shader` feature.
2. **Measured cost of opt-in `nsh-design/liquid`:** Importing `nsh-design/liquid` enables `nsh_feature_shader` / `shader`, adding **`+947,614 B` raw (`+20.1%`) / `+301,830 B` gzip (`+19.4%`) / `+224,867 B` brotli (`+19.6%`)** to the pruned WebAssembly runtime (`4,720,145 B` → `5,667,759 B`) and `+2,556 B` to release `bundle.js` (`+1,913 B` to `.nshc`).
3. **Asset tree-shaking & granularity:**
   - Embedded WOFF2 fonts (`~118 KB` base64 in `fonts.ts`, plus `275 KB` `nsh-woff.*.wasm` on Web) are included **only** when `nsh-design/typography` is imported (`text-only`, `gallery`).
   - `helper-only` (`cardVariants` + `cn` + `designTheme`) tree-shakes to just `5,277 B` JS (`1,952 B` brotli) with zero icons, zero fonts, and zero `nsh/base` imports.
   - Note that importing `Button` alone (`liquid-glass`) currently brings `src/generated/lucide.ts` (`~32 KB`, all 197 shapes) transitively through `Button` → `Spinner` → `Icon` (`loader-circle`).
4. **D1 Packaging Comparison Anchor:** In `0.3.2`, a fresh TSX consumer needs **zero Rust toolchain**, installs in `~0.07 s` (`init` + `add`), typechecks in `~0.23 s`, builds QuickJS bytecode in `~0.10–0.13 s`, packages prebuilt Linux in `~4.6 s`, and packages pruned Web WASM in `~15–20 s`. In D1, compare these exact numbers on the same machine & NSH `0.9.0` binary against the Rust-native candidate (especially checking whether adding `#[native_module]` forces Rust compilation for prebuilt-host TSX consumers and helper-only imports).

---

## 8. Saved Scratch Artifacts for Reproducibility

All baseline artifacts live in `/home/antigravity/.gemini/jetski/brain/v1/default/jetski_remote_agents_3p_devbox/06d85ba6-becf-4add-87f6-c82e4e2d6915/scratch/baseline-0.3.2/`:

- `report.md` — this report
- `repo-d764f8d/` — clean archived snapshot of `aimpact-inc/nsh-design@d764f8d`
- `bench_consumers.py` — reproducible benchmark harness for the 4 minimal TSX consumers
- `consumers/{minimal-root,text-only,liquid-glass,helper-only}/` — generated minimal TSX consumer apps
- `consumers-baseline.json` — structured JSON timing, byte-size, and bundle-marker output
- `exports-inventory.json` — machine-extracted export inventory for all 6 `nsh.json` entries
- `pkg-linux/` and `pkg-web/` — packaged Linux and pruned Web/wasm32 artifacts
