use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use ctdesign::{DRAG, HAIRLINE, Rgba, SUBHEADLINE, SYMBOL, TAB_BAR};
use freya_core::prelude::*;
use torin::prelude::{Alignment, Area, Content, Direction, Gaps, Position, Size};

use crate::animation::use_animated;
use crate::app::{MenuActions, NEW_TAB};
use crate::platform::backdrop::{Declared, GlassLook};
use crate::platform::{Timers, WindowControls};
use crate::style::with_font;
use crate::styles::{Animation, ControlState, Paints, Role, ShapeStyle, per_scheme};
use crate::symbol::{ImageScale, Symbol, SymbolWeight, SystemLook, control_symbol};
use crate::theme;

const PLUS_LOOK: SystemLook = SystemLook {
    points: TAB_BAR.plus_glyph,
    weight: SymbolWeight::Regular,
    scale: ImageScale::Medium,
};
const CLOSE_LOOK: SystemLook = SystemLook {
    points: TAB_BAR.close_glyph,
    weight: SymbolWeight::Regular,
    scale: ImageScale::Small,
};

/// Finder's window tab bar, drawn by the kit where the system draws none: a track of equal tabs and a "+". The tabs are
/// the windows of the group; the one drawing it is the selected one.
pub(crate) struct TabBar(pub(crate) Vec<WindowControls>);

impl PartialEq for TabBar {
    fn eq(&self, other: &Self) -> bool {
        self.0
            .iter()
            .map(WindowControls::id)
            .eq(other.0.iter().map(WindowControls::id))
    }
}

impl Component for TabBar {
    fn render(&self) -> impl IntoElement {
        let own = WindowControls::get().id();
        let count = self.0.len();
        // A tab just added mounts its bar with one tab fewer, so it grows in at the trailing end, as Finder's does.
        let grows_in = count > 1 && self.0.last().is_some_and(|tab| tab.id() == own);
        let mut grown = use_state(|| !grows_in);
        use_side_effect(move || {
            if !*grown.peek() {
                grown.set(true);
            }
        });
        let target = if *grown.read() { count } else { count - 1 };
        let shown = use_animated(
            target as f32,
            Animation::Spring {
                duration_ms: TAB_BAR.spring_ms,
                bounce: TAB_BAR.spring_bounce,
            },
        )
        .max(1.0);
        let mut track = use_state(|| 0.0f32);
        let inner = (*track.read() - 2.0 * inset()).max(0.0);
        let width = inner / shown;
        let actions = use_hook(try_consume_root_context::<MenuActions>);
        let tabs = self.0.iter().enumerate().map(|(index, tab)| {
            let last = index + 1 == count;
            let previous_selected = index > 0 && self.0[index - 1].id() == own;
            Tab {
                selected: tab.id() == own,
                window: tab.clone(),
                width: if last {
                    width.min(inner - width * (count - 1) as f32)
                } else {
                    width
                },
                divider: index > 0 && tab.id() != own && !previous_selected,
            }
            .into_element()
        });
        rect()
            .width(Size::fill())
            .height(Size::px(TAB_BAR.band))
            .padding(Gaps::new(0.0, TAB_BAR.trailing, 0.0, TAB_BAR.leading))
            .direction(Direction::Horizontal)
            .content(Content::flex())
            .spacing(TAB_BAR.gap)
            .child(
                glass(
                    rect()
                        .width(Size::flex(1.0))
                        .height(Size::px(TAB_BAR.height))
                        .corner_radius(TAB_BAR.height / 2.0)
                        .on_sized(move |event: Event<SizedEventData>| {
                            track.set_if_modified(event.area.width())
                        }),
                    (*track.read(), TAB_BAR.height),
                    [TAB_BAR.track_light, TAB_BAR.track_dark],
                    Some([TAB_BAR.glass_tint_light, TAB_BAR.glass_tint_dark]),
                )
                .child(
                    rect()
                        .width(Size::fill())
                        .height(Size::fill())
                        .padding(inset())
                        .direction(Direction::Horizontal)
                        .children(tabs),
                ),
            )
            .child(
                glass(
                    rect()
                        .width(Size::px(TAB_BAR.plus))
                        .height(Size::px(TAB_BAR.plus))
                        .corner_radius(TAB_BAR.plus / 2.0),
                    (TAB_BAR.plus, TAB_BAR.plus),
                    [TAB_BAR.plus_light, TAB_BAR.plus_dark],
                    None,
                )
                .center()
                .a11y_role(AccessibilityRole::Button)
                .a11y_alt(crate::i18n::text!("new-tab"))
                .on_press(move |_| {
                    if let Some(actions) = &actions {
                        actions.dispatch(NEW_TAB.id);
                    }
                })
                .child(symbol(Symbol::Plus, PLUS_LOOK, Role::Label)),
            )
    }
}

// Finder's track and "+" are Liquid Glass: AppKit's or the compositor's where it composes glass (limitless on
// Linux), else their tint alone.
fn glass(
    capsule: Rect,
    (width, height): (f32, f32),
    [light, dark]: [Rgba; 2],
    tint: Option<[Rgba; 2]>,
) -> Rect {
    if crate::glass::native_glass() && width > 0.0 {
        // The native glass draws its HAIRLINE rim outside its frame, as `ToolGroup`'s does.
        let size = (width - 2.0 * HAIRLINE, height - 2.0 * HAIRLINE);
        capsule.child(Declared::glass(
            size.1 / 2.0,
            size,
            (HAIRLINE, HAIRLINE),
            GlassLook {
                tint: tint.map(|[light, dark]| per_scheme([light, dark, dark])),
                ..GlassLook::default()
            },
        ))
    } else {
        capsule.background(theme::color(per_scheme([light, dark, dark])))
    }
}

