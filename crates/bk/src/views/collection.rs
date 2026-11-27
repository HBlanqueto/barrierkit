use freya_core::prelude::*;
use ragnarok::CursorPoint;
use std::borrow::Cow;
use std::collections::HashSet;
use std::rc::Rc;
use std::time::{Duration, Instant};
use torin::prelude::{Alignment, Content, Direction, Gaps, Position, Size};

use ctdesign::COLLECTION;

use crate::context_menu::open_context_menu;
use crate::elements::{Overrides, forward_overrides};
use crate::interaction::{track_modifiers, use_held_modifiers, use_interaction};
use crate::menu::{MenuItem, measure_face, truncate_middle};
use crate::platform::window_activated;
use crate::scroll::ScrollView;
use crate::style::text;
use crate::styles::{
    CollectionViewStyle, ControlState, LayoutDirection, Painted, Paints, StateValue, Theme, resolve,
};

type ContextMenu = (Callback<Vec<usize>, Vec<MenuItem>>, Callback<String, ()>);

#[derive(PartialEq)]
pub struct CollectionView {
    label: Cow<'static, str>,
    items: Vec<(Element, Cow<'static, str>)>,
    selection: Option<State<Vec<usize>>>,
    primary_action: Option<Callback<Vec<usize>, ()>>,
    context_menu: Option<ContextMenu>,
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

/// Finder's icon name: lines end at the last space that fits, or inside a word wider than
/// `width`, and the last line keeps its start and end around an ellipsis.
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
            .rfind(' ')
            .filter(|&space| space > 0)
            .unwrap_or_else(|| fitting.checked_sub(1).map_or(overflow, |last| ends[last]));
        wrapped.push(rest[..end].trim_end().to_owned());
        rest = rest[end..].trim_start();
    }
    wrapped.push(truncate_middle(rest, width, measure));
    wrapped
}

/// The item an arrow key moves to in a grid of `columns`; the first item when none is current.
pub fn grid_step(
    current: Option<usize>,
    count: usize,
    columns: usize,
    key: NamedKey,
) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let Some(at) = current else {
        return Some(0);
    };
    let columns = columns.max(1);
    Some(match key {
        NamedKey::ArrowLeft => at.saturating_sub(1),
        NamedKey::ArrowRight => (at + 1).min(last),
        NamedKey::ArrowUp => at.checked_sub(columns).unwrap_or(at),
        NamedKey::ArrowDown if at / columns < last / columns => (at + columns).min(last),
        _ => at,
    })
}

/// The item type-select picks: the first name that starts with `typed`, else the name that
/// follows it alphabetically, ignoring case.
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

#[derive(Clone, Copy, PartialEq)]
struct Grid {
    columns: usize,
    padding: f32,
    tile: (f32, f32),
    icon_box: f32,
    label_top: f32,
    label_inset: f32,
    label_height: f32,
}

impl Grid {
    fn new(style: &CollectionViewStyle, width: f32) -> Self {
        let icon_box = style.icon_size + 2.0 * style.icon_padding;
        Self {
            columns: (((width - 2.0 * style.padding) / style.tile_width).floor() as usize).max(1),
            padding: style.padding,
            tile: (style.tile_width, style.tile_height),
            icon_box,
            label_top: icon_box + style.label_spacing,
            label_inset: style.label_padding_x,
            label_height: COLLECTION.label_lines * style.font.line_height as f32
                + 2.0 * style.label_padding_y,
        }
    }

