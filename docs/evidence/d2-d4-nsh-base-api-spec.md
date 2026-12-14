# NSH 0.9.0 `nsh-base` & `nsh-core` Exact Rust API Spec for D2–D4 + Wave 3 Parallel Worker Split

Prepared by `nsh-research` (read-only) directly from `longbridge/nsh` tag `v0.9.0` source files (`crates/nsh-core/src/element/{host,builder,element_ref,ambient,mod}.rs`, `crates/nsh-base/src/{lib,checkbox,radio,switch,progress,select,tabs,tooltip,navigation,alert_dialog,popover,sheet,menu,hover_card,popup}.rs`, `crates/nsh-base/src/toast/{root,stack,manager}.rs`), cross-referenced against `aimpact-inc/nsh-design/src/*` and `examples/gallery/{controls,overlays}.{test,fixture}.tsx`.

---

## 0. Common NSH 0.9.0 Imports & Shared Traits (Compiler-Verified Paths)

**Important:** Several types used by D2–D4 are **not** in `nsh_core::prelude::*` and require explicit paths:

| Type / Function | Exact Import Path | Notes |
|---|---|---|
| `Input`, `input` | `nsh_base::{Input, input}` (re-export of `nsh_core::element::{Input, input}`) | Host element; no separate `InputProps` component struct in `nsh-base`. |
| `AutoFill` | `nsh_core::element::AutoFill` | **Not in prelude!** Maps to TSX `autoComplete`. |
| `AutoCapitalize`, `KeyboardType`, `ReturnKeyType`, `SubmitBehavior`, `PasteBehavior`, `Composition`, `Selection`, `ModalAnimation`, `ModalPresentation`, `Placement`, `Align`, `EdgeInsets`, `Points`, `PointerEvents`, `AccessibilityRole`, `AccessibilityState`, `ElementRef`, `Slot`, `Children`, `Prop`, `Style` | `nsh_core::prelude::*` | In prelude. |
| `ElementTarget` | `nsh_core::element::ElementTarget` | **Not in prelude!** `From<ElementRef> for Option<ElementTarget>` and `JsValue` (TS: `ViewRef`). Used by `accessibility_described_by` and `Popover::anchor`. |
| `Checked`, `AccessibilityValue` | `nsh_core::{Checked, AccessibilityValue}` | **Not in prelude!** Used for checkbox/radio/switch states and progressbar values. |
| `Axis` | `nsh_core::geometry::Axis` | **Not in prelude!** Used by `RadioGroupProps::axis` and `TabsProps::orientation`. |
| `OpenChangeReason` | `nsh_base::OpenChangeReason` | Shared across `Select`, `Tooltip`, `Popover`, `Sheet`, `Menu`, `ContextMenu`, `Submenu`, `HoverCard`. Variants: `TriggerPress`, `PressOutside`, `BackdropPress`, `Swipe`, `Cancel`, `Select`, `Hover`, `Focus`, `LongPress`, `ContextMenu`, `InputChange`. |
| Per-runtime state | `nsh_core::prelude::{global, try_global, provide_context, use_context}` | `global::<G>()` is per-surface/engine (never process-global). |
| Platform / env | `nsh_core::prelude::{os, is_desktop, idiom, dark, reduce_motion, safe_area, input_modality, tokens, set_tokens}` | `is_desktop()`, `os() == Os::Android` drive phone touch targets (`44 pt` iOS, `48 dp` Android, `0` desktop). |

### Key `Element` / `Accessible` / `Interactive` / `ElementRef` Hooks (`nsh-core`)
- **`Element` / `ComponentBuilder`:** `.test_id(&str)`, `.element_ref(&ElementRef)`, `.app_class(impl IntoReactive<Option<SharedString>>)`, `.inline_style(Style)`, `.tooltip(impl IntoTooltip)`, `.focusable(bool)`, `.hit_slop(EdgeInsets)`
- **`Accessible`:** `.accessible(bool)`, `.label(SharedString)`, `.optional_label(Option<SharedString>)`, `.hint(SharedString)`, `.optional_hint(Option<SharedString>)`, `.accessibility_description(SharedString)`, `.optional_accessibility_description(Option<SharedString>)`, `.role(AccessibilityRole)`, `.accessibility_state(AccessibilityState)`, `.accessibility_level(u32)`, `.accessibility_orientation(Option<Axis>)`, `.accessibility_described_by(&ElementRef)`, `.accessibility_described_by_target(Option<ElementTarget>)`, `.accessibility_value(Option<AccessibilityValue>)`, `.accessibility_elements_hidden(bool)`
- **`Interactive`:** `.disabled(bool)`, `.on_press(...)`, `.on_focus(...)`, `.on_blur(...)`
- **`ElementRef` commands:** `.focus()`, `.focus_back(from)`, `.focus_past(from, forward)`, `.focus_back_origin()`, `.blur()`, `.set_selection(start, end)`, `.insert_text(s)`, `.commit_composition()`, `.set_accessibility_focus()`, `.node() -> Option<NodeId>`

---

## 1. D2 (#14) — Forms & Progress Exact Rust APIs

All D2 primitives come from `nsh-core = "0.9"` and `nsh-base = { version = "0.9", default-features = false }` (`parts::core`).

### 1.1 `Input` (Root Styled vs `nsh-design/typography`) & `Textarea` (+ `Field`, `InputGroup`, `Label`)

**NSH 0.9 Primitive:** `nsh_base::input() -> Input` (re-exported from `nsh_core::element::input`).