fn inset() -> f32 {
    (TAB_BAR.height - TAB_BAR.tab_height) / 2.0
}

fn symbol(symbol: Symbol, look: SystemLook, ink: Role) -> Element {
    let paints = Paints::current(ControlState::default());
    control_symbol(
        symbol,
        look.points,
        SYMBOL.stroke * look.points / SYMBOL.grid,
        paints.color(&ShapeStyle::Role(ink)),
        look,
    )
}

struct Tab {
    window: WindowControls,
    selected: bool,
    width: f32,
    divider: bool,
}

impl PartialEq for Tab {
    fn eq(&self, other: &Self) -> bool {
        self.window.id() == other.window.id()
            && (self.selected, self.width, self.divider)
                == (other.selected, other.width, other.divider)
    }
}

impl Component for Tab {
    fn render(&self) -> impl IntoElement {
        let mut hovered = use_state(|| false);
        let mut area = use_state(Area::default);
        let mut dragged_over = use_state(|| false);
        let hovers = use_hook(|| Rc::new(Cell::new(0u64)));
        let paints = Paints::current(ControlState::default());
        let selected = self.selected;
        let title = self.window.shown_title.read().clone();
        let ink = if selected {
            Role::Label
        } else {
            Role::SecondaryLabel
        };
        let font = ctdesign::Font {
            // AppKit's selected tab title is medium, the others regular.
            weight: if selected { 510 } else { SUBHEADLINE.weight },
            ..SUBHEADLINE
        };
        let (select, close, spring) = (
            self.window.clone(),
            self.window.clone(),
            self.window.clone(),
        );
        let springs = hovers.clone();
        rect()
            .width(Size::px(self.width.max(0.0)))
            .height(Size::px(TAB_BAR.tab_height))
            .corner_radius(TAB_BAR.tab_height / 2.0)
            .center()
            .maybe(selected, |tab| {
                tab.background(theme::color(per_scheme([
                    TAB_BAR.selected_light,
                    TAB_BAR.selected_dark,
                    TAB_BAR.selected_dark,
                ])))
            })
            .maybe(
                !selected && (*hovered.read() || *dragged_over.read()),
                |tab| {
                    tab.background(theme::color(per_scheme([
                        TAB_BAR.hover_light,
                        TAB_BAR.hover_dark,
                        TAB_BAR.hover_dark,
                    ])))
                },
            )
            .a11y_role(AccessibilityRole::Tab)
            .a11y_alt(title.clone())
            .on_pointer_enter(move |_| hovered.set(true))
            .on_pointer_leave(move |_| hovered.set(false))
            .on_sized(move |event: Event<SizedEventData>| area.set_if_modified(event.area))
            // A drag held over a tab selects it after the spring delay, so the drop lands in its window, as Finder's.
            .on_global_file_hover(move |event: Event<FileEventData>| {
                let at = (event.cursor.x as f32, event.cursor.y as f32);
                let over = area.peek().contains(at.into());
                if over == *dragged_over.peek() {
                    return;
                }
                dragged_over.set(over);
                hovers.set(hovers.get() + 1);
                let (hover, hovers, spring) = (hovers.get(), hovers.clone(), spring.clone());
                if over && !selected {
                    Timers::get().after(
                        Duration::from_millis(DRAG.spring_delay_ms as u64),
                        move || {
                            if hovers.get() == hover {
                                spring.make_key_and_order_front();
                            }
                        },
                    );
                }
            })
            .on_global_file_hover_cancelled(move |_| {
                springs.set(springs.get() + 1);
                dragged_over.set_if_modified(false);
            })
            .on_press(move |_| {
                if !selected {
                    select.make_key_and_order_front();
                }
            })
            .maybe_child(self.divider.then(|| {
                rect()
                    .position(
                        Position::new_absolute()
                            .left(0.0)
                            .top((TAB_BAR.tab_height - TAB_BAR.divider_height) / 2.0),
                    )
                    .width(Size::px(1.0))
                    .height(Size::px(TAB_BAR.divider_height))
                    .background(theme::color(
                        paints.color(&ShapeStyle::Role(Role::SegmentDivider)),
                    ))
            }))
            .maybe_child(hovered.read().then(|| {
                rect()
                    .position(
                        Position::new_absolute()
                            .left(TAB_BAR.close_inset)
                            .top((TAB_BAR.tab_height - TAB_BAR.close) / 2.0),
                    )
                    .width(Size::px(TAB_BAR.close))
                    .height(Size::px(TAB_BAR.close))
                    .center()
                    .a11y_role(AccessibilityRole::Button)
                    .a11y_alt(crate::i18n::text!("close-tab"))
                    .on_press(move |event: Event<PressEventData>| {
                        event.stop_propagation();
                        close.close();
                    })
                    .child(symbol(Symbol::XMark, CLOSE_LOOK, Role::SecondaryLabel))
            }))
            .child(
                with_font(label(), font)
                    .text(title)
                    .color(theme::color(paints.color(&ShapeStyle::Role(ink))))
                    .max_lines(1)
                    .text_overflow(TextOverflow::Ellipsis)
                    .text_align(TextAlign::Center)
                    .width(Size::px(
                        (self.width - 2.0 * TAB_BAR.label_padding_x).max(0.0),
                    )),
            )
            .main_align(Alignment::Center)
    }
}
