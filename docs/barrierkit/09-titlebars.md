# 9. Titlebars

**Goal:** give a window its title bar, choose one of SwiftUI's window designs
and know how the bar looks windowed, in full screen and at the top edge.
**Scope:** `Titlebar`, its `WindowToolbarStyle`, `TrafficLights` and the bar
in Malaysia's focus mode. The window
options and state they read, `WindowStyle` included, are in
[8. Windows](08-windows.md). The sidebar that holds the traffic lights is in
[10. Sidebar](10-sidebar.md).
**Reader:** anyone who designs the window of an app.
**Input:** a window opened with `Application` or `run_window`
([8](08-windows.md#running-a-window)).
**Output:** a window whose bar matches the SwiftUI design it copies, in every
window state.

## Steps

1. Pick the design in [Window designs](#window-designs). A window that keeps
   AppKit's bar (`WindowStyle::TitleBar`, the default) needs nothing more; on
   Linux `Application` draws its `Titlebar`.
2. For any other design, open the window as `WindowStyle::HiddenTitleBar` and
   put a `Titlebar` at the top of the root view:

   ```rust
   Application::new("com.example.notes")
       .window(tr!("notes"), || {
           rect()
               .expanded()
               .child(Titlebar::new().title(tr!("notes")).toolbar(ToolbarItem::new(
                   ToolbarItemPlacement::PrimaryAction,
                   IconButton::new(Symbol::Plus, tr!("new-note")),
               )))
               .child(content)
       })
       .options(|w| w.window_style(WindowStyle::HiddenTitleBar))
       .run()
   ```

3. Choose the bar with `.toolbar_style(..)` and drop the title with
   `.shows_title(false)` when the design does.
4. With a sidebar, pass `.with_sidebar(true)` and `Sidebar::traffic_lights(true)`
   ([10](10-sidebar.md)).
5. To keep the bar out of full screen until the pointer reaches the top edge,
   set `WindowToolbarFullScreenVisibility::OnHover`
   ([8](08-windows.md#window-options)).

## Window designs

Each SwiftUI design has one kit form. The program that opens every one is
[`window_designs.rs`](../../crates/bk/examples/window_designs.rs)
([recipe 50](../../.claude/skills/barrierkit-app/recipes.md#50-every-swiftui-window-design)); the
sidebar design is [`notes_sidebar.rs`](../../crates/bk/examples/notes_sidebar.rs).
Each pair was captured next to its SwiftUI twin, active and inactive, windowed,
in full screen and with the pointer at the top edge, and matches within 1 to
2 px and one color level in Dark
([the measurement](../research/csd-window-designs.md#2-designs-against-states)).

| SwiftUI | Kit | Bar |
|---|---|---|
| `WindowGroup` (`.windowStyle(.titleBar)`) | `WindowStyle::TitleBar`, no `Titlebar` | AppKit's 32 px bar and lights |
| `.windowStyle(.hiddenTitleBar)`, no toolbar | `HiddenTitleBar`, no `Titlebar` | None: the lights over the content, AppKit's on macOS, the kit's on Linux |
| `titlebarAppearsTransparent`, title shown, no toolbar | `HiddenTitleBar`, `Titlebar::new()` with no items, `.toolbar_background_visibility(Hidden)` | 32 px, transparent, the title after the lights |
| `.toolbar { }` (`.windowToolbarStyle(.unified)`) | `HiddenTitleBar`, `Titlebar` with items or `.toolbar_style(Unified)` | 52 px, title at the start in `TOOLBAR_TITLE` |
| `.unified(showsTitle: false)` | `Unified` and `.shows_title(false)` | 52 px; the items follow the lights |
| `.windowToolbarStyle(.unifiedCompact)` | `.toolbar_style(UnifiedCompact)` | 40 px, title at the start |
| `.unifiedCompact(showsTitle: false)` | `UnifiedCompact` and `.shows_title(false)` | 40 px; the items follow the lights |
| `.windowToolbarStyle(.expanded)` | `.toolbar_style(Expanded)` | 68 px: a 28 px title row over a 40 px toolbar row |
| `Settings { TabView { } }` (AppKit's `.preference`, `NSTabViewController` `.toolbar`) | `.toolbar_style(Preference)`, or a `TabView` of `TabViewStyle::toolbar()` ([11](11-views.md#style)) | 88 px: the title centered on a 32 px row over a 56 px row of `Principal` items; only close works |
| `NavigationSplitView` with a `.toolbar` | `SplitView`, `Sidebar::traffic_lights(true)`, `Titlebar::with_sidebar(true)` | 52 px over the detail; the lights in the sidebar |
| `.windowToolbarFullScreenVisibility(.onHover)` | `WindowOptions::window_toolbar_full_screen_visibility(WindowToolbarFullScreenVisibility::OnHover)` | As its design windowed; no bar at rest in full screen |

`WindowStyle::Plain` is not a SwiftUI design: it is a borderless frame drawn as
on Linux, with the kit's own lights. SwiftUI's `.windowStyle(.plain)` is
`WindowStyle::Borderless`: no bar, no lights, only the content
([8](08-windows.md#window-style)).

### Each design and its code

Each picture is the kit's render of the program under it, on Linux in Light
([where the images come from](assets/README.md)). The base is the unified
window of `window_designs.rs`. Each design changes only the lines its section
shows:

```rust
Application::new("com.example.window_designs")
    .window("Hello", || {
        rect()
            .expanded()
            .child(
                Titlebar::new()
                    .toolbar_style(WindowToolbarStyle::Unified)
                    .toolbar(ToolbarItem::new(
                        ToolbarItemPlacement::PrimaryAction,
                        ToolGroup::new().child(IconButton::new(Symbol::Plus, "Add")),
                    )),
            )
            .child(
                rect()
                    .expanded()
                    .center()
                    .child(Text::new("Hello, World").font(TITLE)),
            )
    })
    .options(|window| {
        window
            .size((480, 300))
            .window_style(WindowStyle::HiddenTitleBar)
    })
    .run()
```

#### Title bar

![A window with the kit's title bar](assets/window-designs/title-bar.png)

`cargo run -p bk --example window_designs -- title-bar`

Drop the `Titlebar` and the `.window_style(..)` line: `WindowStyle::TitleBar`
is the default. On Linux `Application` draws the bar, unless the compositor
does: the 32 px titled bar, as AppKit's ([Titlebar](#titlebar)).

```rust
.options(|window| window.size((480, 300)))
```

A `Titlebar` with no items draws the same bar in a `HiddenTitleBar` window;
with `.toolbar_background_visibility(Visibility::Hidden)` it is AppKit's
`titlebarAppearsTransparent` with the title shown
([`document_window.rs`](../../crates/bk/examples/document_window.rs)).

```rust
Titlebar::new().toolbar_background_visibility(Visibility::Hidden)
```

#### Hidden title bar

![A window with no bar](assets/window-designs/hidden-title-bar.png)

`cargo run -p bk --example window_designs -- hidden-title-bar`

Drop the `Titlebar` and keep `WindowStyle::HiddenTitleBar`. The lights over
the content are macOS's own; on Linux an `Application` draws the kit's at the
same place, at (9, 9) in a 32 px strip that moves the window, until a
`Titlebar` or a sidebar takes the top.

#### Unified

![A bar with the title at the start and a toolbar item](assets/window-designs/unified.png)

`cargo run -p bk --example window_designs`

The base as it is.

#### Unified without a title

![A bar whose item follows the lights](assets/window-designs/unified-no-title.png)

`cargo run -p bk --example window_designs -- unified-no-title`

```rust
Titlebar::new()
    .toolbar_style(WindowToolbarStyle::Unified)
    .shows_title(false)
```

#### Compact

![A compact bar with the title at the start](assets/window-designs/compact.png)

`cargo run -p bk --example window_designs -- compact`

```rust
Titlebar::new().toolbar_style(WindowToolbarStyle::UnifiedCompact)
```

#### Compact without a title

![A compact bar whose item follows the lights](assets/window-designs/compact-no-title.png)

`cargo run -p bk --example window_designs -- compact-no-title`

```rust
Titlebar::new()
    .toolbar_style(WindowToolbarStyle::UnifiedCompact)
    .shows_title(false)
```

#### Expanded

![A title row over a toolbar row](assets/window-designs/expanded.png)

`cargo run -p bk --example window_designs -- expanded`

```rust
Titlebar::new().toolbar_style(WindowToolbarStyle::Expanded)
```

#### Sidebar

![A sidebar that holds the lights, beside the bar over the detail](assets/window-designs/sidebar.png)

`cargo run -p bk --example notes_sidebar`

The root view is a `SplitView`. The sidebar takes the lights and the
`Titlebar` goes at the top of the detail:

```rust
SplitView::new(
    Sidebar::new()
        .traffic_lights(true)
        .child(SidebarItem::new("All Notes").symbol(Symbol::DocText)),
    rect()
        .expanded()
        .direction(Direction::Vertical)
        .child(Titlebar::new().title("Notes").with_sidebar(true))
        .child(detail),
)
.sidebar_width(220.0)
```

#### On hover

`cargo run -p bk --example window_designs -- on-hover`

Windowed, it is the unified design, so there is no picture. Add the option:

```rust
.options(|window| {
    window
        .size((480, 300))
        .window_style(WindowStyle::HiddenTitleBar)
        .window_toolbar_full_screen_visibility(WindowToolbarFullScreenVisibility::OnHover)
})
```

## Titlebar

`Titlebar` (`bk::titlebar`, in the prelude) is the bar the kit draws: the
traffic lights (or room for the native ones), a left item, the toolbar items
and the title.

| Method | Default | Effect |
|---|---|---|
| `Titlebar::new()` | — | A bar that reads the title and state from `WindowControls` |
| `.title(text)` | the window title | Replaces the title shown and, like SwiftUI's `navigationTitle`, becomes the window's title, which the Window menu lists |
| `.subtitle(text)` | none | SwiftUI's `navigationSubtitle`: in a unified bar the title turns `TOOLBAR_TITLE_SUBTITLED` (13 semibold) over the subtitle in `SUBHEADLINE`; in an expanded bar the title row reads title – subtitle, through `NSWindow.subtitle` where AppKit draws that row |
| `.shows_title(bool)` | `true` | `false` drops the title and lays the trailing items after the lights, as SwiftUI's `.unified(showsTitle: false)` and `.unifiedCompact(showsTitle: false)` |
| `.toolbar(content)` | none | Adds a `ToolbarItem` or a `ToolbarSpacer`; call it once per item ([Toolbar items](#toolbar-items)) |
| `.toolbar_style(WindowToolbarStyle)` | `Unified` with a sidebar, a `.left` view or items, else none: the titled bar | `Unified`, `UnifiedCompact` or `Expanded`, as SwiftUI's `windowToolbarStyle`, or AppKit's `Preference`; in a `HiddenTitleBar` window it also moves the native lights ([8](08-windows.md#window-style)) |
| `.with_sidebar(bool)` | `false` | Aligns the bar with a sidebar: the title at the start of the detail, the lights in the sidebar |
| `.left(view)` | empty; with a `SplitView` above, the `SidebarToggle` | Items before the navigation items |
| `.title_menu(items, on_activate)` | none | The menu a secondary click on the title text opens, as Finder's folder path menu (`NSWindow`'s document path pop-up); elsewhere on the bar the toolbar's own menu opens |
| `.toolbar_removing(ToolbarDefaultItemKind::SidebarToggle)` | the toggle shows | SwiftUI's `toolbar(removing: .sidebarToggle)`: no `SidebarToggle` in the bar, as Finder's |
| `.spacing(px)` | 0; `SETTINGS.toolbar_gap` (13) beside a sidebar | Gap between the bar's items. Beside a sidebar it is the gap before the title, so the title sits 20 from the sidebar's edge |
| `.close_only(bool)` | `false` | Only the close button works, for dialogs and panels |
| `.hairline(bool)` | `false` | Draws `TitlebarStyle::line()` under the bar, as `NSTitlebarSeparatorStyle.line` |
| `.toolbar_background_visibility(Visibility)` | `Automatic` | `views::table::Visibility::Hidden` leaves the bar with no fill and no hairline, as `.toolbarBackgroundVisibility(.hidden, for: .windowToolbar)` |
| `Titlebar::preview(status, title, fixed)` | — | Draws the bar for a given `WindowStatus` without a window, for previews and tests |

Layout:

- **Unified:** 52 high. The title is `SETTINGS.toolbar_lights_gap` (22) after
  the lights, in `TOOLBAR_TITLE`. The first item (the sidebar toggle, a `.left`
  view or a `Navigation` item) starts `TITLEBAR_TOOLBAR_START.unified` (16) after
  the lights, and the title follows it `SETTINGS.toolbar_gap` (13) later.
- **Titled:** with no items and no `.toolbar_style(..)`, AppKit's titled bar:
  `TITLEBAR.thickness` (32) high, the title `TITLEBAR_EXPANDED_TITLE_GAP` (15)
  after the lights at x 85, in the `row_title` ink, as macOS 26 draws a window
  with no toolbar
  ([research, design A](../research/csd-window-designs.md#2-designs-against-states)).
  On macOS the native lights sit at (9, 9).
- **Compact:** 40 high, the title in `TITLEBAR.font` where an item would start,
  `TITLEBAR_TOOLBAR_START.compact` (22) after the lights, as macOS 26 does; the
  first item lands at x 94, where SwiftUI puts it. A `.close_only(true)` bar
  centers its title, and every bar centers a `Principal` item on the window.
  `TitlebarStyle::title_alignment` overrides the title's place on the titled,
  compact and close-only bars.
- **Expanded:** a `TITLEBAR_EXPANDED_TITLE_HEIGHT` (28) title row, its title
  `TITLEBAR_EXPANDED_TITLE_GAP` (15) after the lights in the dimmer
  `TitlebarStyle::row_title` ink, over a `TITLEBAR_CLIENT_HEIGHT` (40) toolbar
  row. Its `Navigation` and `PrimaryAction` items sit together from
  `TITLEBAR_TOOLBAR_START.expanded` (11), `SETTINGS.toolbar_gap` (13) apart,
  centred in the row less `TITLEBAR_EXPANDED_TOOLBAR_BOTTOM` (8) at its
  bottom, in a group 30 high with 37.5 slots (`TOOLGROUP.expanded_*`) whose
  glass shows 28 high: their top 4 under the title row, as SwiftUI's.
- **Preference:** a `TITLEBAR.thickness` (32) title row with the title
  centered on the window in `TITLEBAR.font`, over a
  `TITLEBAR_PREFERENCE_TOOLBAR_HEIGHT` (56) row that centers the `Principal`
  items; other placements do not show. The separator lies under it at rest and
  only close works, as in Finder's Settings and SwiftUI's `Settings` (measured
  2026-11-27). On macOS AppKit draws the title row: the window's empty
  `.preference` toolbar hides under a bottom titlebar accessory as high as the
  row, which holds the kit's row.
- **No title:** with `.shows_title(false)` the trailing items join the
  navigation items after the lights.
- **Beside a sidebar:** the title goes at the start of the detail, next to
  `left`, in `TOOLBAR_TITLE`. While the sidebar shows, the lights live in it and
  keep their place while it folds.
- A press on the bar moves the window; a double click does what
  `double_click_titlebar` says ([Traffic lights](#traffic-lights)).
- `.close_only(true)`: a transparent bar `TITLEBAR.thickness` (32 px) tall,
  with only close enabled. Utility and HUD windows switch to it by themselves
  ([8](08-windows.md#utility-windows)).
- Under a system title bar (`DecorationResponse::Server`) the bar takes no
  space and its toolbar items do not show; the kit warns once in the log. On
  macOS, `WindowStyle::HiddenTitleBar` asks for the bar
  ([8](08-windows.md#window-style)).

### Toolbar items

`.toolbar(content)` is SwiftUI's `.toolbar { }`: it takes a
`ToolbarItem::new(placement, view)` or a `ToolbarSpacer` (`bk::views::toolbar`,
in the prelude) and lays it into the zones above. Call it again for more items;
they keep the order of the calls. Adjacent items whose view is a bare
`IconButton` or `MenuButton` share one `ToolGroup`, one glass, as SwiftUI groups adjacent
toolbar items; a `ToolbarSpacer` or another view starts a new one.

```rust
Titlebar::new()
    .toolbar(ToolbarItem::new(ToolbarItemPlacement::Navigation, back_and_forward))
    .toolbar(ToolbarItem::new(ToolbarItemPlacement::Principal, Text::new(page)))
    .toolbar(ToolbarSpacer::flexible())
    .toolbar(ToolbarItem::new(ToolbarItemPlacement::PrimaryAction, new_button))
```

The recipe is [`toolbar_items.rs`](../../crates/bk/examples/toolbar_items.rs).

| `ToolbarItemPlacement` | Where it goes |
|---|---|
| `Navigation` | The left zone, after the sidebar toggle |
| `Principal`, `Status` | The title's place: the item replaces the title text and is centered on the window, as AppKit centers it |
| `PrimaryAction` | The right zone |
| `Automatic` | The right zone; with a flexible spacer later in the list, the left zone |

- `ToolbarSpacer::flexible()` ends the left side: the `Automatic` items before
  it go next to the `Navigation` items and the ones after it go to the right
  zone. `ToolbarSpacer::fixed()` ends the glass group where it falls and adds
  no width, as the spaces of Finder's default set: its capsules stay `item_gap`
  apart either way (Fushi's `docs/finder-window.md`, macOS 27.2).
- Items in a zone are `item_gap` (`SETTINGS.toolbar_item_gap`, 6, as NSToolbar spaces Finder's capsules) apart; the bar's ends keep `sidebar_padding_x` (7). A `.left` view comes first in
  the left zone and replaces the sidebar toggle.
- A bar with toolbar items is the unified one.
- `ToolbarItem::help(text)` (`NSToolbarItem.toolTip`) shows the item's tooltip, as Finder's
  toolbar shows one over every item; on Linux it is a `tool_tip` popup the compositor draws.
- Overflow, as Finder: `ToolbarItem::menu_form(rows, on_activate)` (AppKit's
  `menuFormRepresentation`) lets an item leave the unified bar. When the title
  would get narrower than `TITLEBAR_TITLE_MIN_WIDTH` (160, measured in Finder
  on macOS 27.2), those items leave from the right, one per layout pass, and a
  «»» `MenuButton` in a glass circle takes the place of the first one. Its menu
  lists their rows in toolbar order and sends the chosen id to the item's
  `on_activate`. An item comes back when it fits again. Items that share a
  glass leave it one at a time, as Finder's Share, Edit Tags and Action. `Navigation`
  items with a menu form leave last, as Finder's Back/Forward below 559 pt, and «»»
  stays with the trailing items; the title then takes their place. Items without a
  menu form and the `.left` view never leave. Once every item has left, the title
  shrinks below its minimum; it never takes negative room, so a window narrower than
  its items lets the trailing ones run past the bar's end, never over the sidebar or
  the lights. Finder never gets there: its window stops at the sidebar plus 316 pt
  (`fushi/docs/finder-behavior/animations.md`, "Minimum window size").
- Finder measures its title as a cell that fills the room between its neighbours'
  item frames, and an item frame reaches `TITLEBAR_ITEM_OUTSET` (3) past its capsule.
  The bar's title sits `sidebar_spacing` from each capsule, so the overflow and the
  collapsed forms compare the title plus twice `sidebar_spacing − TITLEBAR_ITEM_OUTSET`
  against Finder's numbers. Fushi's bar then gives up each item within about 10 pt
  of Finder's widths (`fushi/docs/finder-behavior/animations.md`).
- A secondary click on an item with an id adds AppKit's «Eliminar elemento» (Remove Item) above the bar's menu; it takes the item out of the user's arrangement, as the Customize sheet's drag off does.
- `Titlebar::title_icon(icon)` shows `icon` before the title, `SPACE_1` (4) apart, while the pointer is over the title, as AppKit shows a window's proxy icon on hover since macOS 11. `Titlebar::title_draggable(|| payload)` makes that icon drag the payload instead of moving the window, and `Titlebar::title_drop_destination(|paths| ..)` takes files dropped on the title, the icon showing while a drag is over it, as Finder's proxy icon.
- `Titlebar::title_menu` also opens below the title on a Command click (Control on Linux, as BK maps Command), as Finder's path menu.
- Collapsed forms, as Finder's View control: `ToolbarItem::collapsed(view)`
  (`NSToolbarItemGroup`'s collapsed representation) shows `view` instead of the
  item while the title would keep less than `TITLEBAR_TITLE_MIN_WIDTH` plus
  `TITLEBAR_TITLE_RESERVE` (92 = the «»» circle, its gaps and the search item, so
  Finder's segments become the pop-up at 1004 pt and items overflow only from
  799 pt). While a collapsed `ToolbarSearch` field is open the title also keeps
  the circle (38): Finder swaps at a field width of about 95 pt mid-morph. The
  swap is one frame both ways.
- The collapsed `ToolbarSearch` takes its room from the bar: it stays open,
  without a press, once the title keeps its minimum, the reserve and the circle
  beside a `TOOLBAR_SEARCH_MIN_WIDTH` field, and then takes
  `TOOLBAR_SEARCH_SHARE` of each further point up to `TOOLBAR_SEARCH_WIDTH`
  (Finder from 1170 pt). Opened from the circle it grows to
  `TOOLBAR_SEARCH_OPEN_WIDTH` and items overflow for it; when its growth
  collapsed a form it fills the room that form freed, so its neighbours hold
  still, as Finder's. The rule is fitted to Finder's measurements
  (`fushi/docs/finder-behavior/micro-animations.md` §1): it misses Finder's split
  above 1170 pt by up to 10 pt and its fill by 18. `titlebar.rs::fit_bar` decides
  all of it in one pass from the layout normalized to every item shown and
  expanded, so it cannot oscillate.
- macOS 27.2 (probe `toolbarplace`, 2026-11-22): `.navigation` items follow the
  sidebar toggle before the inline title, `.principal` and `.status` items sit
  in the center, and `.primaryAction` and `.automatic` items trail in the order
  declared. Apple's page for `primaryAction` says "leading edge" for macOS; the
  probe disagrees and the kit follows the probe. The same probe showed no effect
  of `ToolbarSpacer` in a plain `.toolbar { }`: a fixed one only parts the
  glass, a flexible one pushes.
- `.shared_background_visibility(Visibility::Hidden)`, SwiftUI's
  `sharedBackgroundVisibility(.hidden)`, draws one item without the toolbar's
  glass and apart from the group of its neighbours. Finder's Quick Look panel
  draws its whole bar this way: plain icons and a gray open capsule.

### Style

`Titlebar::style` takes a `TitlebarStyle`: heights, paddings, background,
title color, font and position, and the hairline. The fields are in
[Styles and themes](../../crates/bk/src/styles/titlebar.rs).

```rust
Titlebar::new().style(|s: TitlebarStyle| TitlebarStyle {
    title_font: HEADLINE,
    ..s
})
```

### Display modes and the context menu

`Titlebar::toolbar_id(id)` (SwiftUI's `toolbar(id:)`) lets the user change the
unified bar, as Finder's. A secondary click anywhere on it, the sidebar's strip
beside the lights included, opens Finder's menu (macOS 27.2): Icon and Text,
Icon Only and Text Only, a check on the current one, then Customize Toolbar….
In Icon and Text the sidebar starts lower by the taller bar, as Finder's. The choice is a `ToolbarDisplayMode` (AppKit's
`NSToolbar.DisplayMode`), kept in the app's storage under `id` across launches,
as AppKit's `autosavesConfiguration`.

| Mode | What each item shows |
|---|---|
| `IconOnly` (default) | Its view |
| `IconAndLabel` | Its view on its own capsule (items that share a glass part), with its label under it in 11 pt (`TOOLBAR_LABEL_SIZE`, `TOOLBAR_LABEL_GAP`); the bar is `TOOLBAR_ICON_AND_LABEL_HEIGHT` (66) tall |
| `LabelOnly` | Its menu form's title on a `TOOLBAR_PILL_HEIGHT` glass pill: an action row runs, a submenu opens under it, a disabled row draws disabled; the bar keeps its height |

The label is `ToolbarItem::label(text)` (AppKit's `label`), else the menu form's
title: Finder's Group reads «Grupo» under its icon and «Agrupar por» as text. A
`ToolbarSearch` draws its placeholder as its label and, closed, as its pill. The
bar fits the wider items as any others, so Finder's View segments become its
pop-up sooner with labels.

### Customize Toolbar

Customize Toolbar… in that menu, or `titlebar::run_customization_palette()`
(AppKit's `runCustomizationPalette(_:)`, for the app's View ▸ Customize
Toolbar…), opens Finder's palette under the bar: each item with a
`ToolbarItem::id(_)` (AppKit's `itemIdentifier`) is a cell with its label,
its picture at `TOOLBAR_PALETTE_IN_BAR_OPACITY` and its label at
`TOOLBAR_PALETTE_IN_BAR_LABEL_OPACITY` while it is in the bar, then Space and
Flexible Space. The cells follow
`Titlebar::toolbar_allowed_items(ids)` (AppKit's
`toolbarAllowedItemIdentifiers`) when the app gives it, the spaces named
`ToolbarSpacer::SPACE` and `FLEXIBLE_SPACE`, since Finder's palette order is
not its bar's. Below them the default set is drawn as a bar, spaces as boxes
with their label; then Show with the display mode, and OK,
`TOOLBAR_PALETTE_DONE_WIDTH` wide.

Each picture is the item's enabled view without glass: a button, group or
segmented control sits on Finder's near-black cell (`TOOLBAR_PALETTE_CELL_DARK`,
measured on Finder's palette in Dark; in Light the reduced-transparency white),
a segmented control shows no chosen segment, a `ToolbarSearch` shows its open
field with its placeholder, and a label wraps to two lines under the cell's
`TOOLBAR_PALETTE_CELL_WIDTH`, as Finder's «Obtener información». The cells
fill rows as Finder's: at least `TOOLBAR_PALETTE_CELL_GAP` apart,
`TOOLBAR_PALETTE_ITEMS_INSET` in from the edges, every row but the last spread
to the width; an app without one of Finder's items (Burn) breaks its rows
elsewhere, as Finder's would. The palette is Finder's width, `TOOLBAR_PALETTE_SHEET_WIDTH`
(1069), and as tall as its rows need (Finder's three rows make 500), centred
under the bar and past a narrower window's edges, on the popover material, which
blurs the window under it as Finder's sheet does, with `TOOLBAR_PALETTE_VEIL_DARK`
over it in Dark, since Finder's sheet reads lighter (47 over a window of 33).

| Drag | Effect |
|---|---|
| A cell onto the bar | The bar's entries part where it would land; the drop inserts it there |
| An entry along the bar | Moves it |
| An entry off the bar | Removes it |
| The default set onto the bar | Restores it |

The dragged item follows the pointer. Space and Flexible Space drag as any item,
any number of times, and show as boxes while the palette is open. Items without
an id keep their place, ahead of the arranged ones.
`ToolbarItem::shows_by_default(false)` (SwiftUI's `showsByDefault`) leaves an
item out of the default set, so it waits in the palette. The arrangement is
kept with the display mode under the toolbar id.

Finder's bar stays live under its palette, which a sheet would block, so the
palette is a popup without a grab (`Popups`, with `PopupSpec::sheet`; an
`xdg_popup` on Linux) placed under the bar: a drag that starts in it carries on
over the bar in the window's points. The window takes no other input meanwhile, closes the palette on Return
or Escape, and on macOS does not move from its bar.

## On macOS: window, full screen and top edge

A `HiddenTitleBar` window keeps AppKit's frame, so AppKit gives it what it
gives a SwiftUI window: the native lights, the wallpaper tint of the window
background, the inactive look and the full-screen strip. The kit draws only the
rows AppKit does not.

### Windowed

- **AppKit's bar under the kit's row.** Over content that does not scroll
  under it, a unified or compact bar lies on AppKit's own title bar and
  separator, as SwiftUI's toolbar does; over a scroll view the bar has no line
  at rest.
- **Expanded.** AppKit draws the 28 px title row and its separator; the kit
  draws only the toolbar row on AppKit's bar, so the bar is 68 px with
  AppKit's tint.
- **Beside a sidebar.** The detail's bar is the window material under white at
  `TITLEBAR_SYSTEM_VEIL` unless a scroll view of the detail reaches under it.
  In Light the veil adds nothing, as in SwiftUI. Under Reduce Transparency the
  bar takes no veil, and over a scroll view that reaches under it the kit draws
  the line of AppKit's pocket, as Finder's icon and column views; its list and
  gallery views show none. The kit draws the same line under Malaysia, over the
  compositor's solid scroll edge.
- **Inactive.** AppKit grays the lights and dims the tint; the title takes the
  inactive ink.

### Full screen

The bar stays pinned at the top, as SwiftUI's toolbar does. Without lights the
title and the first item start `TITLEBAR_FULLSCREEN_START` from the edge
(22 unified, 14 compact, 11 expanded). The expanded bar is 52 high: a 12 px
title row, the 40 px toolbar row and a separator. Beside a sidebar the
detail's bar takes the toolbar background, not the sidebar layout's veil.

### The top edge

With the pointer at the top edge, the menu bar comes down with AppKit's strip.
The kit's row rides in that strip with the native lights and the title, as
SwiftUI's. AppKit fills its full-screen bar with an opaque background that no
public setting clears, so the kit's own row cannot show through it:

- the title of a unified or compact bar rides on a layer of its own;
- in the expanded bar AppKit draws the title row, the toolbar row rides
  centered in AppKit's 36 px accessory, and the pinned separator hides, as
  SwiftUI's does.

### `OnHover`

`WindowToolbarFullScreenVisibility::OnHover` is AppKit's `.autoHideToolbar`.
In full screen there is no bar at rest: the content and the sidebar's rows
start at the top. At the top edge the row comes down with the menu bar, in the
same places as SwiftUI's, over the content, which does not move; the scroll
pocket then spans the window, so the row sits on blurred content, and over the
detail it lays the window color at 0.56 alpha with a hard edge, as SwiftUI's
(white reads 130/255 there on macOS 27.2). A press in the row leaves no stale
frame. Windowed it changes nothing.

## Traffic lights

Close, minimize and zoom, drawn as macOS 27 draws them: 14 pt discs with a
vertical gradient, a 0.5 pt ring, a halo around the lit ones in the light
appearances and a glyph while the pointer is over the group. The measurement is in
[macOS control metrics](../research/macos-control-metrics.md#traffic-lights-macos-27).
They are the most seen control of a window, so the kit draws them from that
measurement.
`Titlebar` and `Sidebar::traffic_lights(true)` place them with
`TrafficLights::for_window(focused, fixed)`, which wires them to
`WindowControls` and the user's settings. In a fixed-width window
(`WindowControls::fixed_width`) the green light is a plus and zooms to the full
height. With Option held, the close light closes every window of the app and the
minimize light minimizes them, as AppKit's lights do. Use it when a view covers
the title bar and needs its own lights. A `HiddenTitleBar` window shows AppKit's
own lights instead.

In a bar the kit draws (Linux, `Plain`) the lights sit `TITLEBAR.buttons.inset_compact` (12) from the left when
it is `TITLEBAR_CLIENT_HEIGHT` (40) tall and `TITLEBAR.buttons.inset` (9) when it
is `TITLEBAR.thickness` (32) tall, centred vertically, so 13 and 9 from the top.
`ctappearance::traffic::inset(bar_height)` is the one rule; the `Titlebar` and
the compositor both use it.

The kit stops at the compact style. macOS also has a 66 px toolbar title bar
whose lights sit 19 from the left and 19 from the top, not centred. No window of
the kit uses it, so it has no style, `Bar` value or token here; the
measurement stays in [macOS windows](../research/macos-windows.md).

For a standalone set, `TrafficLights` (`bk::traffic`):

```rust
use bk::traffic::TrafficLights;
use ctdesign::ButtonKind;

TrafficLights::new()
    .focused(true)
    .on_action(|kind: ButtonKind| { /* Close, Minimize or Maximize */ })
```

| Method | Default | Effect |
|---|---|---|
| `.focused(bool)` | `true` | Unfocused lights are gray until the pointer hovers them |
| `.zoom_supported(bool)` | `true` | Without zoom, the green light is gray, has no glyph and does nothing |
| `.fixed_width(bool)` | `false` | The zoom glyph is a plus, for fixed-width windows |
| `.close_only(bool)` | `false` | Only close is colored and clickable |
| `.fullscreen(bool)` | `false` | The full-screen state ([States](#states)); `for_window` reads it from `WindowControls` |
| `.input(TrafficInput)` | — | Draws a fixed state (focus, hover, press) and ignores the pointer, for previews |
| `.on_action(f)` | — | Receives the `ButtonKind` pressed |

Each light has the accessible role button and the name "Close", "Minimize" or
"Zoom". Hovering the group shows the glyphs.

`.style(..)` takes a `TrafficLightsStyle`: size, gap, ring width, halo, and the
`ButtonVisual` of each light in each state
([Styles and themes](../../crates/bk/src/styles/traffic_lights.rs)). The lights that
`TrafficLights::for_window` place take the theme and the containers:

```rust
Theme::tengen().style(|s: TrafficLightsStyle| TrafficLightsStyle {
    spacing: 12.0,
    ..s
})
```

### States

| State | Look |
|---|---|
| Focused window | The lit disc, no glyph |
| Pointer over any light | The three discs with their glyphs: × − and the full-screen arrows (a plus in a fixed-width window) |
| Pressed | The pressed light grows to 16 pt and brightens; the others keep the hover look |
| Full screen | Minimize is disabled (the unfocused gray, no glyph); zoom shows its exit glyph, two triangles that meet at the center. Entering or leaving full screen cross-fades the two zoom glyphs in `TRAFFIC_GLYPH_FADE_MS` (150 ms, `Animation::Ease`; none with Reduce Motion) |
| Unfocused window | Translucent gray discs without a halo, tinted by what is behind them; the pointer lights them with their glyphs |
| Disabled (zoom without zoom, or `close_only`) | The unfocused gray, no glyph, no press |

With `differentiate_without_color` the glyphs show without the pointer.

### A panel's own buttons

A window that hides its traffic lights
(`WindowOptions::standard_window_buttons_hidden`) can put
`WindowButton::close()` and `WindowButton::full_screen()` in its bar, as
Finder's Quick Look panel does. Each is a 14 pt gray disc,
`PANEL_WINDOW_BUTTON` (`#9c9c9c` in dark, `#343434` in light, measured on macOS 27.2), with the
traffic light's glyph cut out of it, and it closes the window or toggles its
full screen by itself.

### Color

The user decides the rest. The appearance key `traffic_lights` (`standard`,
`accent`, `wallpaper`) is in
[4](04-appearance-and-tokens.md#the-appearance-file). `standard` is the measured
look of each light in each appearance, light, dark and Increase Contrast, and it
is exact. `accent` and `wallpaper` give the lights a tone: close and minimize
the accent (or the wallpaper's dominant color) darkened by
`TRAFFIC_CLOSE_MINIMIZE_DARKEN`, zoom lightened by `TRAFFIC_ZOOM_LIGHTEN`.
`ctappearance::traffic::looks` then recolors the measured look of each light
with that tone: it keeps the alpha, the lightness and the saturation of every
stop relative to the light's base, takes the tone's hue, and keeps the glyph at
3:1 against its fill (WCAG 2.2, 1.4.11). The gray unfocused look does not change.
The old key `traffic_light_shape` is ignored and removed on the next write: the
lights are discs in macOS 27. The behavior keys live in
`~/.config/malaysia/window.domain`
([4](04-appearance-and-tokens.md#window-behavior)); the compositor's own
title bars use the same functions. What each value does here:

| `green_button` | Normal window | Fixed size |
|---|---|---|
| `focus` (default; `fullscreen` is an alias) | Full screen | Maximizes |
| `zoom` | Maximizes | Maximizes |
| `none` | Nothing; the light is gray and has no glyph | Nothing |

With `focus`, holding Option over the lights turns the green glyph into a plus and
the click zooms instead of entering full screen, as AppKit does.

| `double_click_titlebar` | Normal window | Fixed size |
|---|---|---|
| `zoom` (default), `fill` | Maximizes | Nothing |
| `minimize` | Minimizes | Minimizes |
| `none` | Nothing | Nothing |

A double click is two presses within `TITLEBAR_DOUBLE_CLICK.interval_ms`
(400 ms) and `slop` (4 px). `use_window_drag(fixed)` is the press handler
that moves the window or runs the double-click action; put it on your own
draggable areas.

## Linux and Malaysia

On Linux the kit draws the whole bar and its lights. The designs above keep
their layout; focus mode and the hidden bars follow Malaysia.

### Corner radius

The `Titlebar` tells the compositor which bar it draws with
`limitless_window_style_v1.set_bar`, and Malaysia rounds the window with that
bar's radius
([Malaysia ADR 0059](https://github.com/HBlanqueto/malaysia/blob/main/docs/decisions.md)).
The app does nothing:

| `Titlebar` | `Bar` | Height | Radius (`WINDOW_CORNER`) |
|---|---|---|---|
| Panel (`UtilityWindow`) | `Utility` | `TITLEBAR.thickness` (32) | `utility` (16) |
| `.close_only(true)` or HUD window | `Titlebar` | `TITLEBAR.thickness` (32) | `titlebar` (16) |
| `Unified` (with a sidebar or items) | `Unified` | `SETTINGS.toolbar_height` (52) | `unified` (16) |
| `UnifiedCompact` | `UnifiedCompact` | `TITLEBAR_CLIENT_HEIGHT` (40) | `unified_compact` (16) |
| `Expanded` | `Titlebar` | 68 | `titlebar` (16) |
| `Preference` | `Titlebar` | 88 | `titlebar` (16) |

`Bar` (`bk::platform`) comes from the Limitless protocol and has four
values, each an AppKit window kind: `Titlebar` (no toolbar), `UnifiedCompact`
(`NSWindow.ToolbarStyle.unifiedCompact`), `Unified` (`.unified`) and
`Utility` (a panel, radius 16). Every radius is 16, as macOS 27.2.1 gives every window kind; the silhouette to draw is `CORNER_WINDOW.fitted` (16.8, [Corners](04-appearance-and-tokens.md#corners)).

An app that draws its own
bar without `Titlebar` declares it with
`WindowControls::get().set_bar(Bar::Titlebar)`; otherwise Malaysia uses
`unified` for a client-decorated window. The user can force one radius for
every window with `corner_radius` in `window.domain`.

### Frame lines outside Malaysia

Recommendation: `FRAME_LINES` (`ctdesign::FrameLines`) are the window's frame lines, `FRAME_LINE_WIDTH` points wide. Malaysia draws them compositor-side from `FRAME_LINES_LIGHT` or `FRAME_LINES_DARK`; under a compositor without `limitless_window_style_v1` the kit draws them itself ([8](08-windows.md#window-style)). Both pick the `_inactive` pair by the window's focus.

Reason: macOS 27.2.1 draws a 1 px outer line outside the window and a 1 px inner line inside it, and both change with the window's state and with Increase Contrast. Measured at 1x over black and white backdrops (the outer alpha has ±0.03, the contrast set was taken with Reduce Transparency on too):

| Theme | State | `outer` | `inner` |
|---|---|---|---|
| Light | active, inactive | `#00000023`, `#00000021` | `#ffffff1a` |
| Dark | active, inactive | `#000000f1`, `#000000d8` | `#ffffff1a`, `#ffffff14` |
| Light, contrast | active, inactive | `#00000020`, `#0000001f` | `#ffffffb3` |
| Dark, contrast | active, inactive | `#00000020`, `#0000001f` | `#ffffff32`, `#ffffff2e` |

`DarkTint` copies Dark and keeps its `#ffffff24` inner line; its inactive and contrast values are not measured. Every standard toolbar design (32, 40, 52 and 68 px bars) has the same lines.

Risks: no code reads `FRAME_LINES_CONTRAST` yet, so Increase Contrast keeps the standard lines.

### Full screen and focus mode

The state comes from [`WindowStatus`](08-windows.md#window-state).

- **Maximized:** the bar stays as in a window; the edges stop resizing.
  Malaysia keeps the frame (corners and shadow).
- **Full screen on another compositor:** the bar stays; the traffic lights
  hide.
- **Malaysia focus mode**
  ([Malaysia ADRs 0051 and 0054](https://github.com/HBlanqueto/malaysia/blob/main/docs/decisions.md)):
  the kit asks for `set_overlay` through `limitless_focus_v1` version 2, so the
  window does not move and `titlebar_overlaid()` is true. As Finder's toolbar
  ([research](../research/fullscreen-titlebars.md), rows 3 and 4), the bar stays
  pinned at the top without lights. When the pointer nears the top, the
  compositor slides its bar down and the `Titlebar` slides down by
  `bar_height` with it, over the content, on an opaque band of
  `FullscreenBarStyle::tint`; the sidebar's lights fade in at the same height
  and its rows stay. Title and lights ride on layers of their own above the
  band. With `WindowToolbarFullScreenVisibility::OnHover` (AppKit's
  `.autoHideToolbar`) the bar leaves the layout instead, the content fills the
  window and the bar comes down from above it. Bar and band move with the spring
  of `FULLSCREEN_BAR.omega` and `damping`, which Malaysia's menu bar shares:
  nine tenths down in about 100 ms, as measured on macOS.

## What the app does

1. With `Titlebar`, `Sidebar` or `SettingsWindow`, nothing:
   every state above already works.
2. On Malaysia with `OnHover`, it leaves room for the bar in content that sits
   under the overlaid title bar:

   ```rust
   let top = try_consume_root_context::<WindowControls>()
       .map_or(0.0, |controls| controls.fullscreen_content_top());
   rect().padding(Gaps::new(top, 0.0, 0.0, 0.0)).child(content)
   ```

3. If a view covers the title bar (a video player that fills the window), it
   adds its own traffic lights, so the window can leave full screen:

   ```rust
   TrafficLights::for_window(WindowControls::get().status.read().activated, false)
   ```

4. For its own behavior (an immersive mode that hides panels), it reads the
   state:

   ```rust
   let immersive = WindowControls::get().status.read().fullscreen;
   rect().maybe_child((!immersive).then(tool_panel))
   ```

5. To offer maximize or full screen in a menu, it calls `toggle_maximize()`
   or `toggle_fullscreen()` from an action ([13. App](13-app.md)).

## Helpers

| Function | Returns |
|---|---|
| `titlebar::sidebar_bar_height()` | Height of the title bar row beside a sidebar |
| `titlebar::use_window_drag(fixed)` | The move and double-click handler of the title bar ([Traffic lights](#traffic-lights)) |

Next: [10. Sidebar and split view](10-sidebar.md).
