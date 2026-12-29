//! Native Rust `ResizablePanelGroup`, `ResizablePanel`, and `ResizableHandle` components built on
//! `nsh_base::{PANEL_MAX_SIZE, PANEL_MIN_SIZE, ResizeHandleState, resize_handle}` with full
//! pointer dragging, desktop keyboard focus + arrow/Shift+arrow/Home/End resizing, screen-reader
//! `adjustable` actions, and orientation/min/max/fixed/visible constraint parity.

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

use nsh_base::{HandleEdge, PANEL_MAX_SIZE, PANEL_MIN_SIZE, ResizeHandleState};
use nsh_core::element::{StyleRefinement, layout_rtl};
use nsh_core::geometry::{Along, Axis, Bounds};
use nsh_core::keymap::When;
use nsh_core::prelude::*;
use nsh_core::{AccessibilityActionDef, AccessibilityValue};

use crate::native::icon::icon;
use crate::recipes::{
    RESIZABLE_GROUP_CLASS, ResizableDirection, resizable_handle_classes,
    resizable_handle_grip_classes, resizable_quiet_handle_classes,
};

/// Default keyboard and accessibility step in points (matches `nsh-base`'s `ACCESSIBILITY_STEP`).
pub const RESIZABLE_DEFAULT_STEP: Points = px(10.0);
/// Multiplier applied when holding `Shift` during keyboard arrow resizing (`50 pt` default).
const SHIFT_STEP_MULTIPLIER: f32 = 5.0;
/// Hairline divider thickness in points (`1 pt`).
const HANDLE_SIZE: Points = px(1.0);
/// Half-padding on each side of the 1 pt divider line (`9 pt` total pointer hit band).
const HANDLE_PADDING: Points = px(4.0);

#[derive(Debug, Clone, PartialEq)]
struct PanelConfig {
    size: Option<Points>,
    min: Points,
    max: Option<Points>,
    fixed: bool,
    visible: bool,
}

impl PanelConfig {
    fn normalized_range(&self) -> Range<Points> {
        let end = match self.max {
            Some(max) if max.is_finite() => max.max(Points::ZERO),
            _ => PANEL_MAX_SIZE,
        };
        let start = if self.min.is_finite() {
            self.min.max(Points::ZERO)
        } else {
            PANEL_MIN_SIZE
        };
        start.min(end)..end
    }

    fn max_opt(&self) -> Option<Points> {
        self.max
            .filter(|m| m.is_finite())
            .map(|m| m.max(Points::ZERO))
    }
}

type PanelResizeCallback = Rc<dyn Fn(Points)>;

struct PanelEntry {
    id: u64,
    props: PanelConfig,
    frame: Option<Bounds<Points>>,
    dragged: Option<Points>,
    emit: PanelResizeCallback,
}

impl PanelEntry {
    fn wanted(&self) -> Option<Points> {
        self.dragged.or(self.props.size)
    }

    fn is_fixed(&self) -> bool {
        self.props.fixed && self.wanted().is_some()
    }
}

type ResizeReport = (Vec<Points>, Vec<(PanelResizeCallback, Points)>);

