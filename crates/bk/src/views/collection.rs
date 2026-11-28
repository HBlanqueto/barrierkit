use freya_core::prelude::*;
use ragnarok::CursorPoint;
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::ops::Range;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};
use torin::prelude::{Alignment, Content, Direction, Gaps, Position, Size};

use ctdesign::{COLLECTION, DRAG, FOCUS_RING, Font, HAIRLINE};

use crate::context_menu::open_context_menu;
use crate::drag::{DragPayload, StartDrag};
use crate::elements::{Overrides, forward_overrides};
use crate::interaction::{Interaction, track_modifiers, use_held_modifiers, use_interaction};
use crate::menu::{MenuItem, measure_face, truncate_middle};
use crate::platform::{KitSender, Timers, window_activated};
use crate::scroll::{ScrollController, ScrollView, use_scroll_controller};
use crate::style::text;
use crate::styles::{
    CollectionViewStyle, ControlState, LayoutDirection, Painted, Paints, Role, ShapeStyle,
    StateValue, Theme, resolve,
};
use crate::theme::{color, resolved};
use crate::views::text_view::{KeyPress, TextView};

type ContextMenu = (Callback<Vec<usize>, Vec<MenuItem>>, Callback<String, ()>);
pub(crate) type DropDestination = (
    Callback<usize, bool>,
    Callback<(Vec<PathBuf>, Option<usize>), ()>,
);

