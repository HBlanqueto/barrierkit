# 7. Menus and popovers

**Goal:** show a context menu, open a popover and add a tooltip.
**Scope:** menu items (`MenuItem`), the menu list (`MenuView`), its keyboard,
shortcuts, mnemonics and submenus; the view modifiers
(`.context_menu`, `.help`, `.popover`, `.focus_ring`) and `Popover`. The menu bar menu
(`MainMenu`) is in [13. App](13-app.md). The pop-up button (`PopUpButton`) is
a control: [5. Controls](05-controls.md).
Popup surfaces in general (`Popups`, `PopupSpec`) are in
[8. Windows](08-windows.md#popups).
**Reader:** anyone who adds a menu, a popover or a tooltip to an app.
**Input:** a window that runs with `Application` or `run_window`
([2. Your first app](02-first-app.md)). **Output:** a view with a context
menu, a button that opens a popover and a control with a tooltip.

## Steps

1. Build the items. Each action has an `id` that comes back when it is chosen:

   ```rust
   use bk::menu::{CheckState, MenuItem};

   let items = vec![
       MenuItem::action("open", tr!("open")).with_shortcut("Ctrl+O"),
       MenuItem::action("hidden", tr!("hidden-files")).with_check(CheckState::Checkbox(true)),
       MenuItem::Separator,
       MenuItem::submenu(tr!("share"), vec![MenuItem::action("mail", tr!("mail"))]),
   ];
   ```

2. Call `.context_menu` on the element that receives the secondary click:

   ```rust
   Text::new(tr!("file-name")).context_menu(items, |id: String| {
       // run the action `id`
   })
   ```

3. For a popover, keep a `State<bool>` and call `.popover` on the view it
   points at ([11. Views](11-views.md#sheet)):

   ```rust
   let mut showing = use_state(|| false);
   rect()
       .child(Button::new(tr!("info")).on_press(move |_| showing.set(true)))
       .popover(showing, (264.0, 56.0), || {
           rect().padding(12.0).child(Text::new(tr!("hello"))).into()
       })
   ```

4. Add a tooltip with `.help`. It works on a control as it does on `rect()`:

   ```rust
   use bk::compact::IconButton;

   IconButton::new(Symbol::Plus, tr!("add")).help(tr!("add-folder"))
   ```

## Menu items

`MenuItem` (`bk::menu`) is an enum. Build it with the constructors
and adjust it with the `with_*` methods; a method that does not apply to the
variant does nothing.

| Constructor | Variant | What it is |
|---|---|---|
| `MenuItem::action(id, label)` | `Action` | A command. Enabled, no check, no icon |
| `MenuItem::submenu(label, items)` | `Submenu` | A row that opens `items` in a child menu |
| `MenuItem::header(label)` | `Header` | A section title; not selectable. With `.with_icon(..)` or `.with_detail(text)` it is the summary row that heads a share menu: the picture, the title and a second line |
| `MenuItem::Separator` | `Separator` | A line between groups |
| `MenuItem::placeholder(label)` | `Action` | A disabled action with an empty `id`, for rows such as "No Items" |
| `MenuItem::palette(items)` | `Palette` | The actions in `items`, drawn as one horizontal row of icons, like `NSMenu.PresentationStyle.palette`. ← and → walk it; Enter picks |

| Method | Applies to | Effect |
|---|---|---|
| `.with_shortcut(text)` | `Action` | Shows the shortcut at the right ([Shortcuts](#shortcuts)). It only shows it: the window menu or the app handles the key |
| `.with_enabled(bool)` | `Action`, `Submenu` | A disabled row is gray and skipped by the keyboard |
| `.with_alternate(bool)` | `Action` | AppKit's `isAlternate`: the item takes the row of the one above it while Option (Alt) is held, as Finder's ⌥ items, and is hidden otherwise; in the macOS menu bar, in the kit's own menus, and in a Linux bar that reads dbusmenu's `x-bk-alternate`. The menu keeps its width. Its shortcut must differ from the item above only by modifiers |
| `.with_check(CheckState)` | `Action` | `None` (default), `Checkbox(bool)`, `Radio(bool)`, `Mixed` or `Minimized`: a check mark, a dot, a dash or the diamond of a minimized window in the leading column. The check, dash and the submenu chevron are strokes of the label color, as in AppKit |
| `.with_icon(MenuIcon)` | `Action`, `Submenu` | An icon before the label |
| `.with_badge(text)` | `Action` | A counter at the right, before the shortcut, like `NSMenuItemBadge` |
| `.with_id(id)` | `Submenu` | Gives the submenu an id, so `MainMenu` can find it |
| `.label()` | all | The label, or `None` for `Separator` and `Palette` |

`MenuIcon` has four variants:

| Variant | Build | What it draws |
|---|---|---|
| `Svg(Arc<str>)` | `MenuIcon::svg(text)` | An SVG, tinted with the row color. It is as tall as the other icons and keeps the width over height of its root `width` and `height` |
| `Swatch(Rgba)` | `MenuIcon::Swatch(color)` | A color circle |
| `System(Symbol)` | `MenuIcon::System(Symbol::Trash)` | A symbol, like SwiftUI's `Label(_, systemImage:)` in a menu. The macOS menu bar sets it as `NSMenuItem.image` (the system's symbol, sized by AppKit); the kit's own menus draw it as [`Image::system`](04-appearance-and-tokens.md#symbols) does |
| `Image(Bytes)` | `MenuIcon::Image(png)` | A PNG, JPEG or SVG in its own colors, such as an app's icon in Open With. The macOS menu bar draws it at 16 pt, AppKit's small icon size; the kit's menus at the icon column's size. The macOS menu bar draws no `Svg` or `Swatch` icon |

The leading column for check marks exists only if some row uses it. If any row
has an icon, every row of the menu reserves the icon column, so the titles of
the rows without one line up with the rest; a checked row keeps its icon. The
icon column fits the widest icon of the menu, as in AppKit, and the icon has the
text color of its row. The icon is `MENU_ICON_TEXT_GAP` (8) before the title.

An app action from [13. App](13-app.md) becomes an item with
`action.item(enabled)` or `action.item_with(enabled, check)`.

## Menu view

`MenuView` draws a list of items. `.context_menu` and `PopUpButton` create it
for you; build one directly only for your own menu surface.

```rust
MenuView::new(items, |id: String| { /* chosen */ }, || { /* close every level */ })
    .with_surface(SurfaceKind::Toplevel)
```

`MenuView::new(items, on_activate, on_dismiss_all)` reports the chosen
action's `id` through `on_activate`, then calls `on_dismiss_all`.

| Method | Effect |
|---|---|
| `.with_surface(SurfaceKind)` | Palette for a window (`Toplevel`) or a shell surface (`LayerShell`, default). `SurfaceKind` is in `bk::theme` |
| `.with_popover_metrics()` | Uses the `MENU_POPOVER` sizes (24 px rows, 4 px padding, 180 px minimum width), the look of an app menu on macOS |
| `.with_items_source(f)` | Reads the items from `f` on every render instead of the fixed list |
| `.with_focused_index(Some(i))` | The row focused when it opens |
| `.with_popup_spec(spec)` | The `PopupSpec` a submenu was opened with; the menu resizes its popup with it, and ← closes a menu that has one |
| `.style(\|s\| ..)` | Changes the `MenuStyle` of this menu and its submenus ([Style](#style)) |

`MenuView::preferred_size(&items, palette)` returns the `(width, height)` the
items need; open the popup with that size. Long labels are cut in the middle
with "…" at the palette's maximum width. An empty list shows a disabled
"No Items" row.

The keyboard works while the menu is open:

| Key | Effect |
|---|---|
| ↑, ↓ | Previous or next selectable row; headers, separators and disabled rows are skipped |
| Home, End | First or last selectable row |
| Enter, Space | Chooses the focused action or opens the focused submenu |
| → | Opens the focused submenu |
| ← | Closes this submenu; a top menu stays open |
| Esc | Closes this menu |
| Alt (held) | Underlines the mnemonics ([Mnemonics](#mnemonics)) |

A menu taller than its popup shows scroll arrows at the ends. Hovering one
scrolls a third of a row every `MENU_SCROLL_TICK_MS` (30 ms); the wheel also
scrolls.

### Style

Every menu, pop-up menu and popover draws from a
[`MenuStyle`](../../.claude/skills/barrierkit-app/styles.md#menustyle), resolved through the theme and the
container styles of the view that opened it:

```rust
VStack::new()
    .child(PopUpButton::new("Sort", sort).item("Name").item("Date"))
    .control_style(|s: MenuStyle| MenuStyle { item_radius: 0.0, ..s })
```

## Shortcuts

A shortcut is text: modifiers and a key joined with `+`, in any case.

| Part | Accepted names | Shown on Linux | Shown on macOS |
|---|---|---|---|
| Control | `Ctrl`, `Control`, `Primary` | ⌃ | ⌘ |
| Alt | `Alt`, `Option`, `Opt`, `Mod1` | ⌥ | ⌥ |
| Shift | `Shift` | ⇧ | ⇧ |
| Super | `Super`, `Meta`, `Cmd`, `Command` | ❖ | ⌃ |
| Named keys | X keysym names or aliases: `Escape`/`Esc`, `Return`/`Enter`, `Tab`, `space`, `BackSpace`, `Delete`, `Left`, `Right`, `Up`, `Down`, `Home`, `End`, `Page_Up`, `Page_Down`, `comma`, `period`, `minus`, `plus`, `equal`, `slash`, `question`, `backslash`, `semicolon`, `apostrophe`, `bracketleft`, `bracketright` | ⎋ ↩ ⇥ ␣ ⌫ ⌦ ← → ↑ ↓ ↖ ↘ ⇞ ⇟ and the character | the same |
| Any other single character | itself | in upper case | in upper case |

Modifiers are shown in the order ⌃ ⌥ ⇧ ❖ on Linux and ⌃ ⌥ ⇧ ⌘ on macOS, the
same keys the native menu bar draws.

| Function | What it does |
|---|---|
| `format_shortcut(text)` | `"Ctrl+Shift+G"` → `"⌃⇧G"` on Linux, `"⇧⌘G"` on macOS |
| `shortcut_matches(text, modifiers, &key)` | `true` when a key event is that shortcut. Only Control, Alt, Shift and Super count |

## Mnemonics

A mnemonic is the letter that Alt underlines. Put `MNEMONIC_MARK`
(U+2063, invisible separator) right before that letter in the label:

```rust
let label = format!("{}Open", bk::menu::MNEMONIC_MARK);
```

While Alt is held, the menu underlines the letter after the mark. The mark is
never drawn. Pressing the letter does not choose the
row. `strip_mnemonic(label)` returns the label without the mark.

## Submenus

A `Submenu` row opens its items in a child popup, to the right or, when there
is no room, to the left. The pointer opens it after `MENU_SUBMENU_INTENT_MS`
(210 ms). While the pointer moves towards an open submenu, the rows it crosses
do not close it. Submenus open only when the `MenuView` lives in a popup.

## View modifiers

`modifiers::ViewModifiers` is a trait in the prelude. Its methods return the
same element, like SwiftUI's view modifiers. It is implemented for every
type with Freya's `EventHandlersExt`: `rect`, `label`, `Text`, `VStack`,
`HStack`, the kit's view types, such as `Divider`, and every control
([modifiers on controls](05-controls.md#modifiers-on-controls)).

| Method | SwiftUI | What it adds |
|---|---|---|
| `.context_menu(items, on_activate)` | `.contextMenu` | A menu at the pointer on secondary click |
| `.help(text)` | `.help(_:)` | A tooltip |
| `.popover(is_presented, size, content)` | `.popover(isPresented:content:)` | A [`Popover`](#popover) that points at the element while the `State<bool>` is `true` ([11](11-views.md#sheet)) |
| `.focus_ring(corner_radius, color)` | — | A ring around the element |
| `.foreground_style(ShapeStyle)` | `.foregroundStyle(_:)` | The text color of `Text`, `label` or `paragraph` |
| `.background_style(ShapeStyle)` | `.background(_:ignoresSafeAreaEdges:)` | A background paint, with blur for a material |
| `.shadows(Vec<ShadowStyle>)` | `.shadow(color:radius:x:y:)` | Shadows |

The last three take the paint types of the styling system and are described
in [Styles and themes](../../.claude/skills/barrierkit-app/styles.md#paint-on-views).

A modifier sets Freya event handlers on the element: `.context_menu` sets
`on_secondary_down`; `.help` sets `on_pointer_enter`, `on_pointer_move`,
`on_pointer_leave` and `on_pointer_down`; `.popover` sets `on_sized`. A handler for the same event, set
before or after, replaces the other one. On a control the handlers sit on a node
around it, so they never replace the control's own.

### `.context_menu`

`element.context_menu(items, on_activate)` adds a secondary-click handler to
`element`. On a secondary press it opens a `MenuView` at the
pointer, with the popover metrics, as a popup with a grab. Choosing an action
calls `on_activate(id)` and closes the menu; a click outside, Escape or the
window losing focus closes it. One menu is open at a time: a secondary click
elsewhere closes the open one and opens the new one at the new point. The
popup flips and slides to stay on screen. Inside another view with a menu,
the innermost one opens. As AppKit's, a menu lights no row
when it opens under the pointer, only once the pointer moves; the arrow keys
start at the first row.

Text fields and `TextEditor` already have their own edit menu
([6. Text and editing](06-text-and-editing.md)).

The menu is clear, `theme::over_glass`: the system draws the menu glass
under it, so the menu takes its measured blur. Where no system draws it, the
menu is solid and the kit draws its surface
([The popup surface on Linux](#the-popup-surface-on-linux)). The glass has one
veil, lift and cap for the light scheme and one for the dark ones. The ink follows the
panel, not the colour scheme ([Glass over a backdrop](04-appearance-and-tokens.md#glass-over-a-backdrop)).
With Increase Contrast it keeps its solid fill and takes the contrast inks and
the strong separator of the contrast palette. Under Reduce Transparency Malaysia
draws the real menu's solid in dark, `bg-raised` (`#191919`), and the material's
in light, which is not measured; on macOS, where a panel's menu material is lighter
than a real menu's, the kit paints the solid `bg` (`bg-raised`), as Finder's
menu. On macOS the dark menu material of a panel is darker than a real menu's, so
the panel lays white at `TITLEBAR_SYSTEM_VEIL` over it (37 to 45 over a dark
window, as Finder's context menu, measured 2026-12-10). Under Reduce
Transparency a dark menu with no arrow takes no veil: the panel draws Finder's
rim instead, a 1 px `GLASS_MENU_REDUCED_OUTLINE_DARK` outline and a 1 px
`GLASS_MENU_REDUCED_HIGHLIGHT_DARK` line along the top inside it
([Reduce Transparency](../research/reduce-transparency.md)). A light menu keeps
the material under its `#ffffff` fill until it is measured. The panel's corner is `CORNER_MENU` with AppKit's continuous curve.

### `.help` (tooltips)

`element.help(text)` shows `text` as a tooltip over `element`. `text` is
`impl Into<Cow<'static, str>>`. `.help` calls a hook: call it on
every render, never inside a condition. The tooltip works like this:

1. The pointer enters the element and stays `TOOLTIP.delay_ms` (1500 ms).
2. The tooltip opens as a popup without a grab, `TOOLTIP.pointer_gap` (19 px)
   below the pointer.
3. It closes when the pointer leaves, when a button is pressed and when the
   component is dropped.

It draws `SUBHEADLINE` text on a `TOOLTIP.padding_x` (6) by `padding_y` (3)
padding, with a corner of `TOOLTIP.radius` and the fill and ink of the
appearance (`bg_*`, `ink_*`, opaque with Increase Contrast). A text wider than
`TOOLTIP.wrap_after` wraps at `wrap_width`. It draws no border: the system
adds the edge and the shadow, or the kit does where no system draws them, with
the fill made solid ([The popup surface on Linux](#the-popup-surface-on-linux)).
The numbers are in
[the metrics](../research/macos-control-metrics.md#tooltips).

### `.focus_ring`

`element.focus_ring(corner_radius, color)` draws a ring of `FOCUS_RING.width`
(3) in `color` just outside the element: an outer border that follows the
element's corners, or `corner_radius` when the element has none. It needs an
element with a style: `rect`, `VStack`, `HStack` or a rect-like view type, not
`label` or `Text`. A control uses it as a selection
mark; the keyboard focus ring is `Interaction::focus_ring`
([5. Controls](05-controls.md#building-a-new-control)).

The keyboard focus ring draws `Resolved::focus_ring`: as macOS does, a
translucent ring (the `focus_ring` of the accent at 49.8%). Over a light or
busy surface that ring can fall under the 3:1 contrast of WCAG 2.2 §1.4.11. With
Increase Contrast (`contrast`) it is opaque, and a color macOS has no name for
moves until it reaches 3:1 on the window
([4. Accents](04-appearance-and-tokens.md#accents)). The `color` of this
modifier is the caller's and is not changed.

## Popovers

### `Popover`

`popover::Popover` is `NSPopover`. `Popover::new(size, content)` builds it and
`.show(anchor)` opens it below `anchor`, an `Area` in window coordinates, and
returns its `PopupId`. `.on_dismissed(f)` runs `f` when it closes. Use it
directly only for an anchor of your own; `.popover` above tracks the view's
area for you:

| Argument | What it is |
|---|---|
| `size` | `(width, height)` of the content, which is the whole card, as in `NSPopover`: its `contentSize` is the card (200 × 120 content gives a 200 × 120 card with a 13 high arrow). On Linux the popup adds the arrow band, `POPOVER.arrow_height` (13), on top; on macOS AppKit draws the arrow outside the content. Pad the content in the closure |
| `content` | A closure that returns the content as an `Element`. The popover draws the background |
| `anchor` | The area the arrow points at |

It opens with a grab: a click outside closes it, and on macOS Escape too. It
slides sideways to stay on screen. On Linux the card sits `POPOVER.gap` (18)
below the anchor, arrow band included, where Finder's tags popover sits 17 pt
under its toolbar capsule's rim.

On macOS it is a real `NSPopover`, transient as SwiftUI's `.popover`, whose
content view is the kit's Metal layer drawn clear: AppKit draws the Liquid
Glass body, the arrow, the shadow and the placement, and follows Reduce
Transparency. A click in a popup opened from the popover keeps it open.
AppKit shows no popover from the part of the content view under the titlebar,
so an anchor there, such as a toolbar button's frame, points from the titlebar's
own view, as an `NSToolbarItem`'s popover does.

On Linux the app asks Malaysia, with `limitless_window_style_v1.set_popover` (version
2), for the shape of `NSPopover` on macOS 26: a continuous 20 px corner and a
26.17 × 12.41 px arrow with a round tip, filleted into the body, pointing at the
centre of the anchor. The compositor clips, borders and shadows that shape
([Malaysia ADR 0059](https://github.com/HBlanqueto/malaysia/blob/main/docs/decisions.md)).
The measurements come from the Flutter package
[`popover`](https://pub.dev/packages/popover), taken from AppKit on macOS
26.7. Without version 2, the kit draws a plain card with the popover corner and
no arrow band ([The popup surface on Linux](#the-popup-surface-on-linux)).

### The popup surface on Linux

AppKit draws the surface of every popup on macOS, and Malaysia frames the
popups of clients of `limitless_window_style_v1` version 2 or later. Elsewhere
(GNOME, KDE Plasma, sway, a Malaysia below version 2) no compositor draws one,
so the kit draws it, in light and in dark. `SystemPopupFrames` holds the
decision. A second one, `PopupMaterials`, says whether the system draws a
material under the popup; `theme::over_glass`, tooltips and popovers read it.

1. The fill: with `limitless_effects_v1` (any Malaysia) the compositor draws
   the material. Each popup sends a `behind_window` visual effect on its own
   surface, `menu`, `popover`, `tool_tip` or `sheet` by kind, shaped to its
   rectangle inside the margin with the corner of step 2, and the kit leaves the
   fill out: `over_glass` turns the menu palette clear, a tooltip keeps its
   translucent colour. The effect goes too when the compositor frames the
   popup; it then covers the whole surface, which has no margin, and its
   material tells the compositor the popup's kind. The compositor also draws
   the solid of Reduce Transparency. Without the protocol the fill is solid:
   `over_glass` keeps the menu palette (`bg-raised`), a tooltip takes its
   colour made opaque, a popover its `popover_style()` fill.
2. The content is clipped to the corner of its kind: `CORNER_MENU` for menus,
   `POPOVER.radius` for popovers, `CORNER_TOOLTIP` for tooltips. A sheet popup
   paints its own panel, unless the compositor frames it.
3. The window's frame lines (`FRAME_LINES_*`) draw the outline, as on a window
   the kit frames.
4. The shadow is AppKit's for a panel that is not main:
   `WINDOW_SHADOW_*.inactive` and `WINDOW_SHADOW_SPREAD`. The popup surface
   grows by a margin that holds it (`PopupFrame::margin`, 31 px). The window
   geometry (`xdg_surface.set_window_geometry`) and the input region stay the
   popup's own rectangle, so the positioner places it and clicks on the shadow
   go through. A submenu's anchor moves into its parent's geometry.
5. Closing: the compositor ends a grabbed popup on a click outside the app.
   A click on the app's own window comes to the app, so the kit closes the
   window's grabbed popups and the click goes no further, as AppKit's. Escape
   closes a popover, as it closes a menu.

### Other popover shapes

`Popups::open_popover(spec, content, shape)` opens any popup as a popover.
The compositor puts the arrow on the edge that faces the anchor rectangle:
the bottom edge when the popup opens above it, the right edge when it opens
to its left, the left edge when it opens to its right, and the top edge
otherwise. Add `POPOVER.arrow_height` (12.41) on that edge to `spec.size` and
leave that band empty in `content`.

`PopoverShape` picks the corner and the arrow:

| Shape | Corner | Arrow | Used by |
|---|---|---|---|
| `Popover` | `POPOVER.radius` (20) | `POPOVER`, 26.17 × 12.41 | `Popover` |
| `Menu` | the menu corner, `components.shell.menu.panel.radius` (12; `CORNER_MENU.fitted` 12.5) | `POPOVER`, 26.17 × 12.41, with the `DOCK_MENU_ARROW_*` tip (6) and fillet (8) | the desktop shell's Dock menu |
| `Label` | `DOCK_LABEL_RADIUS` (12, the menu bar's title pill), with circular arcs | `DOCK_LABEL_ARROW_*`, 22 × 6.5 | the name over a Dock icon |

`Menu` and `Label` need `limitless_window_style_v1.set_popover_shape`
(version 7). Without it, the popup keeps a plain frame.

On macOS the runner draws `Menu` and `Label` itself
(`platform/macos/arrow.rs`): the body and the arrow are one outline of
circular arcs, which is the `maskImage` of the popup's `NSVisualEffectView`,
so the material and the window shadow follow it, and a mask of the content
layer. The edge and the tip follow the compositor's rules above. A `Popover`
is an `NSPopover` ([`Popover`](#popover)).

## Helpers

| Function | What it does |
|---|---|
| `pop_up_centered(items, control, on_activate)` | As `pop_up`, centred under `control`, as Finder's Share menu |
| `pop_up(items, control, on_activate)` | Opens `items` below `control` (a frame in the window, as a control's `on_sized` gives it) and sends the chosen id, as `NSMenu.popUp(positioning:at:in:)`. Call it from a component or a side effect, not from a menu bar action, which runs outside Freya |
| `normalize_separators(&mut items)` | Removes leading, trailing and repeated separators, also in submenus |
| `measure_text(text, size)` | Width in pixels of `text` in the system sans font at `size` |
| `measure_text_weight(text, size, weight)` | The same with a `FontWeight` |
| `truncate_middle(text, width, measure)` | `text` cut in the middle to `width` with «…», as AppKit's `NSLineBreakByTruncatingMiddle`; `measure` gives a string's width |
| `measure_wrapped(text, size, weight, width)` | The widest line and the number of lines of `text` wrapped at `width`: `(f32, usize)` |

The type alias `ItemsSource` names the `Rc` closure that `.with_items_source`
stores.

Next: [8. Windows](08-windows.md).