struct ActiveDrag {
    ix: usize,
    from: Points,
    before: Vec<Points>,
    held: Vec<Option<Points>>,
    ranges: Vec<Range<Points>>,
    fixed: Vec<bool>,
    container_total: Points,
    flexible: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct HandleSpot {
    axis: Axis,
    index: usize,
    boundary: Points,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct PanelFlex {
    axis: Axis,
    hidden: bool,
    basis: Option<Points>,
    grow: f32,
    shrink: f32,
    min: Points,
    max: Option<Points>,
}

impl Default for PanelFlex {
    fn default() -> Self {
        Self {
            axis: Axis::Horizontal,
            hidden: false,
            basis: None,
            grow: 1.0,
            shrink: 1.0,
            min: PANEL_MIN_SIZE,
            max: None,
        }
    }
}

impl PanelFlex {
    fn apply(self, s: StyleRefinement) -> StyleRefinement {
        if self.hidden {
            return s.hidden();
        }
        let s = s
            .flex_grow(self.grow)
            .flex_shrink(self.shrink)
            .basis(self.basis.unwrap_or(Points::ZERO));
        match (self.axis, self.max) {
            (Axis::Horizontal, Some(max)) => s.min_w(self.min).max_w(max),
            (Axis::Horizontal, None) => s.min_w(self.min),
            (Axis::Vertical, Some(max)) => s.min_h(self.min).max_h(max),
            (Axis::Vertical, None) => s.min_h(self.min),
        }
    }
}

/// Solves a handle move between panel `ix` and `ix + 1`, redistributing space across neighbors
/// while honoring `min`, `max`, `fixed`, and `container_total` (exact `nsh-base` parity).
fn solve_resize_at_handle(
    old_sizes: &[Points],
    ranges: &[Range<Points>],
    fixed: &[bool],
    container_total: Points,
    ix: usize,
    target_size: Points,
) -> Vec<Points> {
    if !target_size.is_finite() || old_sizes.is_empty() || ix >= old_sizes.len() - 1 {
        return old_sizes.to_vec();
    }
    let move_changed = target_size - old_sizes[ix];
    if move_changed == Points::ZERO {
        return old_sizes.to_vec();
    }

    let main_ix = ix;
    let main_range = &ranges[main_ix];
    let mut new_sizes = old_sizes.to_vec();

    if move_changed > Points::ZERO {
        let new_size = target_size.clamp(main_range.start, main_range.end);
        let mut changed = new_size - old_sizes[main_ix];
        new_sizes[main_ix] = new_size;

        let mut cursor = main_ix;
        while changed > Points::ZERO && cursor < old_sizes.len() - 1 {
            cursor += 1;
            if fixed[cursor] && cursor != main_ix + 1 {
                continue;
            }
            let available = (new_sizes[cursor] - ranges[cursor].start).max(Points::ZERO);
            let to_reduce = changed.min(available);
            new_sizes[cursor] -= to_reduce;
            changed -= to_reduce;
        }
    } else {
        let takes = |j: usize| !fixed[j] || j == main_ix + 1;
        let room = (main_ix + 1..old_sizes.len())
            .filter(|&j| takes(j))
            .fold(Points::ZERO, |sum, j| {
                sum + (ranges[j].end - old_sizes[j]).max(Points::ZERO)
            });
        let clamped_target = target_size.max(old_sizes[main_ix] - room);
        let new_size = clamped_target.clamp(main_range.start, main_range.end);

        let mut changed = new_size - clamped_target;
        new_sizes[main_ix] = new_size;

        let mut cursor = main_ix;
        while changed > Points::ZERO && cursor > 0 {
            cursor -= 1;
            if fixed[cursor] {
                continue;
            }
            let available = (new_sizes[cursor] - ranges[cursor].start).max(Points::ZERO);
            let to_reduce = changed.min(available);
            changed -= to_reduce;
            new_sizes[cursor] -= to_reduce;
        }

        let mut gained = old_sizes[main_ix] - clamped_target - changed;
        for (j, slot) in new_sizes.iter_mut().enumerate().skip(main_ix + 1) {
            if gained <= Points::ZERO {
                break;
            }
            if !takes(j) {
                continue;
            }
            let available = (ranges[j].end - *slot).max(Points::ZERO);
            let to_add = gained.min(available);
            *slot += to_add;
            gained -= to_add;
        }
    }

    let total_size = new_sizes
        .iter()
        .copied()
        .fold(Points::ZERO, |acc, s| acc + s);
    if total_size > container_total {
        let overflow = total_size - container_total;
        new_sizes[main_ix] = (new_sizes[main_ix] - overflow).max(main_range.start);
    }

    new_sizes
}

struct GroupModel {
    axis: Axis,
    entries: Vec<PanelEntry>,
    ids: Vec<u64>,
    explicit_handles: Vec<u64>,
    expected: Option<Vec<Points>>,
    container: Option<Bounds<Points>>,
    drag: Option<ActiveDrag>,
}

impl GroupModel {
    fn new(axis: Axis) -> Self {
        Self {
            axis,
            entries: Vec::new(),
            ids: Vec::new(),
            explicit_handles: Vec::new(),
            expected: None,
            container: None,
            drag: None,
        }
    }

    fn entry(&self, id: u64) -> Option<&PanelEntry> {
        self.entries.iter().find(|e| e.id == id)
    }

    fn entry_mut(&mut self, id: u64) -> Option<&mut PanelEntry> {
        self.entries.iter_mut().find(|e| e.id == id)
    }

    fn register_panel(&mut self, id: u64, props: PanelConfig, emit: Rc<dyn Fn(Points)>) {
        self.entries.push(PanelEntry {
            id,
            props,
            frame: None,
            dragged: None,
            emit,
        });
        self.sync();
    }

    fn unregister_panel(&mut self, id: u64) {
        self.entries.retain(|e| e.id != id);
        self.sync();
    }

    fn register_handle(&mut self, id: u64) {
        if !self.explicit_handles.contains(&id) {
            self.explicit_handles.push(id);
        }
    }

    fn unregister_handle(&mut self, id: u64) {
        self.explicit_handles.retain(|&existing| existing != id);
    }

    /// Maps an explicit handle `handle_id` to the visible panel boundary index `ix` (separating
    /// `self.ids[ix]` and `self.ids[ix + 1]`). Returns `None` when the handle does not separate
    /// two adjacent visible panels (for example, an adjacent panel was hidden via `visible = false`,
    /// or another explicit handle already owns the same collapsed boundary).
    fn handle_index_of(&self, handle_id: u64) -> Option<usize> {
        if self.ids.len() < 2 {
            return None;
        }
        for (ix, pair) in self.ids.windows(2).enumerate() {
            let owner = if pair[0] < pair[1] {
                self.explicit_handles
                    .iter()
                    .copied()
                    .filter(|&h| h > pair[0] && h < pair[1])
                    .min()
            } else {
                self.explicit_handles
                    .iter()
                    .copied()
                    .filter(|&h| h < pair[0] && h > pair[1])
                    .max()
            };
            if owner == Some(handle_id) {
                return Some(ix);
            }
        }
        None
    }

    fn set_panel_props(&mut self, id: u64, props: PanelConfig) {
        let Some(entry) = self.entry_mut(id) else {
            return;
        };
        if entry.props == props {
            return;
        }
        if entry.props.size != props.size {
            entry.dragged = None;
        }
        if !props.visible {
            entry.frame = None;
        }
        entry.props = props;
        self.sync();
    }

    fn set_container(&mut self, frame: Bounds<Points>) -> Option<ResizeReport> {
        let prev = self.container;
        self.container = Some(frame);
        let main_changed =
            prev.is_some_and(|old| old.size.along(self.axis) != frame.size.along(self.axis));
        if !main_changed {
            return None;
        }
        let report = self.end_drag();
        self.expected = None;
        report
    }

    fn set_frame(&mut self, id: u64, frame: Bounds<Points>) {
        if let Some(entry) = self.entry_mut(id) {
            entry.frame = Some(frame);
            if self.drag.is_none() {
                self.expected = None;
            }
            self.sync();
        }
    }

    fn start(&self, frame: Option<Bounds<Points>>) -> Option<Points> {
        frame
            .filter(|f| {
                let len = f.size.along(self.axis);
                len.is_finite() && len >= Points::ZERO
            })
            .map(|f| f.origin.along(self.axis))
    }

    fn sync(&mut self) {
        let mut visible: Vec<(Option<Points>, usize, u64)> = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| e.props.visible)
            .map(|(order, e)| (self.start(e.frame), order, e.id))
            .collect();
        visible.sort_by(|a, b| match (a.0, b.0) {
            (Some(x), Some(y)) => x
                .partial_cmp(&y)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.1.cmp(&b.1)),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => a.1.cmp(&b.1),
        });
        let ids: Vec<u64> = visible.into_iter().map(|(_, _, id)| id).collect();
        if ids != self.ids {
            self.ids = ids;
            self.expected = None;
            self.drag = None;
        }
    }