#[derive(PartialEq)]
pub struct CollectionView {
    label: Cow<'static, str>,
    items: Vec<(Element, Cow<'static, str>)>,
    selection: Option<State<Vec<usize>>>,
    primary_action: Option<Callback<Vec<usize>, ()>>,
    context_menu: Option<ContextMenu>,
    editing: Option<(usize, FieldEditor)>,
    rename_action: Option<Callback<usize, ()>>,
    draggable: Option<Callback<Vec<usize>, DragPayload>>,
    drop_destination: Option<DropDestination>,
    sections: Vec<(usize, Cow<'static, str>)>,
    style: Theme,
    overrides: Overrides,
}

impl CollectionView {
    pub fn new(label: impl Into<Cow<'static, str>>) -> Self {
        Self {
            label: label.into(),
            items: Vec::new(),
            selection: None,
            primary_action: None,
            context_menu: None,
            editing: None,
            rename_action: None,
            draggable: None,
            drop_destination: None,
            sections: Vec::new(),
            style: Theme::tengen(),
            overrides: Overrides::default(),
        }
    }

    pub fn style(
        mut self,
        restyle: impl Fn(CollectionViewStyle) -> CollectionViewStyle + 'static,
    ) -> Self {
        self.style = self.style.style(restyle);
        self
    }

    pub fn item(mut self, icon: impl IntoElement, name: impl Into<Cow<'static, str>>) -> Self {
        self.items.push((icon.into_element(), name.into()));
        self
    }

    pub fn selection(mut self, selection: State<Vec<usize>>) -> Self {
        self.selection = Some(selection);
        self
    }

    /// Runs on a double click of an item with the selection, or only that item without `.selection`.
    pub fn primary_action(mut self, action: impl Into<Callback<Vec<usize>, ()>>) -> Self {
        self.primary_action = Some(action.into());
        self
    }

    /// A secondary click builds the menu for the selection, the clicked item alone when it is not
    /// selected, or no items on empty space; `on_activate` gets the chosen item's id.
    pub fn context_menu(
        mut self,
        menu: impl Fn(Vec<usize>) -> Vec<MenuItem> + 'static,
        on_activate: impl Into<Callback<String, ()>>,
    ) -> Self {
        self.context_menu = Some((Callback::new(menu), on_activate.into()));
        self
    }

    /// Starts a section with a header before the items added next, as SwiftUI's `Section` in a
    /// grid and Finder's groups.
    pub fn section(mut self, title: impl Into<Cow<'static, str>>) -> Self {
        self.sections.push((self.items.len(), title.into()));
        self
    }

    /// Draws `editor` in place of item `index`'s name, as Finder's inline rename.
    pub fn editing(mut self, index: usize, editor: FieldEditor) -> Self {
        self.editing = Some((index, editor));
        self
    }

    /// Runs on Return with exactly one item selected and no name being edited, as Finder starts a rename.
    pub fn rename_action(mut self, action: impl Into<Callback<usize, ()>>) -> Self {
        self.rename_action = Some(action.into());
        self
    }

    /// A press on an item that moves past `DRAG.threshold` starts a system drag of what `payload`
    /// makes of the selection, or of that item alone without `.selection`.
    pub fn draggable(mut self, payload: impl Fn(Vec<usize>) -> DragPayload + 'static) -> Self {
        self.draggable = Some(Callback::new(payload));
        self
    }

    /// Files dropped on the view go to `action` with the item under the pointer when `accepts`
    /// takes it. A drag held over such an item highlights it, and after `DRAG.spring_delay_ms`
    /// runs the primary action on it, as Finder's spring-loaded folders.
    pub fn drop_destination(
        mut self,
        accepts: impl Fn(usize) -> bool + 'static,
        action: impl Into<Callback<(Vec<PathBuf>, Option<usize>), ()>>,
    ) -> Self {
        self.drop_destination = Some((Callback::new(accepts), action.into()));
        self
    }
}

/// AppKit's field editor over an item's name: Return commits, Escape cancels and losing the focus
/// commits; the `selection` characters start selected.
#[derive(Clone, PartialEq)]
pub struct FieldEditor {
    value: State<String>,
    selection: Range<usize>,
    on_commit: Callback<(), ()>,
    on_cancel: Callback<(), ()>,
}

impl FieldEditor {
    pub fn new(
        value: State<String>,
        on_commit: impl Into<Callback<(), ()>>,
        on_cancel: impl Into<Callback<(), ()>>,
    ) -> Self {
        let selection = 0..value.peek().chars().count();
        Self {
            value,
            selection,
            on_commit: on_commit.into(),
            on_cancel: on_cancel.into(),
        }
    }

    pub fn selection(mut self, characters: Range<usize>) -> Self {
        self.selection = characters;
        self
    }

    // `owner` is the view that drew the field: Return and Escape give it the focus back.
    pub(crate) fn field(&self, font: Font, inset: f32, radius: f32, owner: Interaction) -> Element {
        let paints = Paints::current(ControlState::default());
        let (on_commit, on_cancel, commit) = (
            self.on_commit.clone(),
            self.on_cancel.clone(),
            self.on_commit.clone(),
        );
        rect()
            .padding(Gaps::new_all(inset))
            .corner_radius(radius)
            .painted(
                &paints,
                &StateValue::new(ShapeStyle::Role(Role::TextBackground)),
            )
            .border(
                Border::new()
                    .width(FOCUS_RING.width)
                    .alignment(BorderAlignment::Inner)
                    .fill(color(resolved().focus_ring)),
            )
            .child(
                TextView::new(
                    self.value,
                    font.family,
                    font.size as f32,
                    font.line_height as f32,
                    color(paints.color(&ShapeStyle::Role(Role::Label))),
                )
                .width(Size::auto())
                .auto_focus(true)
                .selection(self.selection.clone())
                .on_key(move |press: KeyPress| match press.key {
                    Key::Named(NamedKey::Enter) => {
                        on_commit.call(());
                        owner.request_focus();
                        true
                    }
                    Key::Named(NamedKey::Escape) => {
                        on_cancel.call(());
                        owner.request_focus();
                        true
                    }
                    _ => false,
                })
                .on_focus_change(move |focused: bool| {
                    if !focused {
                        commit.call(());
                    }
                }),
            )
            .into_element()
    }
}

/// Home, End, Page Up and Page Down scroll a view by `page` within `limit` and leave the selection, as
/// Finder's views do; `false` for any other key.
pub(crate) fn scroll_by_key(
    controller: ScrollController,
    key: &NamedKey,
    page: f32,
    limit: f32,
) -> bool {
    let (_, offset): (i32, i32) = controller.into();
    let to = match key {
        NamedKey::Home => 0.0,
        NamedKey::End => -limit,
        NamedKey::PageUp => offset as f32 + page,
        NamedKey::PageDown => offset as f32 - page,
        _ => return false,
    };
    let mut inner = controller.raw();
    inner.scroll_to_y(to.clamp(-limit, 0.0) as i32);
    true
}

pub fn select(current: &[usize], index: usize, held: Modifiers) -> Vec<usize> {
    if held.contains(Modifiers::SHIFT)
        && let Some(&anchor) = current.last()
    {
        let mut range: Vec<usize> = if anchor <= index {
            (anchor + 1..=index).collect()
        } else {
            (index..anchor).rev().collect()
        };
        range.push(anchor);
        return range;
    }
    if !held.intersects(Modifiers::CONTROL | Modifiers::META) {
        return vec![index];
    }
    let mut next: Vec<usize> = current.iter().copied().filter(|&i| i != index).collect();
    if next.len() == current.len() {
        next.push(index);
    }
    next
}

/// Finder's icon name: lines end at the last space or after the last hyphen that fits (UAX #14),
/// or inside a word wider than `width`, and the last line keeps its start and end around an ellipsis.
pub fn name_lines(
    name: &str,
    width: f32,
    lines: usize,
    measure: impl Fn(&str) -> f32,
) -> Vec<String> {
    let mut rest = name.trim();
    let mut wrapped = Vec::new();
    while wrapped.len() + 1 < lines && measure(rest) > width {
        let ends: Vec<usize> = rest.char_indices().skip(1).map(|(at, _)| at).collect();
        let fitting = ends.partition_point(|&end| measure(&rest[..end]) <= width);
        let overflow = ends.get(fitting).copied().unwrap_or(rest.len());
        let end = rest[..overflow]
            .char_indices()
            .filter_map(|(at, letter)| match letter {
                ' ' if at > 0 => Some(at),
                '-' if at > 0 && at + 1 < overflow => Some(at + 1),
                _ => None,
            })
            .next_back()
            .unwrap_or_else(|| fitting.checked_sub(1).map_or(overflow, |last| ends[last]));
        wrapped.push(rest[..end].trim_end().to_owned());
        rest = rest[end..].trim_start();
    }
    wrapped.push(truncate_middle(rest, width, measure));
    wrapped
}

/// The item an arrow key moves to through the grid's visual `rows` (item ranges, top to
/// bottom); the first item when none is current.
pub fn grid_step(current: Option<usize>, rows: &[Range<usize>], key: NamedKey) -> Option<usize> {
    let last = rows.last()?.end.checked_sub(1)?;
    let Some(at) = current else {
        return Some(0);
    };
    let row = rows.iter().position(|row| row.contains(&at))?;
    let column = at - rows[row].start;
    let beside = |row: &Range<usize>| (row.start + column).min(row.end - 1);
    Some(match key {
        NamedKey::ArrowLeft => at.saturating_sub(1),
        NamedKey::ArrowRight => (at + 1).min(last),
        NamedKey::ArrowUp => row.checked_sub(1).map_or(at, |above| beside(&rows[above])),
        NamedKey::ArrowDown => rows.get(row + 1).map_or(at, beside),
        _ => at,
    })
}

/// The item type-select picks: the first name that starts with `typed`, else the name that
/// follows it alphabetically, ignoring case.
/// Adds `letters` to the name typed so far, which starts over after a pause of
/// `COLLECTION.type_select_ms`; `None` for a space that would start it, as AppKit's type select.
pub fn type_select_prefix(typed: &mut (String, Instant), letters: &str) -> Option<String> {
    if typed.1.elapsed() > Duration::from_millis(COLLECTION.type_select_ms as u64) {
        typed.0.clear();
    }
    if typed.0.is_empty() && letters.trim().is_empty() {
        return None;
    }
    typed.0.push_str(letters);
    typed.1 = Instant::now();
    Some(typed.0.clone())
}

pub fn type_select<'a>(names: impl Iterator<Item = &'a str> + Clone, typed: &str) -> Option<usize> {
    let typed = typed.to_lowercase();
    names
        .clone()
        .position(|name| name.to_lowercase().starts_with(&typed))
        .or_else(|| {
            names
                .map(str::to_lowercase)
                .enumerate()
                .filter(|(_, name)| *name > typed)
                .min_by(|(_, a), (_, b)| a.cmp(b))
                .map(|(index, _)| index)
        })
}

type Area = (f32, f32, f32, f32);

#[derive(Clone, PartialEq)]
struct Grid {
    padding: f32,
    tile: (f32, f32),
    icon_box: f32,
    label_top: f32,
    label_inset: f32,
    label_height: f32,
    // Each visual row: its items and its top; a section's header sits above its first row.
    rows: Rc<Vec<(Range<usize>, f32)>>,
    height: f32,
}

impl Grid {
    fn new(style: &CollectionViewStyle, width: f32, count: usize, sections: &[usize]) -> Self {
        let icon_box = style.icon_size + 2.0 * style.icon_padding;
        let columns = (((width - 2.0 * style.padding) / style.tile_width).floor() as usize).max(1);
        let header = if sections.is_empty() {
            0.0
        } else {
            style.header_height
        };
        let starts: Vec<usize> = std::iter::once(0)
            .chain(sections.iter().copied().filter(|&start| start > 0))
            .collect();
        let mut top = style.padding;
        let mut rows = Vec::new();
        for (position, &start) in starts.iter().enumerate() {
            let end = starts.get(position + 1).copied().unwrap_or(count);
            top += header;
            for first in (start..end).step_by(columns) {
                rows.push((first..(first + columns).min(end), top));
                top += style.tile_height;
            }
        }
        Self {
            padding: style.padding,
            tile: (style.tile_width, style.tile_height),
            icon_box,
            label_top: icon_box + style.label_spacing,
            label_inset: style.label_padding_x,
            label_height: COLLECTION.label_lines * style.font.line_height as f32
                + 2.0 * style.label_padding_y,
            rows: Rc::new(rows),
            height: top + style.padding,
        }
    }