- **Builder methods (`crates/nsh-core/src/element/host.rs:746-977`):**
  - Value & text: `.value(impl IntoReactive<String>)`, `.default_value(impl IntoReactive<String>)`, `.placeholder(impl IntoReactive<String>)`, `.placeholder_color(Hsla)`, `.selection_color(Hsla)`, `.caret_color(Hsla)`, `.max_length(u32)` (counted in Unicode scalar `char`s)
  - Mode & editability: `.masked(bool)` (`type="password"`), `.multiline(bool)` (`Textarea`), `.readonly(bool)`, `.disabled(bool)` (from `Interactive`), `.auto_focus(bool)`, `.select_text_on_focus(bool)`, `.caret(bool)`, `.scrollbar(ScrollbarSetting)`, `.selected_range((u32, u32))`
  - Phone keyboards & autofill: `.keyboard_type(KeyboardType)`, `.keyboard_appearance(KeyboardAppearance)`, `.return_key_type(ReturnKeyType)`, `.auto_capitalize(AutoCapitalize)`, `.auto_correct(bool)`, `.auto_fill(AutoFill)` (**note:** TSX prop name is `autoComplete`, Rust method is `.auto_fill(...)`!), `.submit_behavior(SubmitBehavior)`, `.paste_behavior(PasteBehavior)`, `.paste_max_size(u64)`, `.input_accessory(String)`
  - Events: `.on_change(|s: &str| ...)`, `.on_submit(|s: &str| ...)`, `.on_key_press(|k: &str| ...)`, `.on_composition_change(|c: &Composition| ...)` (IME!), `.on_selection_change(|s: &Selection| ...)`, `.on_caret_move(|e: &CaretEvent| ...)`, `.on_paste(|e: &PasteEvent| ...)`, `.on_content_size_change(|sz: &Size<Points>| ...)`, `.on_focus(...)`, `.on_blur(...)`
  - Accessibility: `.optional_label(...)`, `.optional_hint(...)`, `.accessibility_described_by_target(Option<ElementTarget>)`, `.accessibility_state(AccessibilityState { disabled, invalid, .. })`

- **Critical Controlled vs Uncontrolled Pitfall:**
  - `Input::value` takes `String` (not `Option<String>`). Calling `.value(move || props.value.get().unwrap_or_default())` on an **uncontrolled** input would lock it to `""`!
  - Check controlled mode at mount (`let controlled = props.value.get_untracked().is_some();`) and use `.when(controlled, |el| el.value(move || props.value.get().unwrap_or_default()))` and `.when(!controlled, |el| el.when_some(props.default_value.get_untracked(), |el, v| el.default_value(v)))`. Same `.when_some(...)` pattern for optional `placeholder`, `max_length`, `keyboard_type`, `return_key_type`, `auto_capitalize`, `auto_correct`, `auto_fill`, `submit_behavior`.

- **Parity Rules (`src/input.tsx`, `src/textarea.tsx`, `src/typography.tsx`, `src/field.tsx`, `src/input-group.tsx`, `src/label.tsx`):**
  - **Two distinct `Input` contracts:**
    1. `nsh-design/typography` `Input`: unstyled font-aware `input()` applying ONLY `prose()` (`font_family` with CJK fallback stack, `FontSmoothing::Antialiased`, `letter_spacing(px(tracking))`). Heavily used by `nsh-dev-ui` (30+ files)!
    2. Root `nsh-design` `Input`: styled with `field_frame(invalid)` (`rounded-md border bg-transparent shadow-xs dark:bg-input/30`, invalid `border-destructive ring-[3px] ring-destructive/20 dark:ring-destructive/40` vs `border-input`, `motion.color`, `focusRing`, `disabled:opacity-50`) + `field_text(defaults)` (`text-sm text-foreground placeholder:text-muted-foreground` + optional `controlDefaults().fieldFont`) + `size` (`sm` → `h-8`, `default` → `h-9`, `min-w-0 px-3`) + optional `mono` (`font-mono`).
  - `disabled` MUST set BOTH `.disabled(disabled)` AND `.readonly(readonly || disabled)`!
  - `Textarea` wraps `TextareaBase` (`multiline(true)`, `frame = "min-h-16 px-3 py-2" + field_frame(invalid)`).
  - `InputGroup`: `InputGroup` (`focusWithinRing`, `invalid` ring, `disabled` opacity-50), `InputGroupInput` (borderless `flex-1 self-stretch min-w-0 bg-transparent px-2`, `fieldText()`), `InputGroupTextarea` (`TextareaBase` with `frame = "min-h-12 max-h-60 self-stretch bg-transparent px-3 pt-3 pb-1"`), `InputGroupAddon` (`block-end` `min-h-11 px-3 pb-2`, `inline-start` `pl-2.5`, `inline-end` `pr-2`), `InputGroupButton` (`Button` default `variant="ghost" size="icon-xs"`).
  - `Field` / `FieldSet` / `FieldLegend` (`role="header" accessibilityLevel=3`) / `FieldGroup` / `FieldContent` / `FieldLabel` (`Label` with required `*` hidden from screen readers in `statusText().danger`) / `FieldDescription` / `FieldError` (`role="alert"`, renders nothing when falsy): pure layout/composition wrappers over `view()` / `text()` — expose Rust builders for Rust gallery forms while keeping thin TSX composition.
  - **Live brand/scheme test:** switching brand or light/dark while editing MUST NOT remount `Input`/`Textarea` — value, focus, selection, and IME composition survive intact.

### 1.2 `Checkbox`

**NSH 0.9 Primitive:** `nsh_base::{checkbox, Checkbox, CheckboxElement, CheckboxProps, CheckboxEvent}` (`crates/nsh-base/src/checkbox.rs`).

- **Props (`CheckboxProps`):**
  - `checked: Prop<bool>` (default `false`), `indeterminate: Prop<bool>` (default `false` — wins over `checked`, reports `Checked::Mixed`), `disabled: Prop<bool>` (default `false`), `invalid: Prop<bool>` (default `false`)
  - `checked_style: Prop<Style>`, `indeterminate_style: Prop<Style>`
  - `accessibility_label: Prop<Option<SharedString>>`, `accessibility_hint: Prop<Option<SharedString>>`, `accessibility_described_by: Prop<Option<ElementTarget>>`, `role: Prop<Option<AccessibilityRole>>` (default `Checkbox`)
  - `hit_slop: Prop<EdgeInsets>`
  - `indicator_class: Prop<Option<SharedString>>`, `indicator_style: Prop<Style>`, `indicator: Prop<Option<Slot>>`
  - `children: Prop<Children>`
- **Events (`CheckboxEvent`):**
  - `Change(bool)` (`#[args(checked)]` → TSX `onChange({ checked })`; `true` from unchecked or indeterminate, `false` from checked).
