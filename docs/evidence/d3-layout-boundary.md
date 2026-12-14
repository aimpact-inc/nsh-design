# D3 (#15) Layout & Control Boundary Ownership Note

This note documents the Rust-vs-TSX boundary established in Issue #15 (`d3-layout-controls`) for `aimpact-inc/nsh-design`.

## 1. Controls Migrated to Native Rust (`nsh-design/native`)

All stateful, behavioral, platform-sensitive, or styled-primitive controls in this slice live in Rust (`src/native/*.rs`) with shared recipes and typed Rust style builders (`src/recipes.rs`) and thin zero-side-effect TSX adapters (`src/*.tsx`):

| Control Family | Native Rust Module | Thin TSX Adapter | Shared Recipes / Typed Builders |
|---|---|---|---|
| `Tooltip` | `src/native/tooltip.rs` | `src/tooltip.tsx` | `tooltip_box`, `tooltip_text`, `tooltip_shortcut`, `tooltip_style()`, `tooltip_bubble()` |
| `Separator` | `src/native/separator.rs` | `src/separator.tsx` | `separator_classes`, `separator_style()` |
| `Toggle`, `ToggleGroup` | `src/native/toggle.rs` | `src/toggle.tsx` | `toggle_box_classes`, `toggle_foreground`, `toggle_text_classes`, `toggle_group_classes`, `toggle_style()`, `toggle_group_style()` |
| `Collapsible`, `CollapsibleTrigger` | `src/native/collapsible.rs` | `src/collapsible.tsx` | `collapsible_chevron_classes`, `collapsible_heading_trigger_classes`, `collapsible_trigger_style()` |
| `ResizablePanelGroup`, `ResizablePanel`, `ResizableHandle` | `src/native/resizable.rs` | `src/resizable.tsx` | `resizable_handle_classes`, `resizable_handle_grip_classes`, `resizable_style()` |
| `ScrollArea` (+ `scrollbarTheme`) | `src/native/scroll_area.rs` | `src/scroll-area.tsx` | `scrollbar_theme()`, `scroll_area_style()` |
| `IconButton` (D1 native, verified for `dev-ui` parity) | `src/native/button.rs` | `src/icon-button.tsx` | `icon_button_box` |

## 2. Pure-Layout Composites Kept Thin at the TSX Boundary

The following composite families are pure flexbox / typographic slot compositions with no internal state machine, no overlay lifecycle, no keyboard roving/gesture responder, and no platform-specific hit-slop/motion logic. Keeping them as thin TSX compositions avoids cross-graph slot overhead while eliminating all duplicated styling and primitives:

| Composite Family | TSX Boundary File | Migrated Rust Atoms & Shared Recipes Used |
|---|---|---|
| `Item`, `ItemMedia`, `ItemContent`, `ItemTitle`, `ItemDescription`, `ItemActions`, `ItemGroup`, `ItemSeparator`, `ItemHeader` | `src/item.tsx` | `Separator` (`ItemSeparator`), `Recipes.itemBox`, `Recipes.itemMediaBox` (duplicate `VARIANT_CLASSES` and inline separator removed) |
| `Empty`, `EmptyHeader`, `EmptyMedia`, `EmptyTitle`, `EmptyDescription`, `EmptyContent` | `src/empty.tsx` | `Recipes.emptyBox`, `Recipes.emptyMediaBox` |
| `Sidebar`, `SidebarHeader`, `SidebarContent`, `SidebarFooter`, `SidebarSeparator`, `SidebarGroup`, `SidebarGroupLabel`, `SidebarMenu`, `SidebarMenuButton`, `SidebarMenuBadge` | `src/sidebar.tsx` | `Icon`, `ScrollArea` (`SidebarContent`), `Separator` (`SidebarSeparator`), `Recipes.sidebarMenuButtonBox`, `Recipes.sidebarMenuButtonText` (duplicate `BUTTON_SIZES` and inline separator removed) |

### Boundary Invariants
1. **Single recipe authority:** All variant/size/state Tailwind strings live in `src/recipes.rs` and are consumed by both Rust callers and thin TSX composites via `Recipes.*`.
2. **Zero duplicate primitive markup:** `ItemSeparator` and `SidebarSeparator` delegate directly to native `Separator`, and `SidebarContent` / `SidebarMenuButton` delegate directly to native `ScrollArea` and `Icon`.
3. **Zero eager top-level side effects:** None of the TSX wrappers execute runtime initialization or register global handlers at import time (TSX contexts use `/* @__PURE__ */`).
4. **Pure-Rust availability:** Pure-Rust consumers can compose identical layouts directly using `item_box`, `item_media_box`, `empty_box`, `empty_media_box`, `sidebar_menu_button_box`, `sidebar_menu_button_text`, `separator()`, `scroll_area()`, and `icon()` without QuickJS.