    fn rows(&self) -> Vec<Range<usize>> {
        self.rows.iter().map(|(items, _)| items.clone()).collect()
    }

    // The left edge and top of the tile of `index`.
    fn slot(&self, index: usize) -> (f32, f32) {
        self.rows
            .iter()
            .find(|(items, _)| items.contains(&index))
            .map_or((self.padding, self.padding), |(items, top)| {
                (
                    self.padding + (index - items.start) as f32 * self.tile.0,
                    *top,
                )
            })
    }

    // The icon's backing and the name's area: what a rubber band must touch to take the item.
    fn targets(&self, index: usize) -> [Area; 2] {
        let (left, top) = self.slot(index);
        let icon_left = left + (self.tile.0 - self.icon_box) / 2.0;
        let label_top = top + self.label_top;
        [
            (
                icon_left,
                top,
                icon_left + self.icon_box,
                top + self.icon_box,
            ),
            (
                left + self.label_inset,
                label_top,
                left + self.tile.0 - self.label_inset,
                label_top + self.label_height,
            ),
        ]
    }

    // The top and bottom of the row that holds `index`, its margin included at the ends.
    fn row_span(&self, index: usize) -> (f32, f32) {
        let (_, top) = self.slot(index);
        (top - self.padding, top + self.tile.1 + self.padding)
    }

