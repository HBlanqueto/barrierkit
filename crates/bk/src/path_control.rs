use ctdesign::SYMBOL;
use freya_core::prelude::*;
use std::borrow::Cow;
use torin::prelude::{Alignment, Direction, Size};

use crate::context_menu::context_menu;
use crate::controls::dimmed;
use crate::elements::{Overrides, forward_key, forward_overrides};
use crate::menu::MenuItem;
use crate::style::with_font;
use crate::styles::{ControlState, Paints, PathControlStyle, Theme, resolve};
use crate::symbol::{Image, Symbol, item_symbol, path_location_arrow, symbol};

#[derive(Clone, PartialEq)]
enum ItemIcon {
    Symbol(Symbol),
    Image(Bytes),
}

type ItemMenu = (Callback<usize, Vec<MenuItem>>, Callback<String, ()>);

#[derive(PartialEq)]
pub struct PathControl {
    label: Cow<'static, str>,
    items: Vec<(ItemIcon, Cow<'static, str>)>,
    on_select: Option<Callback<usize, ()>>,
    primary_action: Option<Callback<usize, ()>>,
    context_menu: Option<ItemMenu>,
    style: Theme,
    key: DiffKey,
    overrides: Overrides,
}

impl PathControl {
    pub fn new(label: impl Into<Cow<'static, str>>) -> Self {
        Self {
            label: label.into(),
            items: Vec::new(),
            on_select: None,
            primary_action: None,
            context_menu: None,
            style: Theme::tengen(),
            key: DiffKey::None,
            overrides: Overrides::default(),
        }
    }

    pub fn style(
        mut self,
        restyle: impl Fn(PathControlStyle) -> PathControlStyle + 'static,
    ) -> Self {
        self.style = self.style.style(restyle);
        self
    }

    pub fn item(mut self, icon: Symbol, name: impl Into<Cow<'static, str>>) -> Self {
        self.items.push((ItemIcon::Symbol(icon), name.into()));
        self
    }

    /// An item with its own image (SVG, PNG or JPEG bytes) in its colors, as Finder's file icons.
    pub fn image_item(
        mut self,
        image: impl Into<Bytes>,
        name: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.items
            .push((ItemIcon::Image(image.into()), name.into()));
        self
    }

    pub fn on_select(mut self, callback: impl Into<Callback<usize, ()>>) -> Self {
        self.on_select = Some(callback.into());
        self
    }

    /// Runs on a double click of an item, as `NSPathControl.doubleAction`.
    pub fn primary_action(mut self, action: impl Into<Callback<usize, ()>>) -> Self {
        self.primary_action = Some(action.into());
        self
    }

    /// A secondary click on an item opens the menu built for its index; `on_activate` gets the chosen item's id.
    pub fn context_menu(
        mut self,
        menu: impl Fn(usize) -> Vec<MenuItem> + 'static,
        on_activate: impl Into<Callback<String, ()>>,
    ) -> Self {
        self.context_menu = Some((Callback::new(menu), on_activate.into()));
        self
    }
}

forward_overrides!(PathControl);

forward_key!(PathControl);

impl Component for PathControl {
    forward_key!();

    fn render(&self) -> impl IntoElement {
        let style: PathControlStyle = resolve(&self.style);
        let state = ControlState::default();
        let paints = Paints::current(state);
        let icon_ink = paints.color(style.icon.resolve(state));
        let chevron_ink = paints.color(style.chevron.resolve(state));
        let last = self.items.len().saturating_sub(1);
        let crumbs = self
            .items
            .iter()
            .enumerate()
            .flat_map(|(index, (icon, item))| {
                let on_select = self.on_select.clone();
                let crumb = rect()
                    .a11y_role(AccessibilityRole::Link)
                    .a11y_alt(item.clone())
                    .maybe(on_select.is_some(), |el| {
                        el.on_press(move |_| {
                            if let Some(on_select) = &on_select {
                                on_select.call(index);
                            }
                        })
                    })
                    .map(self.primary_action.clone(), |el, action| {
                        el.on_mouse_down(move |event: Event<MouseEventData>| {
                            if EventsCombos::<()>::pressed(event.global_location).is_double() {
                                action.call(index);
                            }
                        })
                    })
                    .map(self.context_menu.clone(), |el, (menu, on_activate)| {
                        context_menu(el, menu.call(index), on_activate)
                    })
                    .direction(Direction::Horizontal)
                    .cross_align(Alignment::Center)
                    .spacing(style.icon_gap)
                    .child(match icon {
                        ItemIcon::Symbol(icon) => item_symbol(
                            *icon,
                            style.icon_size,
                            SYMBOL.stroke * style.icon_size / SYMBOL.grid,
                            icon_ink,
                        ),
                        ItemIcon::Image(image) => Image::data(image.clone())
                            .size(style.icon_size)
                            .into_element(),
                    })
                    .child(
                        with_font(label().text(item.clone()), style.font)
                            .max_lines(1)
                            .color(paints.fill(&style.label)),
                    )
                    .into_element();
                let separator = (index < last).then(|| {
                    path_location_arrow(chevron_ink).unwrap_or_else(|| {
                        symbol(Symbol::ChevronRight, style.chevron_size, chevron_ink).into_element()
                    })
                });
                std::iter::once(crumb).chain(separator)
            });
        let root = dimmed(
            rect()
                .a11y_role(AccessibilityRole::Navigation)
                .a11y_alt(&*self.label)
                .height(Size::px(style.height))
                .direction(Direction::Horizontal)
                .cross_align(Alignment::Center)
                .spacing(style.gap)
                .children(crumbs),
            style.opacity,
        );
        self.overrides.apply(root)
    }
}