- **Parity Rules (`src/checkbox.tsx`, `overlays.test.tsx`):**
  - Standalone (no `label`): `hit_slop = touch_slop(16.0)` (`14 pt` on iOS, `16 dp` on Android, `0` on desktop).
  - Labeled (`label` set): `hit_slop = 0`, root class includes `touch_row()` (`min-h-11` on iOS ≥44 pt, `min-h-12` on Android ≥48 dp, `""` on desktop).
  - Indicator box: `size-4 items-center justify-center rounded-[4px] border shadow-xs dark:bg-input/30` + invalid `border-destructive` vs `border-input` + `checked:`/`indeterminate:` `border-primary bg-primary` + `motion.color`; renders `Icon("minus" | "check")` (`size-3.5 text-primary-foreground`) inside when `checked || indeterminate`.
  - `accessibilityLabel` defaults to `label`.

### 1.3 `RadioGroup` & `RadioGroupItem`

**NSH 0.9 Primitives:** `nsh_base::{radio_group, RadioGroup, RadioGroupProps, radio, Radio, RadioProps, RadioEvent}` (`crates/nsh-base/src/radio.rs`).

- **`RadioGroupProps`:** `axis: Prop<Option<Axis>>` (read once at mount!), `accessibility_label: Prop<Option<SharedString>>`, `accessibility_described_by: Prop<Option<ElementTarget>>` (propagated automatically to each child `Radio` via internal `RadioGroupContext`!), `children: Prop<Children>`. Events: `NoEvent`.
- **`RadioProps`:** `checked: Prop<bool>`, `disabled: Prop<bool>`, `checked_style: Prop<Style>`, `accessibility_label: Prop<Option<SharedString>>`, `hit_slop: Prop<EdgeInsets>`, `children: Prop<Children>`.
- **`RadioEvent`:** `Change(bool)` (`#[args(checked)]`; emitted ONLY when unchecked radio is activated or arrow-focused, always `true`).
- **Parity Rules (`src/radio-group.tsx`, `overlays.test.tsx`):**
  - `RadioGroup` provides selected `value` + `select` callback via context (`gap-1`, plus `flex-row flex-wrap` when `axis == Horizontal`).
  - `RadioGroupItem` wraps `nsh_base::radio()` with `flex-row items-center gap-3 rounded-md px-3 py-2 hover:bg-accent disabled:opacity-50` + `touch_row()` (≥44 pt iOS / ≥48 dp Android / compact desktop) + `motion.color` + `focusRing`.
  - Disc (`<testID>-disc`, `accessibilityElementsHidden`, `size-4 rounded-full border shadow-xs`) & inner dot (`<testID>-dot`): follows `controlDefaults().radioIndicator`: `"solid"` (`bg-primary`, `size-1.5 bg-primary-foreground`) vs `"ring"` (`border-primary dark:bg-input/30`, `size-2 bg-primary`).
  - Supports `leading` slot, `label`, optional `description`, and trailing `children`.

### 1.4 `Switch`

**NSH 0.9 Primitive:** `nsh_base::{switch, Switch, SwitchProps, SwitchEvent}` (`crates/nsh-base/src/switch.rs`).

- **`SwitchProps`:** `checked: Prop<bool>`, `disabled: Prop<bool>`, `checked_style: Prop<Style>`, `accessibility_label: Prop<Option<SharedString>>`, `accessibility_hint: Prop<Option<SharedString>>`, `accessibility_described_by: Prop<Option<ElementTarget>>`, `hit_slop: Prop<EdgeInsets>`, `track_class: Prop<Option<SharedString>>`, `track_style: Prop<Style>`, `thumb_class: Prop<Option<SharedString>>`, `thumb_style: Prop<Style>`, `children: Prop<Children>`.
- **`SwitchEvent`:** `Change(bool)` (`#[args(checked)]` → toggles `!checked`).
- **Parity Rules (`src/switch.tsx`, `controls.test.tsx`):**
  - `size`: `"default"` (track `h-[18px] w-8`, thumb `checked:translate-x-3.5`) vs `"lg"` (track `h-6 w-11 p-1`, thumb `checked:translate-x-5` + `colorClass("bg", "switch-thumb", "bg-white")`, `hit_slop = 8.0`).
  - `nsh-dev-ui` re-exports `Switch` directly from `"nsh-design"` (`src/parts.tsx`)! Keep exact props (`onChange?: (checked: boolean) => void`, note TSX prop unwraps `e.checked`!).

### 1.5 `Progress`, `ProgressSegments`, `Meter`

**NSH 0.9 Primitive:** `nsh_base::{progress, Progress, ProgressProps}` (`crates/nsh-base/src/progress.rs`, `NoEvent`).

- **`ProgressProps`:** `value: Prop<f32>` (0..100 clamped; `NaN` → 0), `indeterminate: Prop<bool>`, `accessibility_label: Prop<Option<SharedString>>`, `track_class: Prop<Option<SharedString>>`, `track_style: Prop<Style>`, `indicator_class: Prop<Option<SharedString>>`, `indicator_style: Prop<Style>`, `children: Prop<Children>`.
- **Note on `accessibilityValue.text`:** `nsh_base::Progress` sets `AccessibilityValue { min: Some(0.0), max: Some(100.0), now, text: None }`. Because `nsh-design`'s `Progress` exposes `valueText: string` to screen readers (`accessibilityValue={{ min: 0, max: 100, now, text: valueText }}`), `nsh-design` wraps `<BaseProgress>` inside an `accessibility_elements_hidden(true)` container and puts `accessible(true).role(Progressbar).accessibility_value(...)` on the outer `view()` — keep this exact pattern in Rust!
- **Parity Rules (`src/progress.tsx`, `controls.test.tsx`):**
  - `controlDefaults().progressColor === "progress"` uses `bg-progress/20` & `bg-progress` instead of `bg-primary/20 dark:bg-muted` & `bg-primary`; `tone === "warning"` uses `bg-warning/20` & `bg-warning`.
  - `size`: `"sm"` (`h-1`) vs `"default"` (`h-2`); indeterminate indicator adds `w-1/3 animate-pulse motion-reduce:animate-none`.
  - `ProgressSegments`: filters `!v.is_finite() || v <= 0.0`, computes percentage widths `v / total * 100%`, renders empty rail when total is 0, `<testID>-{success|warning|danger}` test IDs, `accessibilityElementsHidden`.
  - `Meter`: clamps non-finite/out-of-range values to `[0, 100]`, `track_class="h-1.5 rounded-full bg-muted"`, `indicator_class="h-full rounded-full bg-primary"`. Re-exported by `nsh-dev-ui`!

