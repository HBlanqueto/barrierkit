use freya_core::prelude::*;
use std::borrow::Cow;
use std::collections::HashSet;
use torin::prelude::{Alignment, Content, Direction, Gaps, Size};

use ctdesign::COLLECTION;

use crate::elements::{Overrides, forward_overrides};
use crate::interaction::{control_state, track_modifiers, use_held_modifiers, use_interaction};
use crate::style::text;
use crate::styles::Painted;
use crate::styles::{CollectionViewStyle, LayoutDirection, Paints, Theme, resolve};

#[derive(PartialEq)]
pub struct CollectionView {
    label: Cow<'static, str>,
    items: Vec<(Element, Cow<'static, str>)>,
    selection: Option<State<Vec<usize>>>,
    primary_action: Option<Callback<Vec<usize>, ()>>,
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

forward_overrides!(CollectionView);

impl Component for CollectionView {
    fn render(&self) -> impl IntoElement {
        let style: CollectionViewStyle = resolve(&self.style);
        let held = use_held_modifiers();
        let chosen: HashSet<usize> = self
            .selection
            .map(|selected| selected.read().iter().copied().collect())
            .unwrap_or_default();
        let tiles = self.items.iter().enumerate().map(|(index, (icon, name))| {
            let selection = self.selection;
            let is_selected = chosen.contains(&index);
            let on_open = self.primary_action.clone().map(|action| {
                Callback::new(move |()| {
                    action
                        .call(selection.map_or_else(|| vec![index], |chosen| chosen.peek().clone()))
                })
            });
            Tile {
                on_open,
                icon: icon.clone(),
                name: name.clone(),
                selected: is_selected,
                style: self.style.clone(),
                on_press: Callback::new(move |_| {
                    let held = *held.read();
                    if (!is_selected || !held.is_empty())
                        && let Some(mut selection) = selection
                    {
                        let next = select(&selection.peek(), index, held);
                        selection.set(next);
                    }
                }),
            }
            .into_element()
        });
        let root = track_modifiers(rect(), held)
            .a11y_role(AccessibilityRole::Grid)
            .a11y_alt(&*self.label)
            .width(Size::fill())
            .direction(Direction::Horizontal)
            .content(Content::wrap_spacing(style.spacing))
            .spacing(style.spacing)
            .children(tiles);
        self.overrides.apply(root)
    }
}

#[derive(PartialEq)]
struct Tile {
    icon: Element,
    name: Cow<'static, str>,
    selected: bool,
    on_press: Callback<(), ()>,
    on_open: Option<Callback<(), ()>>,
    style: Theme,
}

impl Component for Tile {
    fn render(&self) -> impl IntoElement {
        let style: CollectionViewStyle = resolve(&self.style);
        let interaction = use_interaction();
        let state = control_state(interaction, false);
        let paints = Paints::current(state);
        let selected = self.selected;
        let on_press = self.on_press.clone();
        let on_open = self.on_open.clone();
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
        let radius = style
            .shape
            .corner_radius(style.tile_width, style.tile_width, direction);
        let icon_radius = style
            .shape
            .corner_radius(style.icon_size, style.icon_size, direction);
        let line = style.font.line_height as f32;
        let label_radius = style.label_shape.corner_radius(line, line, direction);
        let tile = interaction
            .attach(rect(), true)
            .a11y_role(AccessibilityRole::GridCell)
            .a11y_alt(self.name.clone())
            .a11y_builder(move |node| node.set_selected(selected))
            .width(Size::px(style.tile_width))
            .direction(Direction::Vertical)
            .cross_align(Alignment::Center)
            .padding(Gaps::new_all(style.padding))
            .spacing(style.label_spacing)
            .corner_radius(radius)
            .on_press(move |_| on_press.call(()))
            .map(on_open, |tile, on_open| {
                tile.on_mouse_down(move |event: Event<MouseEventData>| {
                    if EventsCombos::<()>::pressed(event.global_location).is_double() {
                        on_open.call(());
                    }
                })
            })
            .child(
                rect()
                    .width(Size::px(style.icon_size))
                    .height(Size::px(style.icon_size))
                    .center()
                    .corner_radius(icon_radius)
                    .painted(&paints, icon_background)
                    .child(self.icon.clone()),
            )
            .child(
                rect()
                    .padding(Gaps::new(
                        0.0,
                        style.label_padding_x,
                        0.0,
                        style.label_padding_x,
                    ))
                    .corner_radius(label_radius)
                    .painted(&paints, label_background)
                    .child(
                        text(
                            self.name.clone(),
                            style.font,
                            paints.color(label.resolve(state)),
                        )
                        .max_width(Size::px(
                            style.tile_width - 2.0 * (style.padding + style.label_padding_x),
                        ))
                        .max_lines(COLLECTION.label_lines as usize)
                        .text_overflow(TextOverflow::Ellipsis),
                    ),
            );
        interaction.focus_ring(tile, radius.top_left())
    }
}
