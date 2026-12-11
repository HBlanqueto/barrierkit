# 10. Sidebar and split view

**Goal:** build a window with a sidebar that selects what the detail shows, and
control how the sidebar resizes, hides and collapses.
**Scope:** from the sidebar content (`sidebar`) to the container that places it
beside the detail (`views::split`). The titlebar over the detail is in
[9](09-titlebars.md#titlebar); the views inside the detail are in
[11](11-views.md); a ready-made settings window with a sidebar is in
[12](12-patterns.md).
**Reader:** anyone who builds an app with side navigation.
**Input:** a window that draws its own titlebar: `run_window` or
`Application`, with `WindowStyle::HiddenTitleBar` on macOS
([2](02-first-app.md), [8](08-windows.md#window-style)). **Output:** a sidebar app whose
page follows the selected item.

## Steps

1. Keep the selected page in state:

   ```rust
   let page = use_state(|| 0);
   ```

2. Build one `SidebarItem` per page. `.tag(page, index)` selects the row while `page` holds
   `index`, and a press stores it:

   ```rust
   let item = |index: usize, title: &'static str, glyph: Symbol| {
       SidebarItem::new(title)
           .symbol(glyph)
           .tag(page, index)
   };
   ```

3. Put the items in a `Sidebar`, grouped in `SidebarSection`s if needed:

   ```rust
   let sidebar = Sidebar::new()
       .traffic_lights(true)
       .child(item(0, "Home", Symbol::House))
       .child(
           SidebarSection::new("Library")
               .child(item(1, "Recent", Symbol::Clock))
               .child(item(2, "Downloads", Symbol::ArrowDownCircle)),
       );
   ```

4. Build the detail: a `Titlebar` with `.with_sidebar(true)`, which adds the
   `SidebarToggle` button, then the page:

   ```rust
   let detail = rect()
       .expanded()
       .direction(Direction::Vertical)
       .child(Titlebar::new().with_sidebar(true).title("Home"))
       .child(VStack::new().expanded().child(Text::new("Home")));
   ```

5. Join both in a `SplitView` and return it from the window's closure:

   ```rust
   SplitView::new(sidebar, detail)
   ```

6. Optional: save the layout the user leaves and pass it back on the next
   launch with `.sidebar_width(..)` and `.sidebar_visible(..)`:

   ```rust
   SplitView::new(sidebar, detail)
       .on_layout(move |layout: SidebarLayout| saved.set(Some(layout)))
   ```

7. Optional: put a list between the sidebar and the detail
   ([Content column](#content-column)):

   ```rust
   SplitView::new(sidebar, detail).content(notes_list)
   ```

`Sidebar`, `SidebarItem` and `SidebarSection` come from `bk::sidebar`;
`SplitView`, `SidebarToggle` and `SidebarLayout` from `bk::views::split`; the
rest is in the prelude.

## Sidebar content

### `Sidebar`

The column of navigation rows. Its children scroll in a
[`ScrollView`](05-controls.md). Its accessibility role is navigation.

| Method | Default | Effect |
|---|---|---|
| `Sidebar::new()` | — | An empty sidebar |
| `.child(view)`, `.children(views)` | — | Adds rows: items, sections, an account or any view |
| `.traffic_lights(bool)` | `false` | Holds the window's traffic lights in the sidebar's top corner: AppKit's own in a `HiddenTitleBar` window, the kit's on Linux ([9](09-titlebars.md#window-designs)) |
| `.style(f)` | Tengen | A `SidebarStyle` ([Style](#style)) |
| `.key(key)` | none | Diff key, as on any Freya element |

The sidebar is flat and full height, as in macOS 27 ([Glass](#glass)):
it starts at the window's left edge and runs from the top to the bottom, with
no inset, rounded corner, rim or line. Only its color sets it apart from the
content: `#ededed` against `#ffffff` in light, `#262626` against `#1e1e1e` in
dark. The window's unified title bar (52 px, [9](09-titlebars.md)) runs over
the content only, and the traffic lights sit inside the sidebar at
`(SIDEBAR.traffic_x, SIDEBAR.traffic_y)` = (19, 19). The first row starts at
y = 52, under the bar.

| Part | Measure |
|---|---|
| Width | `SIDEBAR.width` (220, SwiftUI's) |
| Row | `SIDEBAR.item_height` (32); the selection is the width of the sidebar less `SIDEBAR.padding_x` (10) on each side |
| Label inset | From the selection's edge: `SIDEBAR.item_padding_x` (8) before a symbol, `SIDEBAR.item_text_padding_x` (6) before a label without one, so its text starts at x 16 as in SwiftUI |
| Section header | `SIDEBAR.section_height` (19), `SIDEBAR.section_margin_bottom` (13) between sections |
| Selection | `#0270f5` in light, `#007aff` in dark, with white text |
| Gray selection over the glass | A veil the glass shows through, as SwiftUI's: `SIDEBAR_GLASS_SELECTION_LIGHT` (black at 9.4 %, 4.7 % in an inactive window) and `SIDEBAR_GLASS_SELECTION_DARK` (white at 13.3 %, 6.3 %). Over a flat sidebar it stays opaque |

The strip above the first row moves the window when dragged. When the traffic
lights are in the sidebar, the first row starts below them.

#### Glass

With a compositor that offers `limitless_effects_v1`, as Malaysia does, the
sidebar is a glass panel. The kit leaves its rectangle transparent and
declares it as a `behind_window` visual effect of the `sidebar` material
([18](18-platform.md#wayland-protocols)); the compositor draws
the material and the rim under and over the rows. Only the compositor sees the wallpaper, so
only it can draw the material.
The app does nothing. The kit sends the panel again whenever the sidebar's area
changes. On macOS the panel is AppKit's own sidebar, the same glass as SwiftUI's
`NavigationSplitView` ([15](15-backdrops-and-media.md#on-macos)). On macOS 26
the glass lies above the window's content, so it tints its inner edge with the
detail beside it, and the kit draws the sidebar's rows in their own layer
above the glass.

A window with no sidebar, like Finder's Quick Look panel, makes the whole window
one material with `WindowGlass::new(content)`. It leaves the window transparent
and sends one panel with the window's corner: Malaysia draws the sidebar
material under it, and macOS a behind-window `NSVisualEffectView`. Without
compositor glass it paints `surfaces.window`.

Without such a compositor, over a [`Backdrop`](15-backdrops-and-media.md), with
the accent as window color, or on macOS with reduced transparency, the sidebar
paints its own solid fill, as described above. On Linux the kit keeps declaring
the panel with reduced transparency: Malaysia's compositor draws the material's
solid in its place, as it does for every effect (`COMPOSITOR_DRAWS_REDUCED`).

#### Style

`Sidebar::style`, `SidebarItem::style`, `SidebarSection::style`,
`SidebarAccount::style` and `SymbolTile::style` take a `SidebarStyle`,
`SidebarItemStyle`, `SidebarSectionStyle`, `SidebarAccountStyle` and
`SymbolTileStyle`. The fields are in
[`styles/sidebar.rs`](../../crates/bk/src/styles/sidebar.rs) and its siblings
`sidebar_item.rs`, `sidebar_section.rs`, `sidebar_account.rs` and
`symbol_tile.rs`.

```rust
Theme::tengen().style(|s: SidebarItemStyle| SidebarItemStyle {
    shape: Shape::Capsule,
    ..s
})
```

### `SidebarItem`

A row with an optional symbol and a one-line label.

| Method | Default | Effect |
|---|---|---|
| `SidebarItem::new(label)` | — | A row with that text; selected, it stays at the item weight, but a row with a symbol (SwiftUI's `Label`) turns `SIDEBAR.item_label_selected_weight` (600), as SwiftUI's |
| `.symbol(Symbol)` | none | A bare glyph before the label: the accent, the selected ink on the selected row, as a SwiftUI `Label` in a sidebar `List` |
| `.symbol_tile(Symbol, tint)` | none | A [`SymbolTile`](#symboltile) of color `tint` before the label, as System Settings draws it |
| `.tag(State<T>, value)` | not selected | Draws the row as selected while the `State` holds `value`; a press stores `value` in it (SwiftUI `List(selection:)` with `.tag`) |
| `.on_eject(\|_\| ..)` | none | Finder's eject button at the row's end (`Symbol::EjectFill` at `SIDEBAR.item_eject_glyph`, 12.1, a 9 pt ink as Finder's), as on a removable volume; a press runs the callback, not the row's. The label, like every row's, truncates with "…" before it |
| `.drop_destination(\|paths: Vec<PathBuf>\| ..)` | none | SwiftUI's `dropDestination`: files dropped on the row reach the callback when the drag ends. A drag held over it shows it selected and, after `DRAG.spring_delay_ms`, selects it, as Finder's spring-loaded sidebar. The row takes the drop, not the section around it |
| `.draggable(\|\| payload, \|end: DragEnd\| ..)` | none | SwiftUI's `.draggable`: the row drags out the payload as a reference, which no other app may take, and the callback hears how the drag ended ([`DragEnd`](05-controls.md#drag-source)), as Finder's sidebar removes a row dropped outside it |
| `.emphasized(bool)` | `true` | With `false`, the selection is gray instead of accent and a symbol keeps its tint. Inside a `Sidebar` it turns gray on its own until the sidebar is clicked or focused, and while the keyboard focus is outside it, as in AppKit |
| `.style(f)` | Tengen | A `SidebarItemStyle` ([Style](#style)) |
| `.key(key)` | none | Diff key |

**Events:** a press stores the tag. After it, the item closes the sidebar if it floats
over the content (see [Narrow windows](#narrow-windows)).

**Look:** `SIDEBAR.item_height` (32) high, radius `SIDEBAR.item_radius` (8),
text of `SIDEBAR.item_text_size` (13). The selected row has the accent
background and white text of the same weight; hover changes nothing, as on macOS. In an inactive
window the selection turns gray.

### `SidebarSection`

A titled group of rows. It mounts open; a press on its title collapses or
opens and closes it over `DURATION_OUTLINE_EXPAND_MS` (200 ms) on `ease_out_appkit`, as Finder's sidebar: the rows unroll and the chevron flips in the first frame, without turning. `SidebarSectionStyle::animation` changes it. A chevron appears on the title on hover
or with the keyboard focus.

| Method | Effect |
|---|---|
| `SidebarSection::new(title)` | A section with that title (11 pt, weight 600) |
| `.child(view)`, `.children(views)` | Adds rows |
| `.on_insert(\|(index, paths)\| ..)` | SwiftUI's `onInsert`: files dropped between the rows reach the callback with the index of the row they land before, and a `SIDEBAR_INSERTION_LINE` (2) accent line shows the place, as NSOutlineView's drop between rows. Within a quarter row of a gap the drop goes between; over a row's middle half the row's own `drop_destination` takes it |
| `.is_expanded(State<bool>)` | SwiftUI's `Section(isExpanded:)`: the section folds and opens with this state, so it can start folded, as Finder's Tags; without it the section starts open and keeps its own state |
| `.style(f)` | A `SidebarSectionStyle` ([Style](#style)) |
| `.key(key)` | Diff key |

### `SidebarAccount`

The account row at the top of the sidebar: an avatar with the initials, the
name in bold and a detail line below. `SETTINGS.account_height` (48) high. It
reports nothing; `.style(f)` takes a `SidebarAccountStyle` and `.key(key)`
sets its diff key.

```rust
SidebarAccount::new("JA", "Jane Appleseed", "Local account")
```

### `SymbolTile`

`SymbolTile::new(glyph, tint)` draws the square tile of a sidebar item:
`SIDEBAR.app_icon` (20) wide, radius `SIDEBAR.item_tile_radius` (4.5), a plate in the user's icon style with
the edge of [app icons](04-appearance-and-tokens.md#app-icons)
(`ctappearance::icon_plate::tile`). By default the plate is `tint` and the
glyph the light ink of `Resolved::on_accent`, which an inactive window keeps:
only the accent turns grey; with dark icons the plate is near black and the
glyph takes `tint`; clear and tinted tiles look like clear and tinted app
icons. `.rim(color)` adds a 1 px inner border and `.style(f)`
takes a `SymbolTileStyle`; both build the tile again, so they come right after
`new`. It is a rect: it takes Freya's layout and style methods. `SidebarItem` uses it, and so do the
search results of [`SettingsWindow`](12-patterns.md#settingswindow).

### `SidebarControl`

`sidebar_control() -> Option<SidebarControl>` gives any view inside a
`SplitView` a handle on its sidebar. Outside a `SplitView` it returns `None`.
`Titlebar` and `SidebarToggle` read it.

| Method | Returns or does |
|---|---|
| `.toggle()` | Shows the sidebar if it is hidden, hides it if it is shown |
| `.dismiss()` | Hides it only if it floats over the content |
| `.occupied()` | The width the docked sidebar takes now, animated; `0.0` while it floats |
| `.content()` | The width of the [content column](#content-column); `0.0` without one |
| `.settled()` | `true` when it is shown and fully open |

```rust
if let Some(control) = sidebar_control() {
    control.toggle();
}
```

## Split view

### `SplitView`

The container: the sidebar on the left, an optional content column, the detail
in the rest and an optional inspector on the right. It paints the window
background, so the app does not. It is `NavigationSplitView` with a sidebar, an
optional content column and a detail column.

| Method | Default | Effect |
|---|---|---|
| `SplitView::new(sidebar, detail)` | — | Both panes |
| `.content(view)` | none | A column between the sidebar and the detail: see [Content column](#content-column) |
| `.sidebar_width(f32)` | `SPLIT_VIEW.sidebar_width` (144, SwiftUI's on macOS 27.2) | Width on the first render, clamped to the range |
| `.sidebar_visible(bool)` | `true` | Visibility on the first render; a new value later shows or hides the sidebar |
| `.sidebar_range(min, max)` | `SPLIT_VIEW.sidebar_min` (140) and no maximum, as SwiftUI's | Width limits. A new range clamps the current width |
| `.resizable(bool)` | `true` | With `false` there is no grip: the width is fixed |
| `.narrow_sidebar(NarrowSidebar)` | `Push` | Where the sidebar opens in a narrow window: see [Narrow windows](#narrow-windows) |
| `.inspector(view, presented)` | none | See [Inspector](#inspector) |
| `.inspector_column_width(min, max, width)` | fixed | The inspector's divider drags its width: see [Inspector](#inspector) |
| `.background_extension(view)` | none | See [Background extension](#background-extension) |
| `.on_layout(callback)` | none | Reports [`SidebarLayout`](#sidebarlayout) |
| `.style(f)` | Tengen | A `SplitViewStyle`: inspector width, grip, background, scrim, inspector line and the animations ([`styles/split_view.rs`](../../crates/bk/src/styles/split_view.rs)) |
| `.key(key)` | none | Diff key |

`sidebar_width` is a starting value: after the first render the user owns the
width; read it back with `on_layout`. A changed `sidebar_visible` shows or
hides the sidebar with its animation, as SwiftUI's `columnVisibility` binding
(Finder's Hide Toolbar hides the sidebar with the toolbar).

### Resizing

The grip is a `SPLIT_VIEW.grip` (8 px) strip on the sidebar's right edge. It
exists only with `.resizable(true)` and while the sidebar is fully open.

1. On hover and while dragging only the cursor changes, to `col-resize`, as
   over an AppKit split view divider.
2. While dragging, the width follows the pointer 1:1 and stays in the range.
   Below half of the minimum the sidebar hides in that frame; above it, it
   shows again.
3. A double click on the grip sets the width to the minimum in one frame.
4. Tab focuses the grip; ← and → change the width by `SPLIT_VIEW.key_step`
   (10 px) in one frame. A focused grip shows an accent line of
   `SPLIT_VIEW.grip_line` (2 px), `grip_line_inset` (18 px) from the top and
   the bottom.
5. On release, `on_layout` receives the new width.

### Hiding: `SidebarToggle` and `TOGGLE_SIDEBAR`

`SidebarToggle` is a unit struct: an icon button with the `SidebarLeft` symbol,
on a `TOOLGROUP.height` (38) `ToolGroup` platter, that calls
`SidebarControl::toggle`. Its label is "Show or Hide Sidebar". It is disabled
outside a `SplitView`. Inside one, the unified `Titlebar` puts it in its left
zone by itself; `.left(view)` replaces it. It takes `IconButtonStyle`.

While the sidebar is docked the button leaves the bar and sits inside the
sidebar, at its right end, `SIDEBAR.toggle_inset` (7) from the edge, as in
SwiftUI's `NavigationSplitView`; the title then starts 20 from the edge. Its
place after the traffic lights is `TITLEBAR_TOOLBAR_START.unified` (16) after
them, `SIDEBAR.toggle_start_fullscreen` (12) in AppKit's full-screen strip. It
docks only once the sidebar's end leaves it `SIDEBAR.toggle_dock` (9) past that
place, so a sidebar narrower than 149 keeps it after the lights, as SwiftUI's.
When the sidebar hides, the button slides there and takes its width. Floating over the content in a
narrow window, the sidebar does not move it.

`TOGGLE_SIDEBAR` is the [`Action`](13-app.md) with the id `toggle-sidebar` and
the shortcut Ctrl+Alt+S. `SplitView` answers its shortcut itself; add the
action to the app's menu to show it there.

`SidebarControl::toggle` (the button, the shortcut, the menu) animates over
`DURATION_BASE` (250 ms) through `SplitViewStyle::animation`; inside
`with_animation(Animation::None, ..)` it is instant. The inspector always
animates.

### Narrow windows

`NarrowSidebar` decides what the sidebar does when the window is narrower
than `SPLIT_VIEW.collapse_below` (760 px):

| Variant | The sidebar |
|---|---|
| `Push` (default) | Stays docked and narrows the detail, as `NavigationSplitView` does on macOS, down to the minimum below |
| `Overlay` | Follows the steps below. It opens floating over the detail, above the `Palette::scrim` veil, without moving the detail. A click on the veil, Escape or a press on an item closes it |

1. When the window becomes narrow, the sidebar hides by itself.
2. The user opens it with `SidebarToggle` or Ctrl+Alt+S; it floats.
3. When the window grows past 760 px again, the sidebar comes back docked and
   visible, even if the user had closed it. This is the rule of
   [`AdwOverlaySplitView`](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1.4/class.OverlaySplitView.html)
   without `pin-sidebar`.

The window never gets narrower than the docked sidebar, `SPLIT_VIEW.detail_min`
(316, Finder's content minimum) and a presented inspector, nor than its scene's
`min_size`: `SplitView` raises the window's minimum width as panes show and hide,
and a pane shown in a window too narrow for it widens the window. Finder does the
same, and resizing it never collapses a pane (measured on macOS 27.2 through
Accessibility: 538 pt with the 222 pt sidebar, 778 with the 240 pt preview too, 316
with neither; its minimum height is 280). On macOS the kit's native panes are only
glass, so the kit sets the window's `contentMinSize`; on Linux it sets the
toplevel's minimum size and grows a floating window.

### `SidebarLayout`

`SidebarLayout { width: f32, visible: bool }`, what `on_layout` reports. It is
`Serialize` and `Deserialize`, so it can be saved as is. `SplitView` reports it
when the width or the visibility changes, never during a drag. A sidebar that
hid by itself in a narrow window counts as visible.

### Content column

`.content(view)` is the middle column of
`NavigationSplitView(sidebar:content:detail:)`. The recipe is
[`three_columns.rs`](../../crates/bk/examples/three_columns.rs). A three-column
app needs it, and SwiftUI's split view takes one.

- It starts `SPLIT_VIEW.content_width` (200) wide, as SwiftUI's, and has the
  sidebar's grip, keys and limits (`.sidebar_range`, `.resizable`). A 1 px separator, the inspector's, divides it from the
  detail.
- It does not hide: the sidebar toggle and a narrow window hide the sidebar
  only, as SwiftUI's `doubleColumn` does. Its width is not reported by
  `on_layout`.
- The `Titlebar` belongs to the detail and runs left over this column, as
  SwiftUI's toolbar: its title starts 20 after the sidebar's edge, over the
  column, and the toggle stays at the sidebar's edge. The column starts below
  the bar by itself, and a `List` in it scrolls under the bar, so the bar
  draws no veil or line there. At launch its first `List` or `Table` takes the
  keyboard focus, as AppKit gives the first responder to the first list
  outside the sidebar, so its selection is the accent.

### Inspector

`.inspector(view, presented)` adds a right pane `SPLIT_VIEW.inspector` (270)
wide, the width of
[`NSSplitViewItem(inspectorWithViewController:)`](https://developer.apple.com/documentation/appkit/nssplitviewitem/init(inspectorwithviewcontroller:)),
after a 1 px separator. Changing `presented` opens or closes it over
`DURATION_BASE`, like SwiftUI's `.inspector(isPresented:content:)`. On a view
with no sidebar, `.inspector(view, presented)` of `ViewModifiers` builds that
`SplitView` itself, with no sidebar toggle in the bar.

`.inspector_column_width(min, max, width)` is SwiftUI's
`inspectorColumnWidth(min:ideal:max:)` with the ideal in a `State<f32>` the app
keeps, so it can store it, as Finder stores its preview pane's width app-wide
(`PreviewPaneWidth`). A grip at the pane's leading edge drags it between `min`
and `max`; the arrow keys step it by `SPLIT_VIEW.key_step` (10). The pane
leaves the detail `SPLIT_VIEW.inspector_detail_min` (410) beside it: a narrower
window narrows the pane first, down to `min`, and a wider one gives it back,
as Finder's. Finder's preview pane takes 240 to 480 pt (read through its
divider's `AXValue` on macOS 27.2), and its drag stopped at 419 pt in a 1042 pt
window with a 213 pt sidebar. Not built: Finder's collapse of a pane dragged
below about half its minimum.

`.automatically_adjusts_safe_area_insets(true)` is AppKit's
`NSSplitViewItem.automaticallyAdjustsSafeAreaInsets`, on AppKit's own panes and
on Linux where the compositor serves glass: the detail lays out under the inspector and gets its width as the
`SafeAreaInsets.trailing` of its views. A vertical `ScrollView` keeps its bar
left of it, a sideways one ends its range and its bar there, a `Table` lays its
columns out in the clear width (wider ones run under the pane) and a
`CollectionView` its grid, while a group's row runs on under the pane and its
Show All stands clear of it, as Finder's. A bottom
`safe_area_bar` stops at it, as Finder's path and status bars. The pane draws
over the detail and takes the pointer over its rect, on a material that shows
what lies under it: blurred by `MATERIAL_INSPECTOR_BLUR` (9; the research's σ of 17 to 20 was fitted in a 2x capture's pixels, and 9 pt gives Finder's blurred document peak of 118 over 39), saturated by
`MATERIAL_INSPECTOR_SATURATION` (1.4) and seen through `MATERIAL_INSPECTOR_TINT`
(grey 42 at 0.64 in Dark), uniform and in the active and the inactive window, as
Finder's preview pane over the items under it
([content-under-pane.md](https://github.com/HBlanqueto/fushi/blob/main/docs/finder-behavior/content-under-pane.md)
§2). Light's tint mirrors the sidebar's and was not measured. On Linux the
compositor draws that material instead: the pane is a chrome of its own with
the effects protocol's `inspector` material (a square `regular` glass before
version 2, [15](15-backdrops-and-media.md)), so Malaysia blurs the detail under
it; a glass on the window's own surface would show what lies
behind the window.

As SwiftUI's, the inspector starts below the bar, and the bar runs over it to
the window's edge, so the trailing items sit above the inspector. A `Form` in
it keeps `SPLIT_VIEW.inspector_form_padding` (10) to the column, its cards are
`LIST_GROUP.inspector_card` (black at 0.03 in Light, white at 0.027 in Dark),
its titles take the sidebar's ink and its section headers are `SUBHEADLINE`
semibold in the secondary ink, `SPLIT_VIEW.inspector_header_gap` (6) above the
card, as over SwiftUI's inspector material. Over still detail content the bar's
veil and separator run over the inspector too: AppKit's inspector glass then
starts below the bar, so the bar covers the column in the same color as the
detail, and the divider starts below it. The inspector's own scrolling does not
count as content under the bar. A top `safe_area_bar` on the detail counts as
such a band too: its hard edge is Finder's toolbar, where the inspector's glass
and divider start at the bar's bottom, and the band and its line run over the
inspector in one color while content scrolls under the bar (measured
2026-11-30). Below, the divider runs unbroken to
the window's bottom, over any bar the inspector's view stands at its foot, as
Finder's passes its Quick Actions band.

Where the sidebar is AppKit's glass (macOS 26), the inspector is too: the
kit publishes the pane's rect, AppKit draws that split item's glass over the
content (the same `NSGlassEffectView` as SwiftUI's inspector), and the kit
draws the pane's view and its separator in a layer above the glass, as
SwiftUI's split view draws its divider. Elsewhere the pane is the window's
background.

### Background extension

`.background_extension(view)` paints `view` under the docked sidebar, as macOS
26 `.backgroundExtensionEffect()` does. The view is laid out as wide as the
detail and its first pixel column is stretched to the window edge; Apple
mirrors the view instead. It is not drawn while the sidebar floats.

Where the panes are AppKit's glass, the extension lies in the window's
content under them, so the glass shows it as SwiftUI's does; its last column
is also stretched under an open inspector.

Next: [11. Views](11-views.md).