---

## 2. D3 (#15) — Selection & Navigation Exact Rust APIs

All D3 primitives live in `nsh-base = { version = "0.9", default-features = false }` (`parts::core`, `parts::select`, `parts::overlays`) + `nsh-core`.

### 2.1 `Select`

**NSH 0.9 Primitive:** `nsh_base::{select, Select, SelectProps, SelectEvent, SelectItem, SelectEntry, SelectGroup, SelectValue}` (`crates/nsh-base/src/select.rs`, `parts::select`).

- **Data types:**
  - `SelectItem { value: SharedString, title: SharedString, disabled: bool, group: Option<SharedString> }` (builders: `SelectItem::new(v, t).disabled(b).group(g)`)
  - `SelectValue`: `Uncontrolled | Controlled(Option<SharedString>)` (TS: `undefined` → `Uncontrolled`, `null` → `Controlled(None)`, `string` → `Controlled(Some(s))`!)
- **Key `SelectProps`:**
  - `items: Prop<Vec<SelectItem>>`, `value: Prop<SelectValue>`, `default_value: Prop<Option<SharedString>>`, `open: Prop<Option<bool>>`, `default_open: Prop<bool>`, `placeholder: Prop<Option<SharedString>>`, `disabled: Prop<bool>`, `accessibility_label: Prop<Option<SharedString>>`, `accessibility_described_by: Prop<Option<ElementTarget>>`
  - Placement: `placement: Prop<Placement>`, `align: Prop<Align>` (default `Align::Start`), `offset: Prop<Points>`, `margin: Prop<Points>`, `cover: Prop<Option<bool>>`
  - Styling: `popup_class`, `popup_starting_class`, `popup_ending_class`, `backdrop_class`, `list_class`, `group_class`, `item_class` (+ matching `*_style` props)
  - Slots: `trigger: Prop<Option<Slot>>`, `empty: Prop<Option<Slot>>`, `render_item: Prop<Option<Renderer<SelectEntry>>>`, `render_group: Prop<Option<Renderer<SelectGroup>>>`
- **`SelectEvent`:**
  - `Change(Option<SharedString>)` (`#[args(value)]`)
  - `QueryChange(SharedString)` (`#[args(query)]`)
  - `OpenChange(bool, OpenChangeReason)` (`#[args(open, reason)]`)
  - `Open`, `Close`, `Cancel`
- **Parity Rules (`src/select.tsx`, `overlays.test.tsx`):**
  - **Overlay tracking:** Calls shared single-owner `track_overlay(move || shown.get())` driven by `on_open_change`!
  - **Duplicate display titles across groups:** Trigger text formats `"{group} › {title}"` when `item.group` is `Some`; falls back to `placeholder` then `ui_strings().select`. Tracks uncontrolled `picked` signal so uncontrolled `Select` trigger updates immediately on selection (`overlays.test.tsx:64`).
  - **Trigger `testID` (Windows UIA AutomationId!):** `testID` MUST be placed on the `trigger` view (NOT on the outer `<BaseSelect>` wrapper!), because `nsh-base::Select` assigns `role="combobox"` and `name` to the trigger element (`overlays.test.tsx:57`). Chevron gets `<testID>-chevron`.
  - Trigger frame: `size == "sm" ? "h-8" : "h-9"`, `flex-row items-center justify-between gap-2 px-3 dark:hover:bg-input/50`, `field_frame(invalid)`; text `min-w-0 flex-1 line-clamp-1 text-sm`.
  - Popup classes: `offset = px(4.0)`, `popup_class = cn(popup_surface, "p-1")`, `popup_starting_class = motion.popupHidden`, `popup_ending_class = motion.popupHidden`, `list_class = "gap-0.5"`, `group_class = "px-2 py-1.5 text-xs text-muted-foreground"`, `item_class = cn(popup_item, "text-sm text-popover-foreground")` (phone `touch_row` ≥44/48 pt!).

### 2.2 `Tabs`, `TabsList`, `TabsTrigger`, `TabsContent`

**NSH 0.9 Primitives:** `nsh_base::{tabs, Tabs, TabsProps, tab, Tab, TabProps, TabEvent}` (`crates/nsh-base/src/tabs.rs`, `parts::core`).

- **`TabsProps`:** `orientation: Prop<Option<Axis>>` (read once at mount!), `indicator_class: Prop<Option<SharedString>>`, `indicator_style: Prop<Style>`, `accessibility_label: Prop<Option<SharedString>>`, `children: Prop<Children>`. Events: `NoEvent`.
  - Animated indicator uses `View::follow` + `Spring::new(280.0).damping_ratio(0.85)` automatically (instant under `reduce_motion()`).
- **`TabProps`:** `selected: Prop<bool>`, `disabled: Prop<bool>`, `selected_style: Prop<Style>`, `accessibility_label: Prop<Option<SharedString>>`, `accessibility_description: Prop<Option<SharedString>>`, `hit_slop: Prop<EdgeInsets>`, `children: Prop<Children>`.
- **`TabEvent`:** `Press` (fires on press OR arrow/Home/End roving focus — automatic activation!).
- **Parity Rules (`src/tabs.tsx`):**
  - 3 shared variants (`default`, `line`, `chips`):
    - `LIST_CLASSES`: `default`: `"h-9 flex-row items-center self-start rounded-lg bg-muted p-[3px]"`; `line`: `"h-9 flex-row items-center gap-1 self-start border-b border-border"`; `chips`: `"flex-row items-center gap-1 min-w-0"`.
    - `INDICATOR_CLASSES`: `default`: `"inset-y-[3px] rounded-md bg-background shadow-sm dark:border dark:border-input dark:bg-input/30"`; `line`: `"bottom-0 h-0.5 bg-foreground"`; `chips`: `"inset-y-0 rounded-md border border-border bg-background shadow-xs dark:border-input dark:bg-input/30"`.
  - `TabsList` passes `orientation = Some(Axis::Horizontal)`.
  - `TabsTrigger` provides reactive `Foreground` (`text-foreground` if selected else `text-muted-foreground`), renders string children with `min-w-0 shrink text-sm font-medium line-clamp-1`, forwards `ref`.
  - `TabsContent` mounts `view().app_class("flex-1")` inside `when(move || active() == value, ...)`.
  - Keep thin TSX context wrapper (`TabsContext`, `ListVariant`) for TSX compound children (`<Tabs><TabsList><TabsTrigger>...<TabsContent>`) while sharing variant class recipes from Rust and offering full Rust `provide_context` compound builders (`tabs()`, `tabs_list()`, `tabs_trigger()`, `tabs_content()`).