    fn hits(&self, band: Area, count: usize) -> impl Iterator<Item = usize> {
        let grid = self.clone();
        (0..count).filter(move |&index| {
            grid.targets(index)
                .iter()
                .any(|&(left, top, right, bottom)| {
                    left < band.2 && band.0 < right && top < band.3 && band.1 < bottom
                })
        })
    }
}

// The tiles wrapped in rows, each section under its header; torin 0.5.3 adds a wrapping node's extra
// rows on top of a fixed height, so the rows wrap inside the grid rather than in it.
fn sectioned(
    mut tiles: Vec<Element>,
    sections: &[(usize, Cow<'static, str>)],
    style: &CollectionViewStyle,
) -> Vec<Element> {
    let wrap = |tiles: Vec<Element>| {
        rect()
            .width(Size::fill())
            .direction(Direction::Horizontal)
            .content(Content::wrap())
            .children(tiles)
            .into_element()
    };
    if sections.is_empty() {
        return vec![wrap(tiles)];
    }
    let paints = Paints::current(ControlState::default());
    let mut parts = Vec::new();
    for (position, (start, title)) in sections.iter().enumerate().rev() {
        let rest = tiles.split_off((*start).min(tiles.len()));
        let header = rect()
            .width(Size::fill())
            .height(Size::px(style.header_height))
            .direction(Direction::Horizontal)
            .cross_align(Alignment::Center)
            .padding(Gaps::new(0.0, 0.0, 0.0, style.header_inset))
            .maybe_child((position > 0).then(|| {
                rect()
                    .position(Position::new_absolute().left(0.0).top(0.0))
                    .width(Size::fill())
                    .height(Size::px(HAIRLINE))
                    .painted(&paints, &StateValue::new(style.separator.clone()))
            }))
            .child(text(
                title.clone(),
                style.header_font,
                paints.color(style.header_label.resolve(ControlState::default())),
            ));
        parts.push(wrap(rest));
        parts.push(header.into_element());
    }
    parts.reverse();
    parts
}

#[derive(Clone, PartialEq)]
struct Band {
    origin: (f64, f64),
    from: (f32, f32),
    to: (f32, f32),
    kept: Vec<usize>,
}

impl Band {
    fn area(&self) -> Area {
        (
            self.from.0.min(self.to.0),
            self.from.1.min(self.to.1),
            self.from.0.max(self.to.0),
            self.from.1.max(self.to.1),
        )
    }
}

forward_overrides!(CollectionView);

impl Component for CollectionView {
    fn render(&self) -> impl IntoElement {
        let style: CollectionViewStyle = resolve(&self.style);
        let interaction = use_interaction();
        let claimed = use_hook(|| Rc::new(std::cell::Cell::new(false)));
        use_after_side_effect(move || {
            if !claimed.replace(true)
                && freya_core::accessibility::tree::ACCESSIBILITY_ROOT_ID.is_focused()
            {
                interaction.request_focus();
            }
        });
        let emphasized = interaction.focused() && window_activated();
        let held = use_held_modifiers();
        let mut width = use_state(|| 0.0f32);
        let mut viewport = use_state(|| 0.0f32);
        let controller = use_scroll_controller();
        // The ScrollView pads the grid by the bars over it; what is revealed must clear them too.
        let insets = crate::modifiers::use_safe_area_insets();
        let cleared = insets.top + insets.bottom;
        let mut cursor = use_state(|| None::<usize>);
        let mut typed = use_state(|| (String::new(), Instant::now()));
        let mut band = use_state(|| None::<Band>);
        let mut drag_start = use_state(|| None::<(CursorPoint, Vec<usize>)>);
        let mut drop_target = use_state(|| None::<usize>);
        let mut origin = use_state(|| (0.0f32, 0.0f32));
        let dropped = use_hook(|| Rc::new(RefCell::new((None::<usize>, Vec::<PathBuf>::new()))));
        let hovers = use_hook(|| Rc::new(Cell::new(0u64)));
        let section_starts: Vec<usize> = self.sections.iter().map(|(start, _)| *start).collect();
        let grid = Grid::new(&style, *width.read(), self.items.len(), &section_starts);
        let (band_grid, key_grid) = (grid.clone(), grid.clone());
        let draggable = self.draggable.clone();
        let kit = KitSender::get();
        let destination = self.drop_destination.clone();
        // The accepted item under a drag's window point: the view's place in the window, less the scroll.
        let hovered = {
            let grid = grid.clone();
            let accepts = destination.as_ref().map(|(accepts, _)| accepts.clone());
            let count = self.items.len();
            Rc::new(move |cursor: CursorPoint| {
                let (left, top) = *origin.peek();
                let (_, offset): (i32, i32) = controller.into();
                let (x, y) = (cursor.x as f32 - left, cursor.y as f32 - top);
                let inside =
                    (0.0..*width.peek()).contains(&x) && (0.0..*viewport.peek()).contains(&y);
                let y = y - offset as f32 - insets.top;
                inside
                    .then(|| grid.hits((x, y, x, y), count).next())
                    .flatten()
                    .filter(|&index| accepts.as_ref().is_some_and(|accepts| accepts.call(index)))
            })
        };
        let edited_span = use_reactive(
            &self
                .editing
                .as_ref()
                .map(|(index, _)| grid.row_span(*index)),
        );
        use_side_effect(move || {
            if let Some((top, bottom)) = *edited_span.read() {
                controller.reveal_y(top, bottom + cleared);
            }
        });
        let selection = self.selection;
        let count = self.items.len();
        let chosen: HashSet<usize> = selection
            .map(|selected| selected.read().iter().copied().collect())
            .unwrap_or_default();
        let open_menu = self.context_menu.clone().map(|(menu, on_activate)| {
            Callback::new(move |(targets, at): (Vec<usize>, CursorPoint)| {
                open_context_menu(menu.call(targets), at, on_activate.clone())
            })
        });
        let editing = self.editing.clone();
        let is_editing = editing.is_some();
        let primary = self.primary_action.clone();
        let rename_action = self.rename_action.clone();
        let target = *drop_target.read();
        let tiles = self.items.iter().enumerate().map(|(index, (icon, name))| {
            let is_selected = chosen.contains(&index);
            let dragging = self.draggable.is_some();
            let editor = editing
                .as_ref()
                .filter(|(at, _)| *at == index)
                .map(|(_, editor)| editor.clone());
            let primary_action = self.primary_action.clone();
            let open_menu = open_menu.clone();
            Tile {
                icon: icon.clone(),
                name: name.clone(),
                selected: is_selected || target == Some(index),
                emphasized,
                editor,
                owner: interaction,
                style: self.style.clone(),
                on_down: Callback::new(move |mouse: MouseEventData| {
                    let current =
                        selection.map_or_else(|| vec![index], |chosen| chosen.peek().clone());
                    match mouse.button {
                        Some(MouseButton::Left) => {
                            let held = *held.peek();
                            if let Some(mut selection) = selection
                                && (!is_selected || !held.is_empty())
                            {
                                selection.set(select(&current, index, held));
                            }
                            cursor.set(Some(index));
                            if dragging {
                                let dragged = selection
                                    .map_or_else(|| vec![index], |chosen| chosen.peek().clone());
                                drag_start.set(Some((mouse.global_location, dragged)));
                            }
                            if let Some(action) = &primary_action
                                && EventsCombos::<()>::pressed(mouse.global_location).is_double()
                            {
                                action.call(current);
                            }
                        }
                        Some(MouseButton::Right) => {
                            if let Some(open_menu) = &open_menu {
                                let targets = if is_selected { current } else { vec![index] };
                                open_menu.call((targets, mouse.global_location));
                            }
                        }
                        _ => {}
                    }
                }),
            }
            .into_element()
        });
        let names: Vec<Cow<'static, str>> =
            self.items.iter().map(|(_, name)| name.clone()).collect();
        let band_area = band.read().as_ref().map(Band::area);
        let paints = Paints::current(ControlState::default());
        let grid_view = track_modifiers(interaction.attach(rect(), true), held)
            .a11y_role(AccessibilityRole::Grid)
            .a11y_alt(&*self.label)
            .width(Size::fill())
            .height(Size::px(grid.height.max(*viewport.read() - cleared)))
            .padding(Gaps::new_all(style.padding))
            .on_sized(move |event: Event<SizedEventData>| {
                width.set_if_modified(event.area.width());
            })
            .on_mouse_down({
                let open_menu = open_menu.clone();
                move |event: Event<MouseEventData>| match event.button {
                    Some(MouseButton::Left) => {
                        let kept = if held
                            .peek()
                            .intersects(Modifiers::SHIFT | Modifiers::CONTROL | Modifiers::META)
                        {
                            selection.map_or_else(Vec::new, |chosen| chosen.peek().clone())
                        } else {
                            Vec::new()
                        };
                        if let Some(mut selection) = selection {
                            selection.set_if_modified(kept.clone());
                        }
                        let (global, local) = (event.global_location, event.element_location);
                        let at = (local.x as f32, local.y as f32);
                        band.set(Some(Band {
                            origin: (global.x - local.x, global.y - local.y),
                            from: at,
                            to: at,
                            kept,
                        }));
                    }
                    Some(MouseButton::Right) => {
                        if let Some(open_menu) = &open_menu {
                            open_menu.call((Vec::new(), event.global_location));
                        }
                    }
                    _ => {}
                }
            })
            .on_global_pointer_move(move |event: Event<PointerEventData>| {
                let pressed = drag_start.peek().clone();
                if let Some((start, dragged)) = pressed {
                    if (event.global_location() - start).length() as f32 > DRAG.threshold {
                        drag_start.set(None);
                        if let Some(payload) = draggable.as_ref().filter(|_| !dragged.is_empty()) {
                            kit.send(StartDrag(payload.call(dragged)));
                        }
                    }
                    return;
                }
                let Some(mut moved) = band.peek().clone() else {
                    return;
                };
                let global = event.global_location();
                moved.to = (
                    (global.x - moved.origin.0) as f32,
                    (global.y - moved.origin.1) as f32,
                );
                if let Some(mut selection) = selection {
                    let mut next = moved.kept.clone();
                    next.extend(
                        band_grid
                            .hits(moved.area(), count)
                            .filter(|hit| !moved.kept.contains(hit)),
                    );
                    selection.set_if_modified(next);
                }
                band.set(Some(moved));
            })
            .on_global_pointer_up(move |_| {
                interaction.release();
                if band.peek().is_some() {
                    band.set(None);
                }
                if drag_start.peek().is_some() {
                    drag_start.set(None);
                }
            })
            .on_key_down(move |event: Event<KeyboardEventData>| {
                let Some(mut selection) = selection else {
                    return;
                };
                if is_editing {
                    return;
                }
                let current = selection.peek().clone();
                let next = match &event.key {
                    Key::Named(NamedKey::Enter) => {
                        if let (Some(action), [only]) = (&rename_action, &current[..]) {
                            event.stop_propagation();
                            action.call(*only);
                        }
                        None
                    }
                    // ⌘↓ opens the selection, as Finder's Open; ⌘↑ and the other ⌘ arrows are the app's.
                    Key::Named(key)
                        if event
                            .modifiers
                            .intersects(Modifiers::META | Modifiers::CONTROL) =>
                    {
                        if let Some(action) = primary
                            .as_ref()
                            .filter(|_| *key == NamedKey::ArrowDown && !current.is_empty())
                        {
                            event.stop_propagation();
                            action.call(current.clone());
                        }
                        None
                    }
                    // ⌥ with an arrow goes to the first or the last item, as Finder's.
                    Key::Named(
                        key @ (NamedKey::ArrowLeft
                        | NamedKey::ArrowRight
                        | NamedKey::ArrowUp
                        | NamedKey::ArrowDown),
                    ) if event.modifiers.contains(Modifiers::ALT) && count > 0 => {
                        let last = matches!(key, NamedKey::ArrowRight | NamedKey::ArrowDown);
                        let at = if last { count - 1 } else { 0 };
                        Some((vec![at], at))
                    }
                    Key::Named(
                        key @ (NamedKey::Home
                        | NamedKey::End
                        | NamedKey::PageUp
                        | NamedKey::PageDown),
                    ) => {
                        let page = *viewport.peek() - cleared;
                        let limit = (key_grid.height + cleared - *viewport.peek()).max(0.0);
                        if scroll_by_key(controller, key, page, limit) {
                            event.stop_propagation();
                        }
                        None
                    }
                    Key::Named(
                        key @ (NamedKey::ArrowLeft
                        | NamedKey::ArrowRight
                        | NamedKey::ArrowUp
                        | NamedKey::ArrowDown),
                    ) => {
                        let from = cursor
                            .peek()
                            .filter(|at| current.contains(at))
                            .or(current.last().copied());
                        grid_step(from, &key_grid.rows(), *key).map(|next| {
                            if event.modifiers.contains(Modifiers::SHIFT) {
                                (select(&current, next, Modifiers::SHIFT), next)
                            } else {
                                (vec![next], next)
                            }
                        })
                    }
                    Key::Character(letters)
                        if !event
                            .modifiers
                            .intersects(Modifiers::META | Modifiers::CONTROL | Modifiers::ALT) =>
                    {
                        let mut state = typed.peek().clone();
                        let Some(buffer) = type_select_prefix(&mut state, letters) else {
                            return;
                        };
                        let found = type_select(names.iter().map(|name| &**name), &buffer);
                        typed.set(state);
                        found.map(|next| (vec![next], next))
                    }
                    _ => None,
                };
                if let Some((chosen, at)) = next {
                    event.stop_propagation();
                    selection.set_if_modified(chosen);
                    cursor.set(Some(at));
                    let (top, bottom) = key_grid.row_span(at);
                    controller.reveal_y(top, bottom + cleared);
                }
            })
            .children(sectioned(tiles.collect(), &self.sections, &style))
            .maybe_child(band_area.map(|(left, top, right, bottom)| {
                rect()
                    .position(Position::new_absolute().left(left).top(top))
                    .width(Size::px(right - left))
                    .height(Size::px(bottom - top))
                    .painted(&paints, &StateValue::new(style.band_background.clone()))
                    .bordered(&paints, style.band_border.as_ref())
            }));
        // The grid fills the viewport too, so a press below the last row still clears, bands and opens the background menu.
        let primary = self.primary_action.clone();
        let root = rect()
            .expanded()
            .on_sized(move |event: Event<SizedEventData>| {
                viewport.set_if_modified(event.area.height());
                origin.set_if_modified((event.area.min_x(), event.area.min_y()));
            })
            .map(destination, |root, (_, action)| {
                let (over, dropping, left) = (hovered.clone(), dropped.clone(), dropped);
                let springs = hovers.clone();
                root.on_global_file_hover(move |event: Event<FileEventData>| {
                    let target = over(event.cursor);
                    if target == *drop_target.peek() {
                        return;
                    }
                    drop_target.set(target);
                    hovers.set(hovers.get() + 1);
                    let (hover, hovers) = (hovers.get(), hovers.clone());
                    if let (Some(index), Some(primary)) = (target, primary.clone()) {
                        Timers::get().after(
                            Duration::from_millis(DRAG.spring_delay_ms as u64),
                            move || {
                                if hovers.get() == hover {
                                    let mut drop_target = drop_target;
                                    drop_target.set(None);
                                    primary.call(vec![index]);
                                }
                            },
                        );
                    }
                })
                .on_file_drop(move |event: Event<FileEventData>| {
                    let mut dropped = dropping.borrow_mut();
                    dropped.0 = hovered(event.cursor);
                    dropped.1.extend(event.file_paths.iter().cloned());
                })
                // Each dropped file comes as its own event; the hover's end after them closes the drop.
                .on_global_file_hover_cancelled(move |_| {
                    springs.set(springs.get() + 1);
                    if drop_target.peek().is_some() {
                        drop_target.set(None);
                    }
                    let (target, paths) = std::mem::take(&mut *left.borrow_mut());
                    if !paths.is_empty() {
                        action.call((paths, target));
                    }
                })
            })
            .child(
                ScrollView::new()
                    .controller(controller)
                    .expanded()
                    .child(interaction.inner_focus_ring(grid_view)),
            );
        self.overrides.apply(root)
    }
}

struct Tile {
    icon: Element,
    name: Cow<'static, str>,
    selected: bool,
    emphasized: bool,
    editor: Option<FieldEditor>,
    owner: Interaction,
    on_down: Callback<MouseEventData, ()>,
    style: Theme,
}

// A Callback never equals another, so comparing it would rebuild every tile on each pointer move of a rubber band.
impl PartialEq for Tile {
    fn eq(&self, other: &Self) -> bool {
        (
            &self.icon,
            &self.name,
            self.selected,
            self.emphasized,
            &self.editor,
            &self.style,
        ) == (
            &other.icon,
            &other.name,
            other.selected,
            other.emphasized,
            &other.editor,
            &other.style,
        )
    }
}

impl Component for Tile {
    fn render(&self) -> impl IntoElement {
        let style: CollectionViewStyle = resolve(&self.style);
        let state = ControlState {
            focused: self.emphasized,
            ..ControlState::default()
        };
        let paints = Paints::current(state);
        let selected = self.selected;
        let (icon_background, label_background, label) = if selected {
            (
                &style.selected_icon_background,
                &style.selected_label_background,
                &style.selected_label,
            )
        } else {
            (
                &style.icon_background,
                &style.label_background,
                &style.label,
            )
        };
        let direction = LayoutDirection::LeftToRight;
        let icon_box = style.icon_size + 2.0 * style.icon_padding;
        let icon_radius = style.shape.corner_radius(icon_box, icon_box, direction);
        let line = style.font.line_height as f32;
        let label_radius = style.label_shape.corner_radius(line, line, direction);
        let ink = paints.color(label.resolve(state));
        let font = style.font;
        let lines = name_lines(
            &self.name,
            style.tile_width - 2.0 * style.label_padding_x,
            COLLECTION.label_lines as usize,
            |text| measure_face(text, font),
        );
        let pressed = |on_down: Callback<MouseEventData, ()>| {
            move |event: Event<MouseEventData>| {
                event.stop_propagation();
                on_down.call(event.data().clone());
            }
        };
        let on_down = self.on_down.clone();
        rect()
            .a11y_role(AccessibilityRole::GridCell)
            .a11y_alt(self.name.clone())
            .a11y_builder(move |node| {
                node.set_selected(selected);
                node.add_action(AccessibilityAction::Click);
            })
            .on_accessibility_action(move |event: Event<AccessibilityActionEventData>| {
                if event.action == AccessibilityAction::Click {
                    on_down.call(MouseEventData {
                        global_location: CursorPoint::default(),
                        element_location: CursorPoint::default(),
                        button: Some(MouseButton::Left),
                    });
                }
            })
            .width(Size::px(style.tile_width))
            .height(Size::px(style.tile_height))
            .direction(Direction::Vertical)
            .cross_align(Alignment::Center)
            .spacing(style.label_spacing)
            .child(
                rect()
                    .width(Size::px(icon_box))
                    .height(Size::px(icon_box))
                    .center()
                    .corner_radius(icon_radius)
                    .painted(&paints, icon_background)
                    .on_mouse_down(pressed(self.on_down.clone()))
                    .child(self.icon.clone()),
            )
            .child(match &self.editor {
                Some(editor) => editor
                    .field(
                        font,
                        COLLECTION.editor_inset,
                        label_radius.top_left(),
                        self.owner,
                    )
                    .into_element(),
                None => rect()
                    .direction(Direction::Vertical)
                    .cross_align(Alignment::Center)
                    .padding(Gaps::new(
                        style.label_padding_y,
                        style.label_padding_x,
                        style.label_padding_y,
                        style.label_padding_x,
                    ))
                    .corner_radius(label_radius)
                    .painted(&paints, label_background)
                    .on_mouse_down(pressed(self.on_down.clone()))
                    .children(
                        lines
                            .into_iter()
                            .map(|line| text(line, font, ink).into_element()),
                    )
                    .into_element(),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(name: &str, width: f32) -> Vec<String> {
        name_lines(name, width, 2, |text| text.chars().count() as f32)
    }

    #[test]
    fn name_lines_keeps_a_name_that_fits_on_one_line() {
        assert_eq!(lines("Aplicaciones", 12.0), ["Aplicaciones"]);
    }

    #[test]
    fn name_lines_wraps_at_the_last_space_and_cuts_the_rest_in_the_middle() {
        assert_eq!(
            lines("Imágenes y fotos.png", 12.0),
            ["Imágenes y", "fotos.png"]
        );
        assert_eq!(
            lines("Un nombre de carpeta bastante largo", 12.0),
            ["Un nombre de", "carpe…largo"]
        );
    }

    #[test]
    fn name_lines_breaks_after_a_hyphen_before_inside_a_word() {
        assert_eq!(lines("OneDrive-Personal", 16.0), ["OneDrive-", "Personal"]);
        assert_eq!(
            lines("Un-dos tres-cuatro", 12.0),
            ["Un-dos tres-", "cuatro"]
        );
    }

    #[test]
    fn name_lines_breaks_inside_a_word_wider_than_the_line() {
        assert_eq!(
            lines("Supercalifragilisticoespialidoso.txt", 12.0),
            ["Supercalifra", "gilis…o.txt"]
        );
    }

    #[test]
    fn grid_step_moves_by_one_across_and_by_a_row_down() {
        let rows = [0..5, 5..7];
        assert_eq!(grid_step(None, &rows, NamedKey::ArrowDown), Some(0));
        assert_eq!(grid_step(Some(4), &rows, NamedKey::ArrowRight), Some(5));
        assert_eq!(grid_step(Some(0), &rows, NamedKey::ArrowLeft), Some(0));
        assert_eq!(grid_step(Some(1), &rows, NamedKey::ArrowDown), Some(6));
        assert_eq!(grid_step(Some(3), &rows, NamedKey::ArrowDown), Some(6));
        assert_eq!(grid_step(Some(6), &rows, NamedKey::ArrowDown), Some(6));
        assert_eq!(grid_step(Some(6), &rows, NamedKey::ArrowUp), Some(1));
        assert_eq!(grid_step(Some(2), &rows, NamedKey::ArrowUp), Some(2));
        assert_eq!(grid_step(None, &[], NamedKey::ArrowDown), None);
    }

    #[test]
    fn grid_step_crosses_sections_by_visual_row() {
        let rows = [0..2, 2..7, 7..9];
        assert_eq!(grid_step(Some(1), &rows, NamedKey::ArrowDown), Some(3));
        assert_eq!(grid_step(Some(6), &rows, NamedKey::ArrowDown), Some(8));
        assert_eq!(grid_step(Some(5), &rows, NamedKey::ArrowUp), Some(1));
    }

    #[test]
    fn grid_hits_take_the_items_whose_icon_or_name_a_band_touches() {
        let grid = Grid {
            padding: 10.0,
            tile: (112.0, 112.0),
            icon_box: 70.0,
            label_top: 73.0,
            label_inset: 4.0,
            label_height: 32.0,
            rows: Rc::new(vec![(0..5, 10.0), (5..7, 122.0)]),
            height: 244.0,
        };
        let across_first_icons: Vec<usize> = grid.hits((20.0, 20.0, 150.0, 30.0), 7).collect();
        assert_eq!(across_first_icons, [0, 1]);
        let between_tiles: Vec<usize> = grid.hits((110.0, 20.0, 125.0, 30.0), 7).collect();
        assert!(between_tiles.is_empty());
        let second_row: Vec<usize> = grid.hits((40.0, 130.0, 50.0, 140.0), 7).collect();
        assert_eq!(second_row, [5]);
    }

    #[test]
    fn type_select_takes_the_first_prefix_match_or_the_next_name() {
        let names = ["Aplicaciones", "Descargas", "Documentos", "Música"];
        assert_eq!(type_select(names.iter().copied(), "do"), Some(2));
        assert_eq!(type_select(names.iter().copied(), "D"), Some(1));
        assert_eq!(type_select(names.iter().copied(), "e"), Some(3));
        assert_eq!(type_select(names.iter().copied(), "z"), None);
    }
}