    fn min_of(&self, entry: &PanelEntry) -> Points {
        let min = entry.props.normalized_range().start;
        let Some(container) = self.container else {
            return min;
        };
        let panels: Vec<&PanelEntry> = self.ids.iter().filter_map(|&id| self.entry(id)).collect();
        let total = panels
            .iter()
            .fold(Points::ZERO, |sum, e| sum + e.props.normalized_range().start);
        let gaps = panels
            .windows(2)
            .filter_map(|pair| {
                let (a, b) = (pair[0].frame?, pair[1].frame?);
                let end = a.origin.along(self.axis) + a.size.along(self.axis);
                Some((b.origin.along(self.axis) - end).max(Points::ZERO))
            })
            .fold(Points::ZERO, |sum, gap| sum + gap);
        let room = (container.size.along(self.axis) - gaps).max(Points::ZERO);
        if total.is_finite() && total > room && total > Points::ZERO {
            min * (room / total)
        } else {
            min
        }
    }

    fn clamp(&self, entry: &PanelEntry, size: Points) -> Points {
        let size = size.max(self.min_of(entry));
        entry.props.max_opt().map_or(size, |max| size.min(max))
    }

    fn current_sizes(&self) -> Option<Vec<Points>> {
        if let Some(expected) = &self.expected
            && expected.len() == self.ids.len()
        {
            return Some(expected.clone());
        }
        self.ids
            .iter()
            .map(|&id| {
                let frame = self.entry(id)?.frame?;
                Some(frame.size.along(self.axis))
                    .filter(|&len| len.is_finite() && len >= Points::ZERO)
            })
            .collect()
    }

    fn flex(&self, id: u64) -> PanelFlex {
        let Some(entry) = self.entry(id) else {
            return PanelFlex::default();
        };
        let mut flex = PanelFlex {
            axis: self.axis,
            hidden: !entry.props.visible,
            min: self.min_of(entry),
            max: entry.props.max_opt(),
            ..PanelFlex::default()
        };
        if flex.hidden {
            return flex;
        }
        if let Some(wanted) = entry.wanted() {
            let basis = self.clamp(entry, wanted);
            flex.basis = Some(basis);
            let all_sized = self
                .ids
                .iter()
                .filter_map(|&i| self.entry(i))
                .all(|e| e.wanted().is_some());
            flex.grow = if all_sized { basis.0 } else { 0.0 };
            flex.shrink = 1.0;
        }
        if entry.is_fixed() {
            flex.grow = 0.0;
            flex.shrink = 0.0;
        }
        flex
    }

    fn auto_handles(&self) -> Vec<HandleSpot> {
        if !self.explicit_handles.is_empty() || self.ids.len() < 2 {
            return Vec::new();
        }
        let axis = self.axis;
        let frames: Option<Vec<Bounds<Points>>> = self
            .ids
            .iter()
            .map(|&id| self.entry(id).and_then(|e| e.frame))
            .collect();
        let (Some(frames), Some(sizes)) = (frames, self.current_sizes()) else {
            return Vec::new();
        };
        let start = |f: &Bounds<Points>| f.origin.along(axis);
        let end = |f: &Bounds<Points>| f.origin.along(axis) + f.size.along(axis);
        let mut at = start(&frames[0]);
        (0..frames.len() - 1)
            .map(|index| {
                let gap = (start(&frames[index + 1]) - end(&frames[index])).max(Points::ZERO);
                at += sizes[index];
                let boundary = at + gap / 2.0;
                at += gap;
                HandleSpot {
                    axis,
                    index,
                    boundary,
                }
            })
            .collect()
    }

    fn handle_value(&self, ix: usize) -> Option<AccessibilityValue> {
        let entry = self.entry(*self.ids.get(ix)?)?;
        let size = *self.current_sizes()?.get(ix)?;
        Some(AccessibilityValue {
            min: Some(self.min_of(entry).0),
            max: entry.props.max_opt().map(|max| max.0),
            now: Some(size.0.round()),
            ..AccessibilityValue::default()
        })
    }

    fn start_drag(&mut self, ix: usize) {
        if ix + 1 >= self.ids.len() {
            return;
        }
        let Some(sizes) = self.current_sizes() else {
            return;
        };
        let mut ranges = Vec::with_capacity(self.ids.len());
        let mut fixed = Vec::with_capacity(self.ids.len());
        for &id in &self.ids {
            if let Some(entry) = self.entry(id) {
                let norm = entry.props.normalized_range();
                ranges.push(self.min_of(entry)..norm.end);
                fixed.push(entry.is_fixed());
            }
        }
        let container_total = sizes.iter().copied().fold(Points::ZERO, |acc, s| acc + s);
        let flexible: Vec<u64> = self
            .ids
            .iter()
            .copied()
            .filter(|&id| self.entry(id).is_some_and(|e| e.wanted().is_none()))
            .collect();
        let held = self
            .ids
            .iter()
            .map(|&id| self.entry(id).and_then(|e| e.dragged))
            .collect();
        self.drag = Some(ActiveDrag {
            ix,
            from: sizes[ix],
            before: sizes,
            held,
            ranges,
            fixed,
            container_total,
            flexible: (flexible.len() == 1).then(|| flexible[0]),
        });
    }