### 2.3 `Tooltip`

**NSH 0.9 Primitive:** `Element::tooltip(nsh_base::tooltip()...)` + `nsh_base::{tooltip, Tooltip, TooltipProps, TooltipEvent}` (`crates/nsh-base/src/tooltip.rs`, `parts::overlays`).

- **`TooltipProps`:** `open: Prop<Option<bool>>`, `default_open: Prop<bool>`, `placement: Prop<Placement>` (default `Placement::Top`), `align: Prop<Align>` (default `Align::Center`), `offset: Prop<Points>` (default `4.0`), `margin: Prop<Points>` (default `4.0`), `delay: Prop<f64>` (default `500.0` ms; grace period 300 ms native), `disabled: Prop<bool>`, `starting_class`, `starting_style`, `ending_class`, `ending_style`, `children: Prop<Children>`.
- **`TooltipEvent`:** `OpenChange(bool, OpenChangeReason)`, `Open`, `Close`.
- **Parity Rules (`src/tooltip.tsx`):**
  - Attaches to a non-focusable `view().tooltip(...)` wrapping the existing trigger — **never** adds an extra Tab focus stop!
  - Bubble class: `flex-row items-center gap-3 rounded-md bg-foreground px-3 py-1.5` + `motion.popup`, `starting_class = ending_class = motion.popupHidden`, `offset = px(4.0)`, `placement` default `Top`.
  - Content text: `text-xs text-background`; optional `shortcut`: `font-mono text-xs text-background`.
  - Note: Does **not** register with `overlayOpen()` (Escape passes through tooltips natively).

### 2.4 `Separator`

**NSH 0.9 Primitive:** `nsh_core::prelude::view()`.
- `accessibility_elements_hidden(true)`, `.app_class(separator_classes(orientation))` (`"shrink-0 bg-border h-px w-full"` horizontal / `"shrink-0 bg-border h-full w-px"` vertical).

---

## 3. D4 (#16) — Overlays & Focus Exact Rust APIs

All D4 primitives live in `nsh-core = "0.9"` and `nsh-base = { version = "0.9", default-features = false }` (`parts::core`, `parts::overlays`, `parts::menu`, `parts::toast`).

### 3.1 Single-Owner `overlayOpen()` Bookkeeping (`src/native/overlay.rs` + `src/overlay.ts`)