    // The icon's backing and the name's area: what a rubber band must touch to take the item.
    fn targets(&self, index: usize) -> [Area; 2] {
        let left = self.padding + (index % self.columns) as f32 * self.tile.0;
        let top = self.padding + (index / self.columns) as f32 * self.tile.1;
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

    fn height(&self, count: usize) -> f32 {
        2.0 * self.padding + count.div_ceil(self.columns) as f32 * self.tile.1
    }

    fn hits(&self, band: Area, count: usize) -> impl Iterator<Item = usize> {
        let grid = *self;
        (0..count).filter(move |&index| {
            grid.targets(index)
                .iter()
                .any(|&(left, top, right, bottom)| {
                    left < band.2 && band.0 < right && top < band.3 && band.1 < bottom
                })
        })
    }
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
        let mut cursor = use_state(|| None::<usize>);
        let mut typed = use_state(|| (String::new(), Instant::now()));
        let mut band = use_state(|| None::<Band>);
        let grid = Grid::new(&style, *width.read());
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
        let tiles = self.items.iter().enumerate().map(|(index, (icon, name))| {
            let is_selected = chosen.contains(&index);
            let primary_action = self.primary_action.clone();
            let open_menu = open_menu.clone();
            Tile {
                icon: icon.clone(),
                name: name.clone(),
                selected: is_selected,
                emphasized,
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
            .height(Size::px(grid.height(count).max(*viewport.read())))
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
                        grid.hits(moved.area(), count)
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
            })
            .on_key_down(move |event: Event<KeyboardEventData>| {
                let Some(mut selection) = selection else {
                    return;
                };
                let current = selection.peek().clone();
                let next = match &event.key {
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
                        grid_step(from, count, grid.columns, *key).map(|next| {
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
                        let (mut buffer, last) = typed.peek().clone();
                        if last.elapsed() > Duration::from_millis(COLLECTION.type_select_ms as u64)
                        {
                            buffer.clear();
                        }
                        if buffer.is_empty() && letters.trim().is_empty() {
                            return;
                        }
                        buffer.push_str(letters);
                        let found = type_select(names.iter().map(|name| &**name), &buffer);
                        typed.set((buffer, Instant::now()));
                        found.map(|next| (vec![next], next))
                    }
                    _ => None,
                };
                if let Some((chosen, at)) = next {
                    event.stop_propagation();
                    selection.set_if_modified(chosen);
                    cursor.set(Some(at));
                }
            })
            // torin 0.5.3 adds a wrapping node's extra rows on top of a fixed height, so the rows wrap inside.
            .child(
                rect()
                    .width(Size::fill())
                    .direction(Direction::Horizontal)
                    .content(Content::wrap())
                    .children(tiles),
            )
            .maybe_child(band_area.map(|(left, top, right, bottom)| {
                rect()
                    .position(Position::new_absolute().left(left).top(top))
                    .width(Size::px(right - left))
                    .height(Size::px(bottom - top))
                    .painted(&paints, &StateValue::new(style.band_background.clone()))
                    .bordered(&paints, style.band_border.as_ref())
            }));
        // The grid fills the viewport too, so a press below the last row still clears, bands and opens the background menu.
        let root = rect()
            .expanded()
            .on_sized(move |event: Event<SizedEventData>| {
                viewport.set_if_modified(event.area.height());
            })
            .child(
                ScrollView::new()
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
            &self.style,
        ) == (
            &other.icon,
            &other.name,
            other.selected,
            other.emphasized,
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
            .child(
                rect()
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
                    ),
            )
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
    fn name_lines_breaks_inside_a_word_wider_than_the_line() {
        assert_eq!(
            lines("Supercalifragilisticoespialidoso.txt", 12.0),
            ["Supercalifra", "gilis…o.txt"]
        );
    }

    #[test]
    fn grid_step_moves_by_one_across_and_by_a_row_down() {
        assert_eq!(grid_step(None, 7, 5, NamedKey::ArrowDown), Some(0));
        assert_eq!(grid_step(Some(4), 7, 5, NamedKey::ArrowRight), Some(5));
        assert_eq!(grid_step(Some(0), 7, 5, NamedKey::ArrowLeft), Some(0));
        assert_eq!(grid_step(Some(1), 7, 5, NamedKey::ArrowDown), Some(6));
        assert_eq!(grid_step(Some(3), 7, 5, NamedKey::ArrowDown), Some(6));
        assert_eq!(grid_step(Some(6), 7, 5, NamedKey::ArrowDown), Some(6));
        assert_eq!(grid_step(Some(6), 7, 5, NamedKey::ArrowUp), Some(1));
        assert_eq!(grid_step(Some(2), 7, 5, NamedKey::ArrowUp), Some(2));
        assert_eq!(grid_step(None, 0, 5, NamedKey::ArrowDown), None);
    }

    #[test]
    fn grid_hits_take_the_items_whose_icon_or_name_a_band_touches() {
        let grid = Grid {
            columns: 5,
            padding: 10.0,
            tile: (112.0, 112.0),
            icon_box: 70.0,
            label_top: 73.0,
            label_inset: 4.0,
            label_height: 32.0,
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