    fn apply_target(&mut self, target_size: Points) {
        let Some(drag) = &self.drag else {
            return;
        };
        let sizes = solve_resize_at_handle(
            &drag.before,
            &drag.ranges,
            &drag.fixed,
            drag.container_total,
            drag.ix,
            target_size,
        );
        let before = drag.before.clone();
        let held = drag.held.clone();
        let flexible = drag.flexible;
        for (((&id, &now), &was), &prev_held) in self
            .ids
            .iter()
            .zip(&sizes)
            .zip(&before)
            .zip(&held)
        {
            if Some(id) == flexible {
                continue;
            }
            if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
                entry.dragged = if now == was { prev_held } else { Some(now) };
            }
        }
        self.expected = Some(sizes);
    }

    fn drag_by(&mut self, offset: Points) {
        let Some(target) = self.drag.as_ref().map(|d| d.from + offset) else {
            return;
        };
        self.apply_target(target);
    }

    fn end_drag(&mut self) -> Option<ResizeReport> {
        let drag = self.drag.take()?;
        let sizes = self.expected.clone().unwrap_or_else(|| drag.before.clone());
        let changed: Vec<(PanelResizeCallback, Points)> = self
            .ids
            .iter()
            .zip(&sizes)
            .zip(&drag.before)
            .filter(|((_, now), before)| now != before)
            .filter_map(|((&id, &now), _)| self.entry(id).map(|e| (e.emit.clone(), now)))
            .collect();
        (!changed.is_empty()).then_some((sizes, changed))
    }

    fn step_by(&mut self, ix: usize, delta: Points) -> Option<ResizeReport> {
        self.start_drag(ix);
        self.drag_by(delta);
        self.end_drag()
    }

    fn snap_to_bound(&mut self, ix: usize, to_max: bool) -> Option<ResizeReport> {
        self.start_drag(ix);
        let target = self.drag.as_ref().and_then(|d| {
            let range = d.ranges.get(ix)?;
            if to_max {
                Some(range.end.min(d.container_total))
            } else {
                Some(range.start)
            }
        })?;
        self.apply_target(target);
        self.end_drag()
    }
}

#[derive(Clone)]
struct ResizableGroupCtx {
    model: Rc<RefCell<GroupModel>>,
    tick: Signal<u64>,
    next_id: Rc<Cell<u64>>,
    direction: Prop<ResizableDirection>,
    disabled: Prop<bool>,
    handle_accessibility_label: Prop<Option<SharedString>>,
    keyboard_step: Prop<Points>,
    with_handle: Prop<bool>,
    quiet: Prop<bool>,
    report_group: Rc<dyn Fn(Vec<Points>)>,
}

impl ResizableGroupCtx {
    fn new(
        direction: Prop<ResizableDirection>,
        disabled: Prop<bool>,
        handle_accessibility_label: Prop<Option<SharedString>>,
        keyboard_step: Prop<Points>,
        with_handle: Prop<bool>,
        quiet: Prop<bool>,
        report_group: Rc<dyn Fn(Vec<Points>)>,
    ) -> Self {
        let axis = direction.get_untracked().to_axis();
        Self {
            model: Rc::new(RefCell::new(GroupModel::new(axis))),
            tick: signal(0),
            next_id: Rc::new(Cell::new(0)),
            direction,
            disabled,
            handle_accessibility_label,
            keyboard_step,
            with_handle,
            quiet,
            report_group,
        }
    }

    fn next_id(&self) -> u64 {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        id
    }

    fn edit<R>(&self, f: impl FnOnce(&mut GroupModel) -> R) -> R {
        let out = f(&mut self.model.borrow_mut());
        untracked(|| self.tick.update(|t| *t = t.wrapping_add(1)));
        out
    }

    fn edit_if_live(&self, f: impl FnOnce(&mut GroupModel)) {
        f(&mut self.model.borrow_mut());
        untracked(|| {
            if let Some(t) = self.tick.try_get() {
                self.tick.try_set(t.wrapping_add(1));
            }
        });
    }