- **Problem to prevent (#16):** If a Rust overlay (e.g. `Select`, `Dialog`, `DropdownMenu`) increments a Rust counter AND a TSX wrapper also calls TSX `trackOverlay()`, a single opening gets double-counted (or diverges between Rust & TSX shortcuts!).
- **Single-Owner Design:**
  - Store the open overlay count **once** per surface in `nsh_core::prelude::global::<OverlayCounter>()` (`#[derive(Default, Clone, Copy)] struct OverlayCounter(usize)`).
  - Expose Rust API:
    - `pub fn overlay_open() -> bool` (reads `global::<OverlayCounter>().get().0 > 0`, reactive!)
    - `pub fn track_overlay(open: impl Fn() -> bool + 'static)` (uses `effect` + `untracked` + `cleanup` with an owned `Cell<bool>` `counted` guard so every opening increments once and closing/unmounting decrements cleanly with saturating subtraction — zero stale registrations on parent unmount!).
  - Expose TSX API via `#[module] pub struct OverlayTracker`:
    - `is_open() -> bool` (or reactive accessor / mirror signal updated by `acquire() -> u32` / `release(token)` so TSX `overlayOpen()` stays reactive inside TSX `effect`/`computed` AND reads the exact same Rust counter!).
  - **Ownership invariant:** For any control migrated to Rust (`Select`, `Dialog`, `Sheet`, `Popover`, `DropdownMenu`, `ContextMenu`), ONLY the Rust control calls `track_overlay(...)`. Its thin TSX adapter MUST remove its redundant `trackOverlay(...)` call in the same PR!

### 3.2 `ModalLayer`, `Dialog`, `Sheet` (Preserving `byok-sdk#2516` Custom Scrim!)

**NSH 0.9 Primitive:** `nsh_base::dialog() -> Dialog` (`nsh_core::element::modal().role(AccessibilityRole::Dialog)`, `crates/nsh-core/src/element/host.rs:1556-1700`).

- **CRITICAL DIFFERENCE (Rust vs TSX):**
  - `nsh_base::dialog()` has **no `.open(...)` prop**. Mount/unmount it with `let open = computed(move || props.open.get()); when(move || open.get(), move || dialog()...)` so derived state changes (e.g. active tab switching while open) do NOT tear down or steal focus from the mounted dialog/sheet!
  - Builder methods on `Dialog`:
    - `.role(AccessibilityRole::Dialog | AccessibilityRole::AlertDialog)`
    - `.animation(ModalAnimation::Fade | ModalAnimation::None)` (follow `reduce_motion()`!)
    - `.close_on_escape(bool)` (default `true`)
    - `.close_on_backdrop_press(bool)` (default `true` for native sheet; custom scrim handles its own `on_press`)
    - `.auto_focus(bool)` (default `true`)
    - `.optional_label(Option<SharedString>)`, `.optional_accessibility_description(Option<SharedString>)`
    - `.on_open(|| ...)`, `.on_cancel(|| ...)` (fires on Escape / Android back even when `close_on_escape == false`!), `.on_close(|| ...)`
    - `.app_class(...)`, `.test_id(...)`
- **CRITICAL ACCESSIBILITY INVARIANT (`byok-sdk#2516`, verified in `overlays.test.tsx:21-54`):**
  - Do **NOT** replace `ModalLayer` with `nsh_base::sheet()` or `nsh/base`'s built-in `backdropClass`! `nsh/base`'s built-in backdrop renders an unnamed pressable view that Windows UI Automation / Narrator exposes as an unnamed keyboard-focusable Button (`unnamedPressables` check fails!).
  - Build Rust `ModalLayer` directly on `nsh_base::dialog()` with a child scrim `view()`:
    ```rust
    view()
        .when_some(backdrop_test_id, |v, id| v.test_id(&id)) // "<testID>-backdrop"
        .accessibility_elements_hidden(true)
        .focusable(false)
        .app_class(move || cn("absolute inset-0", color_class("bg", "scrim", "bg-black/50")))
        .on_press(move || on_backdrop_press())
    ```
- **`Dialog` parity (`src/dialog.tsx`, `overlays.test.tsx`):**
  - `DialogContext` (`set_title`, `set_description`) updates `ModalLayer`'s `label` & `accessibility_description` reactively from `DialogTitle` & `DialogDescription`.
  - Focus entry (`on_open`): focuses `initial_focus_ref` if provided, else `close_button_ref` (`<testID>-close`, `variant="ghost" size="icon-sm"`, `hit_slop = touch_slop(32.0)`, `disabled = !dismissible`, `accessibility_label = ui_strings().close`) — close button MUST be first in focus order inside the panel!
  - Focus return (`on_return_focus`): runs once on `true -> false` transition of `open` (`was_open && !open`), including when trigger disappears (no panic!).
  - Non-dismissible (`dismissible = false`): sets `close_on_escape(false)`, disables close button, ignores backdrop press & Escape.
  - Phone layout (375×812, safeArea top 47 / bottom 34): non-desktop layer adds `px-4 pt-[calc(env(safe-area-inset-top)+16px)] pb-[calc(env(safe-area-inset-bottom)+16px)]` so panel has 16 pt horizontal gutter (`close.x + close.width + 13 == 375 - 16`, `overlays.test.tsx:132`).
  - `DialogTitle` applies `controlDefaults().titleFont` + `text-lg font-semibold leading-snug text-foreground`, `role="header" accessibility_level=2`.
- **`Sheet` parity (`src/sheet.tsx`, `overlays.test.tsx`):**
  - Built on the exact same `ModalLayer` (`close_on_escape = true`), `side: Right | Left | Bottom | Top` (default `Right`).
  - `SIDES`: `right` (`flex-row justify-end`, `h-full w-80 border-l`), `left` (`flex-row justify-start`, `h-full w-80 border-r`), `bottom` (`justify-end`, `w-full border-t`), `top` (`justify-start`, `w-full border-b`).
  - Phone safe areas (non-desktop): panel gets per-side `env(safe-area-inset-*)` padding; close button wrapper (`absolute right-3 top-3 z-10`) gets matching `mt/mr-[env(safe-area-inset-*)]` so `<testID>-close` sits at `y == 47 + 12` and bottom-sheet content stays above `812 - 34` (`overlays.test.tsx:118`).
  - Focus entry: focuses `<testID>-close` on `on_open` so immediate Escape closes it.
  - `SheetTitle` applies `controlDefaults().titleFont` + `text-base font-semibold text-foreground`.

### 3.3 `AlertDialog` (`showAlertDialog`)

**NSH 0.9 Primitive:** `nsh_base::{alert_dialog, AlertDialog, AlertDialogOptions, AlertDialogAction, AlertDialogRole, AlertDialogPresentation, AlertDialogInput, AlertDialogResult}` (`crates/nsh-base/src/alert_dialog.rs`, `parts::core`).

- Pure Rust builder: `alert_dialog().title(...).description(...).cancel(id, label).action(id, label).destructive(id, label).show().await -> Result<AlertDialogResult, String>`.
- Already a Rust `#[module] AlertDialog` in `nsh/base`! `nsh-design` re-exports `show_alert_dialog` (Rust) / `showAlertDialog` (TSX) cleanly without duplicating native alert logic.

### 3.4 `Popover`

**NSH 0.9 Primitive:** `nsh_base::{popover, Popover, PopoverProps, PopoverEvent}` (`crates/nsh-base/src/popover.rs`, `parts::overlays`).

- **`PopoverProps`:** `open: Prop<Option<bool>>`, `default_open: Prop<bool>`, `placement: Prop<Placement>` (default `Bottom`), `align: Prop<Align>` (default `Center`), `offset: Prop<Points>`, `margin: Prop<Points>`, `close_on_escape: Prop<bool>` (default `true`), `close_on_press_outside: Prop<bool>` (default `true`), `popup_class`, `popup_style`, `anchor: Prop<Option<ElementTarget>>`, `popup_starting_class`, `popup_starting_style`, `popup_ending_class`, `popup_ending_style`, `trigger: Prop<Option<Slot>>`, `children: Prop<Children>` (`#[prop(lazy)]`).
- **`PopoverEvent`:** `OpenChange(bool, OpenChangeReason)`, `Open`, `Close`, `Cancel`, `Position(Placement, Bounds<Points>, Size<Points>)`.
- **Parity Rules (`src/popover.tsx`):**
  - Tracks single-owner `track_overlay(move || props.open.get().unwrap_or_else(|| shown.get()))`.
  - Defaults: `placement = Bottom`, `align = Center`, `offset = px(4.0)`, `popup_class = cn(popup_surface, "w-72 gap-2 p-4")`, `popup_starting_class = popup_ending_class = motion.popupHidden`.

### 3.5 `DropdownMenu` & `ContextMenu`

**NSH 0.9 Primitives:** `nsh_base::{menu, Menu, MenuProps, MenuEvent, context_menu, ContextMenu, ContextMenuProps, ContextMenuEvents, menu_item, MenuItem, MenuItemProps, MenuItemEvent, menu_separator, MenuSeparator, submenu, Submenu, SubmenuProps, SubmenuEvent, MenuPresentation}` (`crates/nsh-base/src/menu.rs`, `parts::menu`).

- **`MenuProps`:** `open`, `default_open`, `presentation: Prop<MenuPresentation>` (`Auto`/`Popover`/`Sheet`), `placement` (default `Bottom`), `align` (default `Start`), `offset`, `margin`, `popup_class`, `popup_starting_class`, `popup_ending_class`, `backdrop_class`, `grabber*`, `trigger: Prop<Option<Slot>>`, `children: Prop<Children>` (`#[prop(lazy)]`).
- **`MenuEvent`:** `OpenChange(bool, OpenChangeReason)`, `Open`, `Close`, `Cancel`, `Position(Placement, Bounds<Points>, Size<Points>)`.
- **`ContextMenuProps`:** `open`, `disabled`, `presentation`, `offset`, `margin`, `popup_class`, `popup_starting_class`, `popup_ending_class`, `backdrop_class`, `grabber*`, `trigger`, `items: Prop<Vec<MenuButtonItem>>` (optional iOS/Android system menu), `title`, `preview`, `children` (`#[prop(lazy)]`).
- **`ContextMenuEvents`:** `OpenChange`, `Open`, `Close`, `Cancel`, `Position`, `Select(SharedString)`, `PreviewPress`.
- **`MenuItemProps`:** `disabled`, `destructive` (sets `data-destructive`), `checked: Prop<Option<bool>>`, `checked_style`, `role`, `close_on_select` (default `true`), `accessibility_label`, `accessibility_description`, `indicator_class`, `indicator_style`, `indicator: Prop<Option<Slot>>`, `children`. **`MenuItemEvent`:** `Select`.
- **`SubmenuProps`:** `open`, `disabled`, `offset`, `trigger: Prop<Option<Slot>>`, `back: Prop<Option<Slot>>`, `children` (`#[prop(lazy)]`). **`SubmenuEvent`:** `OpenChange(bool, OpenChangeReason)`.
- **Critical Parity Rules (`src/dropdown-menu.tsx`, `src/context-menu.tsx`, `overlays.test.tsx`):**
  - **NO `popup_ending_class` on `DropdownMenu` or `ContextMenu`!** Menus MUST leave immediately without an exit transition so a `Dialog` opened by a menu item receives the very first Escape (`overlays.test.tsx:38`).
  - Single-owner `track_overlay` driven by `on_open_change`.
  - `DropdownMenuItem`: `popup_item` (`touch_row || "min-h-8"`, ≥44 pt iOS / ≥48 dp Android / compact desktop), destructive hover/focus wash (`hover:bg-destructive/10 focus:bg-destructive/10 dark:hover:bg-destructive/20 dark:focus:bg-destructive/20`), `accessibility_label` combines `"{title}, {description}"` when description present, supports `icon`, `leading`, `trailing_icon`, `shortcut`, `description`.
  - `DropdownMenuCheckboxItem`: `indicator_class = "w-4 items-center justify-center"`, check icon vs `size-2 rounded-full bg-popover-foreground` radio dot.
  - `DropdownMenuSub`: **`testID` and `accessibility_label` MUST go on the `trigger` view** (`overlays.test.tsx:72`: `role="menuitem"`, `unnamedPressables == []`), `offset = px(4.0)`, trailing `chevron-right` icon.
  - `ContextMenu*` parts alias `DropdownMenu*` parts identically.

### 3.6 `HoverCard`

**NSH 0.9 Primitive:** `nsh_base::{hover_card, HoverCard, HoverCardProps, HoverCardEvent}` (`crates/nsh-base/src/hover_card.rs`, `parts::overlays`).

- **`HoverCardProps`:** `open`, `default_open`, `open_delay` (default `600.0`), `close_delay` (default `300.0`), `placement` (default `Bottom`), `align` (default `Center`), `offset`, `margin`, `popup_class`, `popup_starting_class`, `popup_ending_class`, `trigger`, `children` (`#[prop(lazy)]`).
- **`HoverCardEvent`:** `OpenChange(bool, OpenChangeReason)`, `Open`, `Close`, `Position(...)`.
- **Parity Rules (`src/hover-card.tsx`):** `placement = Bottom`, `offset = px(4.0)`, `popup_class = cn(popup_surface, "w-64 gap-2 p-4")`, `popup_starting_class = popup_ending_class = motion.popupHidden`. Does **not** register with `overlayOpen()`.

### 3.7 `Toaster` (`Sonner`) & `Toast`

**NSH 0.9 Primitives:** `nsh_core::prelude::overlay()` + `nsh_base::{toast, Toast, ToastProps, ToastEvent, toast_stack, ToastStack, ToastStackProps, ToastStackEvent, ToastStackState, ToastManager, ToastMotion, ToastOptions, ToastTransitionStatus, ToastAdvance, Anchor, SwipeDirection}` (`crates/nsh-base/src/toast/`, `parts::toast`).

- **`ToastProps`:** `transition_status: Prop<ToastTransitionStatus>` (`Starting`/`Present`/`Ending`), `starting_class`, `ending_class`, `swiping_class`, `swipe_direction: Prop<Option<SwipeDirection>>` (default `Some(Right)`), `swipe_threshold: Prop<Points>` (default `50.0`), `accessibility_label`, `children`. **`ToastEvent`:** `DismissRequest`.
- **`ToastStackProps`:** `motion: Prop<ToastMotion>` (default `ToastMotion::sonner()`), `placement: Prop<Anchor>` (default `TopRight`), `close_on_escape: Prop<bool>` (default `true`), `children`. **`ToastStackEvent`:** `ExpandedChange(bool)`, `Cancel`. Helper: `ToastStackElement::state(ToastStackState)`.
- **Parity Rules (`src/sonner.tsx`, `overlays.test.tsx:102-117`):**
  - Only mounts `<Overlay testID="toast-overlay">` while `!toasts.is_empty()`.
  - Overlay classes: `"bottom-0 left-0 right-0 items-end px-4 pt-4 pb-[calc(env(safe-area-inset-bottom)+16px)]"`, `pointer_events(PointerEvents::BoxNone)`.
  - `ToastStack`: `test_id("toast-stack")`, `placement = Anchor::BottomRight`, **`close_on_escape = false`**, class `"w-full max-w-90 gap-2"` (gives exact `360 pt` width on desktop and `[16, 359]` / `y+h == 812 - 34 - 16` on 375×812 phone!), `pointer_events(PointerEvents::Auto)`.
  - Each `Toast`: `accessibility_label = title()`, `transition_status = status.unwrap_or(Present)`, class `"w-full max-w-90 flex-row items-start gap-3 rounded-lg border border-border bg-popover p-4 shadow-lg"` + `motion.popup`, `starting_class = ending_class = motion.popupHidden`, `swiping_class = "transition-none"`.
  - Tone icon (`info`/`circle-check`/`triangle-alert`/`circle-x`) + `statusText()` colors (`info` uses `text-foreground`).
  - Close button: `Button` `variant="ghost" size="icon-xs"`, `hit_slop = touch_slop(24.0)`, `accessibility_label = ui_strings().dismiss(&title)`.
  - Supports reactive `title`/`description` closures for live language switching!

---

## 4. Proposed Wave 3 File-Disjoint Parallel Worker Split

To run multiple implementation workers concurrently in Wave 3 with **zero overlapping file edits**, split each phase into disjoint per-control Rust/TSX/test slices plus ONE designated **Integrator** (who owns `src/lib.rs`, `src/native/mod.rs`, `src/recipes.rs`, `examples/gallery/nsh.lock`, and full cross-control test verification).

### Structural Convention (Establish Once at Start of Wave 3)
1. **Per-control Rust modules:** Each control owns `src/native/<control>.rs` containing its props, events, pure recipe helper functions (e.g. `field_frame`, `popup_surface`), and `#[component]` implementation.
2. **Hub files owned EXCLUSIVELY by the phase Integrator:** `src/lib.rs` (module decls + flat `#[native_module("nsh-design/native")]` registrations), `src/native/mod.rs`, `src/recipes.rs` (re-exporting recipes to `#[module] Recipes`), and `examples/gallery/nsh.lock`.
3. **Prerequisite micro-slice before D3/D4 fan-out:** Land `src/native/overlay.rs` (single-owner `global::<OverlayCounter>()`, `track_overlay`, `overlay_open`, `#[module] OverlayTracker`), `src/overlay.ts`, `src/native/popup.rs` (`popup_surface`, `popup_item`), and `src/popup.ts` first — then ALL D3 and D4 workers become 100% file-disjoint!

### Wave 3A — D2 (#14) Parallel Split (2 Authors + 1 Integrator/Verifier)

| Worker | Exclusively Owned Files | Must NOT Touch |
|---|---|---|
| **`d2-fields`** | `src/native/input.rs`, `src/native/textarea.rs`, `src/native/field.rs`, `src/input.tsx`, `src/textarea.tsx`, `src/typography.tsx` (font-aware `Input` only), `src/field.tsx`, `src/input-group.tsx`, `src/label.tsx`, `tests/d2_fields.rs` | `src/lib.rs`, `src/native/mod.rs`, `src/recipes.rs`, checkbox/radio/switch/progress files |
| **`d2-choices`** | `src/native/checkbox.rs`, `src/native/radio.rs`, `src/native/switch.rs`, `src/native/progress.rs`, `src/checkbox.tsx`, `src/radio-group.tsx`, `src/switch.tsx`, `src/progress.tsx`, `tests/d2_choices.rs` | `src/lib.rs`, `src/native/mod.rs`, `src/recipes.rs`, input/textarea/field files |
| **`d2-integrator`** (runs after merge of `d2-fields` + `d2-choices`, or on main branch integrating both) | `src/lib.rs`, `src/native/mod.rs`, `src/recipes.rs`, `examples/gallery/` (gallery form fixture + `nsh.lock`), full `cargo test` + `wasm32` + `nsh check/test/build` | — |

### Wave 3B — Shared Overlay Core Micro-Slice (1 Small Commit, Unblocks D3 + D4 Together)
- Owns: `src/native/overlay.rs`, `src/native/popup.rs`, `src/overlay.ts`, `src/popup.ts`, plus wiring `OverlayTracker` in `src/lib.rs` / `src/native/mod.rs`.

### Wave 3C — D3 (#15) & D4 (#16) Parallel Split (Up to 5 File-Disjoint Authors + Integrator)

Because D3 and D4 share `overlay.rs` and `popup.rs` (already landed in Wave 3B) and `field_frame` (already landed in D2), all 5 workers below are **100% file-disjoint** and can run concurrently (or D3 first in 2 workers, then D4 in 3 workers if sequential PRs per tracker #15 → #16 are preferred):

| Worker | Phase | Exclusively Owned Files | Must NOT Touch |
|---|---|---|---|
| **`d3-select`** | D3 | `src/native/select.rs`, `src/select.tsx`, `tests/d3_select.rs` | Hub files (`src/lib.rs`, `src/native/mod.rs`, `src/recipes.rs`), other controls |
| **`d3-tabs-tooltip`** | D3 | `src/native/tabs.rs`, `src/native/tooltip.rs`, `src/native/separator.rs`, `src/tabs.tsx`, `src/tooltip.tsx`, `src/separator.tsx`, `tests/d3_tabs_tooltip.rs` | Hub files, `select`, D4 files |
| **`d4-modals`** | D4 | `src/native/modal.rs`, `src/native/dialog.rs`, `src/native/sheet.rs`, `src/modal.tsx`, `src/dialog.tsx`, `src/sheet.tsx`, `tests/d4_modals.rs` | Hub files, menus/popovers/sonner |
| **`d4-popups-menus`** | D4 | `src/native/popover.rs`, `src/native/menu.rs`, `src/native/hover_card.rs`, `src/popover.tsx`, `src/dropdown-menu.tsx`, `src/context-menu.tsx`, `src/hover-card.tsx`, `tests/d4_popups_menus.rs` | Hub files, modals/sonner |
| **`d4-toaster`** | D4 | `src/native/toast.rs`, `src/sonner.tsx`, `tests/d4_toaster.rs` | Hub files, modals/menus/popovers |
| **`d3-d4-integrator`** | D3/D4 | `src/lib.rs`, `src/native/mod.rs`, `src/recipes.rs`, `tests/d4_nested_overlays.rs` (select-in-dialog, menu-in-sheet, toast beside narrow panel, disappearing trigger), `examples/gallery/overlays.test.tsx`, `examples/gallery/nsh.lock` | — |

### File-Conflict & Branching Guardrails
- Keep `workspace: "share"` (or separate branches merged cleanly by the integrator) for parallel authors so Cargo builds never race on a single `target/` or working tree.
- Every worker keeps `#[native_module("nsh-design/native")]` registrations flat in the integrator step (preserving Web per-component splitting) and deletes superseded TS implementations in the same cutover PR.
- Keep `nsh-base = { version = "0.9", default-features = false }` strictly enforced across every wave (`cargo tree -e features` verified by `@verifier`).