    fn emit_report(&self, report: Option<ResizeReport>) {
        if let Some((sizes, panels)) = report {
            for (emit, size) in panels {
                emit(size);
            }
            (self.report_group)(sizes);
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum KeyResizeAction {
    Back,
    Forward,
    BigBack,
    BigForward,
    Min,
    Max,
}

fn bind_handle_keys(
    focused: Signal<bool>,
    disabled: impl IntoReactive<bool>,
    axis: Axis,
    on_action: impl Fn(KeyResizeAction) + 'static,
) {
    let disabled = disabled.into_reactive();
    let on_action = Rc::new(on_action);
    effect(move || {
        if !focused.get() || disabled.get() {
            return;
        }
        let rtl = axis == Axis::Horizontal && layout_rtl();
        let bindings: [(&str, bool, KeyResizeAction); 6] = match axis {
            Axis::Horizontal => {
                let (back, fwd, big_back, big_fwd) = if rtl {
                    ("right", "left", "shift+right", "shift+left")
                } else {
                    ("left", "right", "shift+left", "shift+right")
                };
                [
                    (back, true, KeyResizeAction::Back),
                    (fwd, true, KeyResizeAction::Forward),
                    (big_back, true, KeyResizeAction::BigBack),
                    (big_fwd, true, KeyResizeAction::BigForward),
                    ("home", false, KeyResizeAction::Min),
                    ("end", false, KeyResizeAction::Max),
                ]
            }
            Axis::Vertical => [
                ("up", true, KeyResizeAction::Back),
                ("down", true, KeyResizeAction::Forward),
                ("shift+up", true, KeyResizeAction::BigBack),
                ("shift+down", true, KeyResizeAction::BigForward),
                ("home", false, KeyResizeAction::Min),
                ("end", false, KeyResizeAction::Max),
            ],
        };
        for (keystroke, repeat, action) in bindings {
            let run = on_action.clone();
            on_key_with(
                keystroke,
                KeyOptions {
                    when: When::NotEditing,
                    repeat,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| run(action),
            );
        }
    });
}

fn render_handle_indicator(
    direction: ResizableDirection,
    with_handle: impl IntoReactive<bool>,
    quiet: impl IntoReactive<bool>,
) -> impl IntoElement {
    let with_handle = with_handle.into_reactive();
    let quiet = quiet.into_reactive();
    view()
        .app_class(move || {
            Some(SharedString::from(if quiet.get() {
                resizable_quiet_handle_classes(direction)
            } else {
                resizable_handle_classes(direction)
            }))
        })
        .items_center()
        .justify_center()
        .pointer_events(PointerEvents::None)
        .child(when(
            move || with_handle.get(),
            move || {
                view()
                    .app_class(resizable_handle_grip_classes(direction))
                    .child(
                        icon()
                            .name("grip-vertical")
                            .icon_class(match direction {
                                ResizableDirection::Horizontal => "size-2.5 text-muted-foreground",
                                ResizableDirection::Vertical => {
                                    "size-2.5 rotate-90 text-muted-foreground"
                                }
                            }),
                    )
            },
        ))
}

/// Props of [`ResizablePanelGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ResizablePanelGroupProps {
    /// Layout and resize axis (`"horizontal"` by default, or `"vertical"`).
    #[prop(default)]
    pub direction: Prop<ResizableDirection>,
    /// Locks all handles in the group against pointer drag, keyboard arrows, and accessibility
    /// actions.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible name read by screen readers for each handle (e.g. `"Resize panels"`).
    pub handle_accessibility_label: Prop<Option<SharedString>>,
    /// Optional test ID prefix applied to auto-placed handles (`<prefix>-0`, `<prefix>-1`, ...).
    pub handle_test_id: Prop<Option<SharedString>>,
    /// Distance in points moved per arrow-key step (default `10 pt`; `Shift+Arrow` moves `5x`).
    #[prop(default = RESIZABLE_DEFAULT_STEP)]
    pub keyboard_step: Prop<Points>,
    /// Renders a centered grip pill on auto-placed handles when `true`.
    #[prop(default)]
    pub with_handle: Prop<bool>,
    /// Hides every handle's line until it is hovered, dragged or focused, for panels that part by
    /// space or color alone.
    #[prop(default)]
    pub quiet: Prop<bool>,
    /// [`ResizablePanel`]s (and optional explicit [`ResizableHandle`]s).
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`ResizablePanelGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResizablePanelGroupEvent {
    /// Emitted once when a pointer drag ends or a keyboard/accessibility step changes panel sizes,
    /// carrying every visible panel's size along the group's axis.
    #[args(sizes)]
    Resize(Vec<Points>),
}

/// Resizable container of [`ResizablePanel`]s separated by 1 pt hairline handles (`bg-border`
/// turning `bg-ring` on hover, drag, or keyboard focus) supporting both pointer dragging and
/// keyboard arrow/Home/End resizing.
#[component]
pub fn ResizablePanelGroup(
    props: ResizablePanelGroupProps,
    cx: Scope<ResizablePanelGroupEvent>,
) -> impl IntoElement {
    let report_group: Rc<dyn Fn(Vec<Points>)> =
        Rc::new(move |sizes| cx.emit(ResizablePanelGroupEvent::Resize(sizes)));

    let ctx = ResizableGroupCtx::new(
        props.direction,
        props.disabled,
        props.handle_accessibility_label,
        props.keyboard_step,
        props.with_handle,
        props.quiet,
        report_group,
    );
    provide_context(ctx.clone());

    {
        let ctx = ctx.clone();
        effect(move || {
            let axis = props.direction.get().to_axis();
            ctx.edit(|m| {
                if m.axis != axis {
                    m.axis = axis;
                    m.drag = None;
                    m.expected = None;
                }
                m.sync();
            });
        });
    }

    let handles = {
        let ctx = ctx.clone();
        computed(move || {
            ctx.tick.get();
            ctx.model.borrow().auto_handles()
        })
    };

    let has_explicit_handles = {
        let ctx = ctx.clone();
        computed(move || {
            ctx.tick.get();
            !ctx.model.borrow().explicit_handles.is_empty()
        })
    };

    let handle_tid_prefix = props.handle_test_id;

    view()
        .relative()
        .app_class(RESIZABLE_GROUP_CLASS)
        .style_with(move |s| {
            let gap = if has_explicit_handles.get() {
                Points::ZERO
            } else {
                HANDLE_SIZE
            };
            match props.direction.get() {
                ResizableDirection::Horizontal => s.flex_row().gap(gap),
                ResizableDirection::Vertical => s.flex_col().gap(gap),
            }
        })
        .on_layout({
            let ctx = ctx.clone();
            move |frame: &Bounds<Points>| {
                let report = ctx.edit(|m| m.set_container(*frame));
                ctx.emit_report(report);
            }
        })
        .child(props.children)
        .child(each(
            move || handles.get(),
            |spot: &HandleSpot| (spot.axis, spot.index),
            move |spot, _| {
                let HandleSpot { axis, index, .. } = spot.get_untracked();
                let direction = match axis {
                    Axis::Horizontal => ResizableDirection::Horizontal,
                    Axis::Vertical => ResizableDirection::Vertical,
                };
                let focused = signal(false);

                let ctx_keys = ctx.clone();
                bind_handle_keys(focused, props.disabled, axis, move |action| {
                    if ctx_keys.disabled.get_untracked() {
                        return;
                    }
                    let step = ctx_keys.keyboard_step.get_untracked().max(px(1.0));
                    let report = match action {
                        KeyResizeAction::Back => ctx_keys.edit(|m| m.step_by(index, -step)),
                        KeyResizeAction::Forward => ctx_keys.edit(|m| m.step_by(index, step)),
                        KeyResizeAction::BigBack => {
                            ctx_keys.edit(|m| m.step_by(index, -step * SHIFT_STEP_MULTIPLIER))
                        }
                        KeyResizeAction::BigForward => {
                            ctx_keys.edit(|m| m.step_by(index, step * SHIFT_STEP_MULTIPLIER))
                        }
                        KeyResizeAction::Min => ctx_keys.edit(|m| m.snap_to_bound(index, false)),
                        KeyResizeAction::Max => ctx_keys.edit(|m| m.snap_to_bound(index, true)),
                    };
                    ctx_keys.emit_report(report);
                });

                let tid = handle_tid_prefix
                    .get_untracked()
                    .filter(|p| !p.is_empty())
                    .map(|p| format!("{p}-{index}"));

                let ctx_start = ctx.clone();
                let ctx_move = ctx.clone();
                let ctx_end = ctx.clone();
                let ctx_val = ctx.clone();
                let ctx_act = ctx.clone();

                let handle_ref = element_ref();
                handle_ref.on_focus_in(move || focused.set(true));
                handle_ref.on_focus_out(move || focused.set(false));

                nsh_base::resize_handle()
                    .element_ref(&handle_ref)
                    .when_some(tid, |h, id| h.test_id(&id))
                    .axis(axis)
                    .disabled(props.disabled)
                    .accessibility_label(props.handle_accessibility_label)
                    .focusable(move || !props.disabled.get())
                    .accessibility_value(move || {
                        ctx_val.tick.get();
                        ctx_val.model.borrow().handle_value(index)
                    })
                    .accessibility_actions(vec![
                        AccessibilityActionDef {
                            name: "increment".into(),
                            label: None,
                        },
                        AccessibilityActionDef {
                            name: "decrement".into(),
                            label: None,
                        },
                    ])
                    .on_accessibility_action(move |action: &str| {
                        if ctx_act.disabled.get_untracked() {
                            return;
                        }
                        let step = ctx_act.keyboard_step.get_untracked().max(px(1.0));
                        let by = match action {
                            "increment" => step,
                            "decrement" => -step,
                            _ => return,
                        };
                        let report = ctx_act.edit(|m| m.step_by(index, by));
                        ctx_act.emit_report(report);
                    })
                    .on_drag_start(move |_: &()| {
                        ctx_start.edit(|m| m.start_drag(index));
                    })
                    .on_drag_move(move |&offset: &Points| {
                        ctx_move.edit(|m| m.drag_by(offset));
                    })
                    .on_drag_end(move |_: &Points| {
                        let report = ctx_end.edit(GroupModel::end_drag);
                        ctx_end.emit_report(report);
                    })
                    .style_with(move |s| {
                        let at = spot.get().boundary - HANDLE_PADDING - HANDLE_SIZE / 2.0;
                        match axis {
                            Axis::Horizontal => s.top(px(0.0)).bottom(px(0.0)).left(at),
                            Axis::Vertical => s.left(px(0.0)).right(px(0.0)).top(at),
                        }
                    })
                    .child(render_handle_indicator(
                        direction,
                        props.with_handle,
                        props.quiet,
                    ))
            },
        ))
}

/// Props of [`ResizablePanel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ResizablePanelProps {
    /// Preferred size along the group's axis (`None` shares remaining space).
    pub size: Prop<Option<Points>>,
    /// Minimum size along the group's axis (default `100 pt`).
    #[prop(default = PANEL_MIN_SIZE)]
    pub min_size: Prop<Points>,
    /// Optional maximum size along the group's axis (`None`: unconstrained).
    pub max_size: Prop<Option<Points>>,
    /// Keeps its size when the group container grows or shrinks; dragging its own handle still
    /// resizes it.
    #[prop(default)]
    pub fixed: Prop<bool>,
    /// Shows (`true`, default) or hides (`false`) the panel without unmounting its state.
    #[prop(default = true)]
    pub visible: Prop<bool>,
    /// Panel contents.
    pub children: Prop<Children>,
}

/// Events emitted by [`ResizablePanel`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResizablePanelEvent {
    /// Emitted once when a drag or keyboard step changes this panel's size.
    #[args(size)]
    Resize(Points),
}

impl ResizablePanelElement {
    /// Sets `min_size` and `max_size` at once from a `Range<Points>` (matching `nsh_base`).
    pub fn size_range(self, range: Range<Points>) -> Self {
        let max = (range.end < PANEL_MAX_SIZE).then_some(range.end);
        self.min_size(range.start).max_size(max)
    }
}

/// One panel inside a [`ResizablePanelGroup`], respecting `size`, `min_size`, `max_size`, `fixed`,
/// and `visible`. Outside a group, renders as a plain view obeying `visible`.
#[component]
pub fn ResizablePanel(
    props: ResizablePanelProps,
    cx: Scope<ResizablePanelEvent>,
) -> impl IntoElement {
    let Some(group) = use_context::<ResizableGroupCtx>() else {
        return view()
            .style_when(move || !props.visible.get(), |s| s.hidden())
            .child(props.children)
            .into_element();
    };

    let id = group.next_id();
    let read_props = move || PanelConfig {
        size: props.size.get(),
        min: props.min_size.get(),
        max: props.max_size.get(),
        fixed: props.fixed.get(),
        visible: props.visible.get(),
    };
    let emit: Rc<dyn Fn(Points)> =
        Rc::new(move |size| cx.emit(ResizablePanelEvent::Resize(size)));

    {
        let group = group.clone();
        let initial = untracked(read_props);
        group.edit(|m| m.register_panel(id, initial, emit));
    }
    {
        let group = group.clone();
        effect(move || {
            let next = read_props();
            group.edit(|m| m.set_panel_props(id, next));
        });
    }
    {
        let group = group.clone();
        cleanup(move || group.edit_if_live(|m| m.unregister_panel(id)));
    }

    let flex = {
        let group = group.clone();
        computed(move || {
            group.tick.get();
            group.model.borrow().flex(id)
        })
    };

    view()
        .style_with(move |s| flex.get().apply(s))
        .on_layout(move |frame: &Bounds<Points>| {
            group.edit(|m| m.set_frame(id, *frame));
        })
        .child(props.children)
        .into_element()
}

/// Props of [`ResizableHandle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ResizableHandleProps {
    /// Resize axis when rendered standalone (`None` inherits from enclosing
    /// [`ResizablePanelGroup`], defaulting to `"horizontal"`).
    pub direction: Prop<Option<ResizableDirection>>,
    /// Edge hugged when rendered standalone (`leading` or `trailing`; `None` straddles).
    pub edge: Prop<Option<HandleEdge>>,
    /// Renders a centered grip pill inside the hairline when `true`.
    #[prop(default)]
    pub with_handle: Prop<bool>,
    /// Disables pointer dragging and keyboard resizing on this handle.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible name for this handle (falls back to enclosing group's
    /// `handle_accessibility_label`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Arrow-key step in points when used standalone (inherits group's `keyboard_step` inside a
    /// group).
    #[prop(default = RESIZABLE_DEFAULT_STEP)]
    pub keyboard_step: Prop<Points>,
}

/// Events emitted by [`ResizableHandle`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResizableHandleEvent {
    /// Pointer drag began on this handle.
    DragStart,
    /// Pointer drag moved by `offset` points along the handle's axis.
    #[args(offset)]
    DragMove(Points),
    /// Pointer drag ended at `offset` points along the handle's axis.
    #[args(offset)]
    DragEnd(Points),
    /// Keyboard arrow or accessibility action requested a step of `delta` points.
    #[args(delta)]
    Step(Points),
    /// Hover/press/drag visual progression changed.
    #[args(state)]
    StateChange(ResizeHandleState),
}

/// Styled resize handle usable either explicitly between [`ResizablePanel`]s inside a
/// [`ResizablePanelGroup`] or standalone on any resizable container edge, with both pointer drag
/// and keyboard focus + arrow-key resizing.
#[component]
pub fn ResizableHandle(
    props: ResizableHandleProps,
    cx: Scope<ResizableHandleEvent>,
) -> impl IntoElement {
    let group = use_context::<ResizableGroupCtx>();
    let focused = signal(false);

    if let Some(group) = group {
        let handle_id = group.next_id();
        group.edit(|m| m.register_handle(handle_id));
        {
            let group = group.clone();
            cleanup(move || group.edit_if_live(|m| m.unregister_handle(handle_id)));
        }

        let effective_direction = props
            .direction
            .get_untracked()
            .unwrap_or_else(|| group.direction.get_untracked());
        let axis = effective_direction.to_axis();
        let g_active = group.clone();
        let is_active = computed(move || {
            g_active.tick.get();
            g_active.model.borrow().handle_index_of(handle_id).is_some()
        });
        let is_disabled =
            computed(move || props.disabled.get() || group.disabled.get() || !is_active.get());
        let a11y_label = {
            let group_label = group.handle_accessibility_label;
            move || {
                props
                    .accessibility_label
                    .get()
                    .filter(|s| !s.is_empty())
                    .or_else(|| group_label.get())
            }
        };

        {
            let group = group.clone();
            let step_prop = group.keyboard_step;
            bind_handle_keys(focused, is_disabled, axis, move |action| {
                if is_disabled.get_untracked() {
                    return;
                }
                let Some(ix) = group.model.borrow().handle_index_of(handle_id) else {
                    return;
                };
                let step = step_prop.get_untracked().max(px(1.0));
                let (report, delta_opt) = match action {
                    KeyResizeAction::Back => (group.edit(|m| m.step_by(ix, -step)), Some(-step)),
                    KeyResizeAction::Forward => (group.edit(|m| m.step_by(ix, step)), Some(step)),
                    KeyResizeAction::BigBack => {
                        let d = -step * SHIFT_STEP_MULTIPLIER;
                        (group.edit(|m| m.step_by(ix, d)), Some(d))
                    }
                    KeyResizeAction::BigForward => {
                        let d = step * SHIFT_STEP_MULTIPLIER;
                        (group.edit(|m| m.step_by(ix, d)), Some(d))
                    }
                    KeyResizeAction::Min => {
                        (group.edit(|m| m.snap_to_bound(ix, false)), None)
                    }
                    KeyResizeAction::Max => (group.edit(|m| m.snap_to_bound(ix, true)), None),
                };
                if report.is_some()
                    && let Some(delta) = delta_opt
                {
                    cx.emit(ResizableHandleEvent::Step(delta));
                }
                group.emit_report(report);
            });
        }

        let g_start = group.clone();
        let g_move = group.clone();
        let g_end = group.clone();
        let g_val = group.clone();
        let g_act = group.clone();
        let with_handle = move || props.with_handle.get() || group.with_handle.get();

        let handle_ref = element_ref();
        handle_ref.on_focus_in(move || focused.set(true));
        handle_ref.on_focus_out(move || focused.set(false));

        // Return `nsh_base::resize_handle()` directly as the root node so caller `test_id`,
        // `element_ref`, `role="adjustable"`, `focusable`, and pointer drag all live on one node.
        // Negative cross-axis margins keep the layout gap at 1 pt with a full 9 pt hit band.
        return nsh_base::resize_handle()
            .element_ref(&handle_ref)
            .axis(axis)
            .disabled(is_disabled)
            .accessibility_label(a11y_label)
            .focusable(move || !is_disabled.get())
            .accessibility_value(move || {
                g_val.tick.get();
                let model = g_val.model.borrow();
                let ix = model.handle_index_of(handle_id)?;
                model.handle_value(ix)
            })
            .accessibility_actions(vec![
                AccessibilityActionDef {
                    name: "increment".into(),
                    label: None,
                },
                AccessibilityActionDef {
                    name: "decrement".into(),
                    label: None,
                },
            ])
            .on_accessibility_action(move |action: &str| {
                if is_disabled.get_untracked() {
                    return;
                }
                let Some(ix) = g_act.model.borrow().handle_index_of(handle_id) else {
                    return;
                };
                let step = g_act.keyboard_step.get_untracked().max(px(1.0));
                let by = match action {
                    "increment" => step,
                    "decrement" => -step,
                    _ => return,
                };
                let report = g_act.edit(|m| m.step_by(ix, by));
                if report.is_some() {
                    cx.emit(ResizableHandleEvent::Step(by));
                }
                g_act.emit_report(report);
            })
            .on_drag_start(move |_: &()| {
                let ix = g_start.model.borrow().handle_index_of(handle_id);
                if let Some(ix) = ix {
                    cx.emit(ResizableHandleEvent::DragStart);
                    g_start.edit(|m| m.start_drag(ix));
                }
            })
            .on_drag_move(move |&offset: &Points| {
                cx.emit(ResizableHandleEvent::DragMove(offset));
                g_move.edit(|m| m.drag_by(offset));
            })
            .on_drag_end(move |&offset: &Points| {
                cx.emit(ResizableHandleEvent::DragEnd(offset));
                let report = g_end.edit(GroupModel::end_drag);
                g_end.emit_report(report);
            })
            .on_state_change(move |&state: &ResizeHandleState| {
                cx.emit(ResizableHandleEvent::StateChange(state));
            })
            .style_with(move |s| {
                if !is_active.get() {
                    return s.hidden();
                }
                match axis {
                    Axis::Horizontal => s
                        .relative()
                        .flex_shrink(0.0)
                        .h_full()
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .left(px(0.0))
                        .ml(-HANDLE_PADDING)
                        .mr(-HANDLE_PADDING),
                    Axis::Vertical => s
                        .relative()
                        .flex_shrink(0.0)
                        .w_full()
                        .left(px(0.0))
                        .right(px(0.0))
                        .top(px(0.0))
                        .mt(-HANDLE_PADDING)
                        .mb(-HANDLE_PADDING),
                }
            })
            .child(render_handle_indicator(
                effective_direction,
                with_handle,
                group.quiet,
            ))
            .into_element();
    }

    // Standalone handle mode (outside a ResizablePanelGroup).
    let direction = props.direction.get_untracked().unwrap_or_default();
    let axis = direction.to_axis();
    bind_handle_keys(focused, props.disabled, axis, move |action| {
        if props.disabled.get_untracked() {
            return;
        }
        let step = props.keyboard_step.get_untracked().max(px(1.0));
        let delta = match action {
            KeyResizeAction::Back => -step,
            KeyResizeAction::Forward => step,
            KeyResizeAction::BigBack => -step * SHIFT_STEP_MULTIPLIER,
            KeyResizeAction::BigForward => step * SHIFT_STEP_MULTIPLIER,
            KeyResizeAction::Min => -step * SHIFT_STEP_MULTIPLIER,
            KeyResizeAction::Max => step * SHIFT_STEP_MULTIPLIER,
        };
        cx.emit(ResizableHandleEvent::Step(delta));
    });

    let handle_ref = element_ref();
    handle_ref.on_focus_in(move || focused.set(true));
    handle_ref.on_focus_out(move || focused.set(false));

    nsh_base::resize_handle()
        .element_ref(&handle_ref)
        .axis(axis)
        .edge(props.edge)
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .focusable(move || !props.disabled.get())
        .accessibility_actions(vec![
            AccessibilityActionDef {
                name: "increment".into(),
                label: None,
            },
            AccessibilityActionDef {
                name: "decrement".into(),
                label: None,
            },
        ])
        .on_accessibility_action(move |action: &str| {
            if props.disabled.get_untracked() {
                return;
            }
            let step = props.keyboard_step.get_untracked().max(px(1.0));
            let delta = match action {
                "increment" => step,
                "decrement" => -step,
                _ => return,
            };
            cx.emit(ResizableHandleEvent::Step(delta));
        })
        .on_drag_start(move |_: &()| cx.emit(ResizableHandleEvent::DragStart))
        .on_drag_move(move |&offset: &Points| cx.emit(ResizableHandleEvent::DragMove(offset)))
        .on_drag_end(move |&offset: &Points| cx.emit(ResizableHandleEvent::DragEnd(offset)))
        .on_state_change(move |&state: &ResizeHandleState| {
            cx.emit(ResizableHandleEvent::StateChange(state));
        })
        .child(render_handle_indicator(direction, props.with_handle, false))
        .into_element()
}
