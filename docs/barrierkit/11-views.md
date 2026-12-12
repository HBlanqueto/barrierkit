# 11. Views

**Goal:** compose the content of a window from the kit's containers: layout
views, forms, tables, grids, trees, tabs, panes, alerts and navigation.
**Scope:** every module under `bk::views` except `split` (the sidebar
container, in [10](10-sidebar.md)) and `toolbar` (toolbar items, in
[9](09-titlebars.md#toolbar-items)), and `bk::layout`. Single
controls are in [5](05-controls.md), framed text editing in
[6](06-text-and-editing.md), complete windows in [12](12-patterns.md).
**Reader:** anyone who assembles full screens.
**Input:** a window ([2](02-first-app.md)) or the detail of a `SplitView`
([10](10-sidebar.md)). **Output:** a content view that shows data, reports
what the user picks.

## Steps

The task: a file list that shows an empty state, sorts, selects and asks
before deleting.

1. Keep the data, the order and the selection in state:

   ```rust
   let mut files = use_state(Vec::<Vec<String>>::new);
   let sort = use_state(|| None::<SortOrder>);
   let selected = use_state(Vec::<usize>::new);
   ```

2. With no data, show an empty state:

   ```rust
   if files.read().is_empty() {
       return ContentUnavailableView::new("No files", Symbol::Folder).into_element();
   }
   ```

3. Otherwise, build the view and bind the order and the selection. The view
   never changes the data: the app sorts `files` when `sort` changes.

   ```rust
   let table = Table::new("Files", vec!["Name", "Size"])
       .rows(files.read().clone())
       .sort_order(sort)
       .selection(selected);
   ```

4. Ask before a destructive action. Draw the `Alert` while a flag is set and
   clear the flag in both callbacks:

   ```rust
   let mut confirming = use_state(|| false);
   let alert = confirming.read().then(|| {
       Alert::new("Delete these files?", "You cannot undo this action.")
           .confirm("Delete", move |_| {
               files.write().clear();
               confirming.set(false);
           })
           .cancel("Cancel", move |_| confirming.set(false))
   });
   ```

5. Put the table and the alert in the view:

   ```rust
   rect().expanded().child(table).maybe_child(alert).into_element()
   ```

## Layout

`Spacer`, `Frame`, `Grid`, `ZStack`, `Layout` and `ViewThatFits` are in `bk::layout`, and the prelude exports them.
A `VStack` or an `HStack` is a column or a row; these say what a stack cannot.
They are the SwiftUI layout views app authors miss most; without them each app
builds them by hand with `rect()` and measured widths.

### `Spacer`

`Spacer::new()` takes the space that the other children of its `HStack` or
`VStack` leave, and two spacers share it equally. `.min_length(f32)` is the
least it takes (default `SPACE_2`, what SwiftUI gives `Spacer()` on macOS 27.2.1).
A stack that holds a `Spacer` fills its own axis unless it has a size, and its
other axis stays as its children make it. In a `rect()` of your own, a `Spacer`
grows along both axes and the `rect()` needs `.content(Content::flex())`.

```rust
HStack::new()
    .child(Button::new("Reset"))
    .child(Spacer::new())
    .child(Button::new("Save"))
```

### `Frame`

`view.frame()` wraps the view in a `Frame`: a `rect()` with Freya's size
methods (`width`, `height`, `min_width`, `max_width`). `.alignment(ContentAlignment)` places
the view inside it, `CENTER` by default. `ContentAlignment` is SwiftUI's
`Alignment` with its nine constants, from `TOP_LEADING` to `BOTTOM_TRAILING`;
`HorizontalAlignment` and `VerticalAlignment` are its two axes. `Leading` and
`Trailing` are left and right; they swap [right to left](#right-to-left).

```rust
// SwiftUI: Text("Name").frame(width: 100, alignment: .trailing)
Text::new("Name").frame().width(Size::px(100.0)).alignment(ContentAlignment::TRAILING)
```

`frame(maxWidth: .infinity)` is `.width(Size::fill())` in a column. In a row
`Size::fill()` overflows the siblings after it: give the frame
`.width(Size::flex(1.0))`. An `HStack` or `VStack` with a child sized
`Size::flex` shares its space as with a `Spacer`, with no `Content` to set.

### `LazyVGrid`

`LazyVGrid::new(GridItem::adaptive(minimum))` is SwiftUI's
`LazyVGrid(columns: [GridItem(.adaptive(minimum:))])`: as many columns as fit
at `minimum` wide, sharing the row's width evenly. `GridItem::spacing` is the
gap between columns and `LazyVGrid::spacing` the gap between rows (both
`SPACE_2`). It builds every cell, not only the visible ones.

```rust
// SwiftUI: LazyVGrid(columns: [GridItem(.adaptive(minimum: 120), spacing: 12)], spacing: 12)
LazyVGrid::new(GridItem::adaptive(120.0).spacing(12.0))
    .spacing(12.0)
    .children(photos.iter().map(|photo| photo.view().width(Size::fill())))
```

### `Grid` and `GridRow`

`Grid::new()` lines up the cells of its rows. A `GridRow` holds the cells of one
row (`.child`, `.children`) and `Grid::row` adds it. Each column is as wide as
its widest cell, each row as tall as its tallest, and a cell sits in its slot
by `ContentAlignment`, `CENTER` by default.

| Method | What it does |
|---|---|
| `Grid::alignment(ContentAlignment)` | Where each cell sits in its slot |
| `Grid::horizontal_spacing(f32)`, `Grid::vertical_spacing(f32)` | The gaps between columns and between rows; both default to `SPACE_2` |
| `GridRow::alignment(VerticalAlignment)` | Overrides the vertical alignment of that row |
| `Grid::child(view)` | A view outside a row: it spans every column, as in SwiftUI |
| `view.grid_cell_columns(n)` | The cell spans `n` columns; the width it needs beyond them is split equally among them |
| `view.grid_column_alignment(HorizontalAlignment)` | Aligns the whole column of that cell; a cell that spans columns ignores it |

The program is [`layout_grid.rs`](../../crates/bk/examples/layout_grid.rs). Three limits:

1. Cells are content-sized. A cell with `Size::fill()` or `Size::flex` takes the
   width the Grid has available, not its column's: give a separator a width.
2. Torin places a Grid by the size it had before the Grid arranged its cells.
   The width is exact; the height is the tallest column. A parent that centers
   or ends its children places the Grid off when the tallest cells of
   different rows are in different columns. Put the Grid in a parent aligned
   `Start`, or give it a `.height`.
3. There is no `gridCellAnchor`, no hidden row and no baseline alignment: torin
   cannot state a baseline.

### `ZStack`, `overlay` and `background_view`

`ZStack::new()` draws its children on top of one another, the last on top.
It is as large as its largest child, and `.alignment(ContentAlignment)` places
the others in it (`CENTER` by default). `view.overlay(alignment, content)` and
`view.background_view(alignment, content)` draw `content` over or behind the
view; the view alone sizes the result, so a badge larger than its icon does not
grow it. The recipe is [`layout_layers.rs`](../../crates/bk/examples/layout_layers.rs).

```rust
// SwiftUI: Image(systemName: "bell").overlay(alignment: .topTrailing) { badge }
Image::system(Symbol::Bell).overlay(ContentAlignment::TOP_TRAILING, badge)
```

Three limits ([Custom layout](#custom-layout)):

1. Torin sizes the parent from the first child (the view, for an overlay and a
   background). A `ZStack` whose first child is not the largest is sized right
   after the layout, but a parent that centers it was already placed by the
   first child: put the largest child first.
2. A child that fills (`Size::fill()`) fills what the container was offered,
   not the base view: give the container or the base a width, or use
   `background_style` for a plain fill.
3. A `ZStack` with its own `.width` keeps its children at the start of it.

### Custom layout

`Layout` is SwiftUI's protocol in one call: `place_subviews(proposal, sizes)`
gets the space offered and the size of each subview, and returns a `Placement`
with the size of the container and the origin of each subview in it.
`LayoutContainer::with_layout(layout).child(..)` is the view; `ZStack` is the
`ZStackLayout` one. The program is `layout_layers.rs`, with a flow layout.
Torin cannot give a child its sibling's size or a reverse direction, but it can
move a child after it measures, so a layout is a placement.

Torin measures each subview once, with the space the container has, so a
layout cannot ask a subview for another size (`sizeThatFits` with several
proposals), `layoutValue` or `spacing` preferences. The same parent limit as the
`ZStack` applies: the subview that `sizing_subview()` returns (the first by
default) sizes the container for its parent.

### `ViewThatFits`

`ViewThatFits::new(Axis::Horizontal)` takes candidates with
`.candidate(extent, view)` and shows the first whose `extent` is at most the
width (or height) offered; the last one shows when none fits. It fills the
axis it watches.

SwiftUI measures each candidate's ideal size. Torin cannot measure a view
before it chooses it, and a `Text` would wrap and always fit, so each
candidate states its extent. The first frame offers 0 and shows the last
candidate; the measured size replaces it right after.

### Right to left

`view.layout_direction(LayoutDirection::RightToLeft)` is SwiftUI's
`.environment(\.layoutDirection, .rightToLeft)`. `LayoutDirection` defaults to
`LeftToRight`; the kit does not read the locale. Torin has no reverse
direction, so the direction is a scope that kit views read and mirror. Under it:

| Mirrors | How |
|---|---|
| `HStack`, `Label`, `VStack`, `Frame`, `Text` | a row runs from the right; `Leading` and `Alignment::Start` in a column or a frame are the right edge; a `Text` with a width aligns right; one that hugs its text keeps its alignment |
| `Grid`, `ZStack`, `LayoutContainer` | the columns and the placed origins flip inside the container |
| `Form`, `Row` | the row runs from the right, the chevron points left, the field's text aligns left |
| the six control styles with a layout direction | `Switch`, `Checkbox`, `RadioGroup`, `Slider`, `LevelSlider`, `Stepper` read it, with their labels |

The recipe is [`right_to_left.rs`](../../crates/bk/examples/right_to_left.rs). Limits:

1. A view mirrors when it is built under the direction (inside a component
   below `.layout_direction`) or when it is already built in the view the
   modifier wraps. A raw `rect()` mirrors only in the second case, and a
   component of the kit that builds its own `rect()` (`List`, `Table`, the
   sidebar, the title bar) does not mirror yet.
2. Padding, margins and absolute positions are physical (Torin has `left` and
   `right`, not leading): swap them when you read the direction.
3. Text keeps Skia's left-to-right base direction: Freya never sets
   `ParagraphStyle::set_text_direction`, so Arabic or Hebrew runs reorder but
   the punctuation of a right-to-left sentence sits on the wrong side.
4. Symbols do not flip (`flipsForRightToLeftLayoutDirection` is absent) except
   the `Form` chevron.

## Forms

### `Form`

The settings layout: sections of rows inside rounded cards. It is SwiftUI's
`Form` with the grouped style, and like it, it scrolls: outside a `ScrollView`
it puts itself in one, so it takes the room it is given and the bar over it
treats it as content that scrolls under, with no fill or line at rest.

```rust
let zoom = use_state(|| true);
Form::new()
    .section(
        Section::titled("Windows")
            .row(Row::toggle("Zoom", zoom))
            .row(Row::value("Status", "Normal · 87 %"))
            .row(Row::navigation("Advanced", |_| {})),
    )
    .highlighted(Some("Status".into()))
```

| Method | Effect |
|---|---|
| `Form::new()` | An empty form |
| `.style(FormStyle::columns)` | SwiftUI's `.columns`: no cards or inset, the labels right-aligned in a column as wide as the widest one, the controls 9.5 after it (below) |
| `.section(Section)` | Adds a section |
| `.pinned(Section)` | In a `SettingsWindow` pane, keeps that section under the title bar while the rest scrolls |
| `.highlighted(Option<Cow<'static, str>>)` | Tints the row with that title with the accent at 12 % |

`sections` is a public field: [`SettingsWindow`](12-patterns.md#settingswindow)
reads it to build its search. The form is inset 20 on each side and its cards are at most 704 wide, centered, as in a SwiftUI grouped `Form`; its cards are
10 apart, and a row is its content plus 10 above and below, at least 36 high.
The control of a row stays at the trailing edge at any width, as in a SwiftUI
`Form`; `.stacked()` puts it under the title.

With `FormStyle::columns` a row is its title on the right edge of the label
column and its control or value after `LIST_GROUP.columns_gap` (9.5); rows are
`columns_spacing` (5) apart. The section titles, headers and footers are not
drawn; a row with an empty title and a `Checkbox` control is a checkbox that
starts at the control column.

```rust
Form::new().style(FormStyle::columns).section(
    Section::new()
        .row(Row::new("").control(Checkbox::new("Toggle", toggle)))
        .row(Row::new("Name").control(TextField::new(name, "Name"))),
)
```

### `Section`

| Method | Effect |
|---|---|
| `Section::new()` | A card without a title |
| `Section::titled(title)` | A card with a title above, `HEADLINE` at weight 500 (`LIST_GROUP.header_weight`) |
| `.row(Row)` | Adds a row; rows are separated by a line |
| `.header(view)` | A view in place of the title, such as a title with buttons. A section with only a header draws no card |
| `.illustration(view)` | A full-width view at the top of the card, above the rows |
| `.footer(text)` | A `CAPTION` note below the card |

`title` and `rows` are public fields.

### `Row`

| Constructor | The row shows |
|---|---|
| `Row::new(title)` | Only the title. Add `.control(view)` to put a control on the right |
| `Row::value(title, value)` | Read-only text on the right |
| `Row::navigation(title, on_press)` | A chevron; the whole row is a button |
| `Row::page(title, pane_id)` | A chevron; the row opens that page of a [`SettingsWindow`](12-patterns.md#pane) |
| `Row::destructive(title, on_press)` | The title in red; the whole row is a button |
| `Row::button(title, on_press)` | A bordered `Button` at the start of the row, as a SwiftUI `Button` in a `Form` |
| `Row::toggle(title, State<bool>)` | A mini [`Switch`](05-controls.md#switch-and-checkbox) (36 × 16, the size SwiftUI uses in a form) on the right, with the title as its label |

| Method | Effect |
|---|---|
| `.control(view)` | The control on the right, aligned with the first line of the title; a `TextField` fills the row after the title, with no border and its text ending at the right, as in a SwiftUI `Form`. The other controls take the look of a `Form` row as well: a `PopUpButton` has no bezel and ends in a 20 circle, a `SegmentedControl` sizes its segments to the widest title, a `Stepper` shows no value, a `DatePicker` is an outlined field with no arrows, a `Slider` is 55 % of the row, a `ProgressView` and a `CapacityIndicator` go under a `.stacked()` title with no gap, and a `Checkbox` takes the whole row at the start. A `Switch`, `Checkbox`, `RadioGroup`, `SegmentedControl` and `Slider` on a row draw the accent vibrantly: in the dark it is lifted by (18, -1, 0) |
| `.detail(text)` | An explanation under the title |
| `.symbol(symbol, tint)` | A [`SymbolTile`](10-sidebar.md#symboltile) before the title |
| `.icon(view)` | Any view before the title, such as a device picture; it replaces `.symbol` |
| `.hover_control(view)` | A control before the accessory that shows only while the pointer is over the row, like «Connect» in a Wi-Fi list |
| `.stacked()` | The control goes under the title at any width, as macOS does with radio groups and lists of checkboxes |
| `.keywords(&[..])` | Extra words for the `SettingsWindow` search |

Long titles and details wrap without clipping the control.

### Style

`Form::style` takes a `FormStyle`: the cards, the rows and their texts. The
fields are in [Styles and themes](../../crates/bk/src/styles/form.rs).

```rust
Form::new().section(section).style(|s| FormStyle { section_spacing: 32.0, ..s })
```

## Groups

### `GroupBox`

`GroupBox::new(Option<Cow<'static, str>>).child(view)`: a rounded box (radius
`GROUP_BOX.radius`, 12) with a faint fill and a hairline border, and the label
above it, `GROUP_BOX.label_height` (17) high. It groups related controls
without a form. `NSBox` puts a 12 high title row over its box and starts the
title 10.75 in: `.style(|s| GroupBoxStyle { label_height: 12.0, label_inset: 10.75, ..s })`.

### `DisclosureGroup`

`DisclosureGroup::new(label).expanded(bool).child(view)`: a header row with a
chevron that shows or hides its children, which SwiftUI does not indent
(`DisclosureGroupStyle::indent` is 0). `.expanded` is the starting state; after
that the user owns it, unless `.is_expanded(state)` hands the state to the caller, which can keep it, as Finder's Info
window keeps which sections are open. A press unrolls the children and turns the chevron 90 degrees over `DURATION_DISCLOSURE_MS` (248 ms) on `ease_default`, as SwiftUI; `DisclosureGroupStyle::animation` changes it ([animations](14-animations.md#what-animates-in-the-kit)).

### Style

`GroupBox::style` and `DisclosureGroup::style` take a
[`GroupBoxStyle`](../../crates/bk/src/styles/group_box.rs) and a
[`DisclosureGroupStyle`](../../crates/bk/src/styles/disclosure_group.rs).

## Tables

### `Table`

Rows of text, or of views, in columns with a header, like `NSTableView`.

| Method | Effect |
|---|---|
| `Table::new(label, columns)` | `label` names it for accessibility; `columns` are the header titles: literals, `tr!` results, `String`s or `Cow`s |
| `.rows(Vec<Vec<String>>)` | One `Vec` of cells per row |
| `.cell(column, \|row\| view)` | Draws `column` as a view in every row: [views in rows and cells](#views-in-rows-and-cells) |
| `.sort_order(State<Option<SortOrder>>)` | Shows the arrow on the sorted column; a click on a header writes the [`SortOrder`](#sortorder) the user asks for |
| `.selection(State<Vec<usize>>)` | The selected rows; a click writes them. Without it rows do not select |
| `.icons(Vec<Image>)` | One image per row, drawn before the title of the first column at the style's `icon_size`: an icon cell. An `icon_size` above `TABLE.icon_box` widens the cell, so the titles move past a large icon (Finder's 32-point list icons). A symbol takes the row's ink; a file's icon (`Image::data`) keeps its colors |
| `.tag_dots(dots)` | Each row's [`TagDots`](05-controls.md#adornments), by row, at the end of the first column, `TAG_DOTS.trailing_inset` (8) from its edge, as Finder's list view; the title truncates before them |
| `.column_width(column, width)` | The width `column` starts with, like `TableColumn.width(ideal:)`; the user may drag it. Columns without one share the rest |
| `.column_customization(State<Vec<usize>>)` | The hidden columns, kept by the app, like `Table(columnCustomization:)`: the header's secondary-click menu writes them and the app can set them (Finder's View Options «Mostrar columnas»). Without it the table keeps its own |
| `.disabled_customization(column)` | Keeps that column shown, in its place and out of the header's menu, like `.disabledCustomizationBehavior(.visibility)`, as Finder's Name |
| `.column_order(State<Vec<usize>>)` | The columns' left-to-right order, kept by the app, like `NSTableView.allowsColumnReordering`: a header dragged sideways past `DRAG.threshold` moves its column to where it is let go, never left of a leading fixed column, and that press does not sort; a column the order misses shows after the others |
| `.column_widths(State<Vec<Option<f32>>>)` | The columns' widths, kept by the app: a divider's drag sets one, and a double click on a divider fits its column to the widest cell and title, as AppKit's; `None` shares the room left |
| `.column_min_width(column, width)` | The narrowest a column without a width gets, like `TableColumn.width(min:)`: below the columns' sum the table keeps their widths and scrolls sideways, as Finder's list view keeps its Name column at 192 (measured 2026-11-30) |
| `.disclosure_rows(Vec<DisclosureTableRow>, \|row\| ..)` | A hierarchical table, as SwiftUI's `DisclosureTableRow` and Finder's list view: each row's `level` indents the first column by `TABLE.disclosure_indent` (15), and a row with `expanded: Some(..)` gets a chevron in a `TABLE.disclosure_width` (16) box; a press calls the closure with the row and whether Option was held, which opens or closes every folder inside too, as `NSOutlineView`; the app inserts or removes the children, which slide out from under the row, last child first, along Core Animation's ease-in-out over `TABLE.disclosure_open_ms` (240) and back along its ease-out over `TABLE.disclosure_close_ms` (200), as Finder's list view (measured 2026-11-27) |
| `.truncation_mode(column, TruncationMode::Middle)` | Shortens the text of `column` in the middle, as Finder's Name column; `Tail` is the default |
| `.editing(row, FieldEditor)`, `.rename_action(\|row\| ..)` | As in [`CollectionView`](#collectionview): the field replaces the first column's text, framed by a 1 pt ring |
| `.primary_action(\|rows: Vec<usize>\| ..)` | Runs on a double click of a row, with the selection, or that row alone without `.selection`, like `NSTableView.doubleAction` |
| `.on_selection_frame(\|frame\| ..)` | As in [`CollectionView`](#collectionview), for the last selected row's icon |
| `.context_menu(\|rows: Vec<usize>\| menu, on_activate)` | As in [`CollectionView`](#collectionview): a secondary click builds the menu for the selection, for the clicked row alone when it is not selected, or for no rows below the last one |
| `.prefers_default_focus(true)` | SwiftUI's `prefersDefaultFocus(_:in:)`: the table takes the focus when the window opens with nothing focused, as Finder's list view does inside a split view |
| `.draggable(\|rows\| payload)`, `.drop_destination(\|row\| accepts, \|(paths, row)\| ..)`, `.drag_preview(\|row\| png)` | As in [`CollectionView`](#collectionview), with rows: a pressed row drags the selection when it is selected, and the row under a drag draws selected and springs open. The drag shows each row's icon and its name on the active selection's capsule, the text `DRAG.row_label_inset` (6) in, as Finder's list view (measured on macOS 27.2) |
| `.scroll_bar(bool)` | `false` hides the scroll bar, like `hasVerticalScroller = false` |

1. A click on a header asks for a new order with
   [`next_sort`](#table-helpers). The app sorts its rows.
2. A click selects a row. Ctrl+click or Super+click adds or removes it;
   Shift+click selects the range from the last click
   ([`select`](#select)). ↑ and ↓ move the selection and Shift extends it;
   → opens and ← closes the selected disclosure row, as `NSOutlineView`;
   ⌘↓ runs `primary_action` on the selection, as Finder's Open; typed
   letters select a row by its first column, as in `CollectionView`. ⌥↑ and
   ⌥↓ select the first and the last row; Home, End, Page Up and Page Down
   scroll and leave the selection.
3. The right edge of each header drags to fix the column's width, with a
   minimum of `TABLE.min_column_width` (10, the default `minWidth` of
   `NSTableColumn`). The handle is `TABLE.resize_handle` (6) wide. Columns
   without a fixed width share the rest.
4. A run of selected rows is one block, rounded only at its ends, parted by
   the separator `TABLE.selection_separator_margin` (15, 7) in from its
   edges, as Finder's list view (measured 2026-11-30).
5. A secondary click on the header opens a menu with a checkbox per column to
   show or hide it. One column always stays.

The header draws a separator after each column and none before the first; a
later column's title starts 5 from its edge (`TABLE.header_padding_x` plus
`TABLE.header_column_shift`). The sorted title is white in dark and black 70%
in light, and the line under the header is two hairlines, the second fainter
in dark, as Finder's list view (measured on macOS 27.2, 2026-12-10).

Inside a [`safe_area_bar`](15-backdrops-and-media.md) the table keeps its header under the top bar and
its last row above the bottom bar (`use_safe_area_insets`), as Finder's list view.
There, over the window material, the header takes `TableStyle::header_background`,
the bar's band (`TITLEBAR_SYSTEM_VEIL`), as Finder's header under its toolbar;
under Reduce Transparency it stays clear.

The table keeps column widths and hidden columns itself and does not report
them. Rows are `TABLE.row_height` (24) high, striped, and only the visible
ones are built. A text cell that does not fit ends in an ellipsis, as
`NSTableCellView`'s default `byTruncatingTail`.

When the rows overflow, the table draws the scroll bar of
[`ScrollView`](05-controls.md#scrolling): the legacy one is a 17 wide strip
beside the rows and the header, starting under the header, so the rows and the
stripes keep 17 of their width free; the overlay one floats over them while
the table scrolls. The bar follows the user's setting like `ScrollView` does,
and `List` and `OutlineView` take it the same way.

The selected row is gray (`SelectedContentInactive`, the unemphasized
selection of `NSTableView`) until the table has focus, then it takes the
selection color with the label in `OnSelectedContent`. `OutlineView` and
`Browser` do the same.

### `List`

One column of rows, text or views, without a header, like SwiftUI's `List` with the
`.inset`, `.plain` and `.bordered` styles. It is a `Table` with a
different `TableStyle`.

| Method | Effect |
|---|---|
| `List::new(label, rows)` | `rows` are the strings of the rows; the default is the inset style |
| `.row(\|index\| view)` | Draws every row as a view: [views in rows and cells](#views-in-rows-and-cells). When the view is a `Label`, rows are 24.5 high and the separator starts at the title, and the symbol is the accent, as in SwiftUI |
| `.selection(State<Vec<usize>>)` | The selected rows; a click writes them. Without it rows do not select |
| `.style(\|_\| TableStyle::plain_list())` | `inset_list` (rows inset 10, rounded selection), `plain_list` (full width) or `bordered_list` (a hairline border) |
| `.style(TableStyle::striped)` | Alternating rows, like `.inset(alternatesRowBackgrounds: true)`; it drops the separators |
| `.scroll_bar(bool)` | `false` hides the scroll bar |
| `.section(title, rows)` | A header of `LIST_SECTION.header_height` (28) over `rows`, as with SwiftUI's `Section`; the sections scroll together, are `LIST_SECTION.gap` (20) apart, and `.selection` numbers the rows across them. Use it with `List::new(label, Vec::new())` |

Rows are separated by a hairline from the start of the text to the end of the
row. A selected row and its neighbors have none.

### Rows inserted, removed and moved

A `List` or `Table` whose rows change inside
[`with_animation`](14-animations.md#implicit-animation) animates the change, as
SwiftUI's `List` does; outside it the rows jump.

```rust
Button::new("Add").on_press(move |_| with_animation(Animation::Ease { duration_ms: DURATION_BASE }, || names.write().insert(0, "New".into())))
```

1. A row is its strings, as SwiftUI's `ForEach(.., id: \.self)`; equal rows
   count by order. A row whose strings change leaves and a new one comes.
2. An inserted row grows from 0 to its height and fades in; the rows below
   slide down. A removed row keeps the last look it was drawn with, fades out
   and collapses where it was. A moved row slides from where it was shown.
3. The motion is `TableStyle::animation`, CA default (0.25, 0.1, 0.25, 1) over
   `DURATION_LIST_ROW_MS` (248), whatever animation `with_animation` names:
   the measured SwiftUI list ignores it. A change midway starts from the rows
   shown. Reduced motion and `set_animation_speed` apply.
4. A removed row that was not on screen is not drawn while it collapses; a row
   that moves off screen leaves at once. The sections of a sectioned `List`
   change their height at once.

### Views in rows and cells

`List::row` and `Table::cell` draw a view where the table would draw the text,
like SwiftUI's `List { ForEach(..) { Row($0) } }` and `TableColumn { row in .. }`.
The program is [recipe 23](../../.claude/skills/barrierkit-app/recipes.md#23-views-in-list-rows-and-table-cells).

| Method | Effect |
|---|---|
| `List::row(\|index\| view)` | Draws every row of the list, sections included, as the view |
| `Table::cell(column, \|row\| view)` | Draws the cell of `column` in every row as the view |

1. The closure takes the row index and returns any view. The app keeps its data
   (an `Rc`, or a `Copy` struct of `State`s) and the closure reads the row from
   it. It is a closure, not a view, so the table runs it in the row's scope and
   only for the visible rows; a sectioned list runs it for every row.
2. The strings of `rows` give the row count. The string of a view cell stays its
   accessible name ([Common rules](05-controls.md#common-rules)). A column without `.cell`
   draws its string, so a table can mix text and views.
3. The view runs inside a text scope: `Text`, `Label` and a Freya `label()` take
   the font of the table and the ink of the row, which is `OnSelectedContent`
   while the row is selected and the table has focus; there a text set to
   `.foreground_style(ShapeStyle::Role(Role::SecondaryLabel))` takes that ink
   at `TABLE.selected_secondary_alpha` (0.75), as SwiftUI's `.secondary` on a
   selected row. A view of text draws the same pixels as the text it replaces.
4. In a sectioned list the index counts across the sections, as `.selection`
   does. Selection stays by index.
5. A `Table` keeps the height of the style, `TableStyle::row_height`, so set it
   for a taller row. A `List` measures its first row's view and gives every row
   that height plus a single line's padding, as SwiftUI does (24 for one line,
   40 for two, 56 for three on macOS 27.2). Rows of different heights are not
   available: Freya's `VirtualScrollView` needs one height before it builds the
   rows.
6. A press on a view reaches the row and selects it. A control stops it:

```rust
// ✗ a click on the switch also selects the row
.cell(1, |row| Switch::new("On", on[row]))
// ✓ the wrapper stops the press
.cell(1, |row| {
    rect()
        .on_press(|event: Event<PressEventData>| event.stop_propagation())
        .child(Switch::new("On", on[row]))
})
```

7. A closure never compares equal (Freya's `Callback`), so a table with a view
   redraws with its parent, as a [button with a label](05-controls.md#buttons)
   does. A `State` read inside the closure redraws that view alone.

Not measured: the height and the insets of a row that holds a view, and where
the separator starts under an avatar. The rows keep the values of text rows;
the [list row modifiers](#list-row-modifiers) choose only among those.

### `SortOrder`

`SortOrder { column: usize, ascending: bool }`: the column index and the
direction.

### List row modifiers

`List` and `Table` take `ListRowModifiers`, like SwiftUI's `listRow*`. Each method takes a closure of the row index, which in a sectioned `List` counts across the sections. The program is [`list_rows.rs`](../../crates/bk/examples/list_rows.rs). SwiftUI apps style their rows with these, so the kit takes the same names.

| Method | Effect |
|---|---|
| `.list_row_insets(\|row\| f32)` | Horizontal padding of the cells of that row instead of `TableStyle::padding_x` |
| `.list_row_separator(\|row\| Visibility)` | `Visible` or `Hidden` forces the line under the row; `Automatic` keeps the style's |
| `.list_row_background(\|row\| ShapeStyle)` | Fills the row; a selected row keeps its selection color |

### Table helpers

| Function | Returns |
|---|---|
| `next_sort(current, column)` | The same column flips its direction; another column starts ascending |
| `shown_columns(hidden, count)` | The indices in `0..count` not in `hidden` |
| `toggle_column(hidden, column, count)` | `hidden` with `column` shown again, or hidden if another column stays visible |

### Style

`Table::style` takes a `TableStyle`: the header, the stripes and the
selection. The fields are in
[Styles and themes](../../crates/bk/src/styles/table.rs).

The presets are the styles of `NSTableView` and `NSOutlineView`
([measurements](../research/macos-control-metrics.md#classic-tables-and-outlines)):

| Preset | `NSTableView.Style` | What changes |
|---|---|---|
| `TableStyle::tengen()` | `.inset`, `.automatic` | Rows inset 10, 5 below the header, rounded selection |
| `TableStyle::full_width()` | `.fullWidth` | Rows and stripes from edge to edge, square selection |
| `TableStyle::plain()` | `.plain` | `full_width` with 17 high rows, the cell 8 in and no extra inset in later columns |
| `TableStyle::source_list()` | `.sourceList` | No header, rows inset 10 and 32 high, accent icons |
| `.row_size(ControlSize)` | `rowSizeStyle` | `Small`, `Regular` and `Large` are small, medium and large: the font is 11, 13 and 15 and the icon 14, 16 and 18; only a source list changes its rows, to 24, 32 and 40 |

```rust
Table::new("Files", vec!["Name", "Kind"])
    .rows(rows)
    .icons(vec![Image::system(Symbol::Document); 3])
    .style(|_| TableStyle::full_width().row_size(ControlSize::Large))
```

## Collections

### `CollectionView`

A wrapping grid of icons with names, like `NSCollectionView` in Finder's icon
view. Tiles sit on Finder's grid at its default 64 pt icon, measured on macOS
26: `COLLECTION.tile` (112) apart both ways, `COLLECTION.inset` (10) from the
edges, with no gap between them. The view scrolls, as `NSCollectionView`
inside its `NSScrollView`, so it is not put in a `ScrollView`; the grid fills
at least the visible height, so a press below the last row reaches it. Only the
rows in view, and one more each way, mount their tiles, so a folder of
259,000 items costs what its visible rows cost; give its icons with
[`Image::deferred`](04-appearance-and-tokens.md#images-and-template-rendering) so
the others load none either. A group shown as one sideways row mounts all its
items while the row is in view.

```rust
CollectionView::new("Documents")
    .item(icon(), "Notes")
    .item(icon(), "Invoices")
    .selection(selection)
```

| Method | Effect |
|---|---|
| `CollectionView::new(label)` | An empty grid; `label` names it for accessibility |
| `.item(icon, name)` | A tile with a `COLLECTION.icon` (64) icon area and the name under it; with the style's `label_position: Edge::Trailing` the name sits right of the icon instead, left-aligned, `COLLECTION.trailing_label_gap` (12) past the icon's backing, at most `COLLECTION.trailing_label_width` (100) wide in two lines, centered on the icon, which stands `COLLECTION.trailing_icon_inset` (6) in from the tile's edge, as Finder's «Posición de la etiqueta: Derecha» (icon-view.md, measured on macOS 27.2); a rubber band and a drag follow that layout |
| `.tag_dots(dots)` | Each item's [`TagDots`](05-controls.md#adornments), by index, `TAG_DOTS.label_gap` (6) before its name and beside its first line, as Finder's icon view; the name wraps in the width left |
| `.item_info(Vec<Option<String>>)` | A line under each item's name, by index, in the style's `info_font` (`FOOTNOTE`) and `info` ink (the accent; the selection's ink while selected), as Finder's «Mostrar información»: a folder's item count, a file's size |
| `.selection(State<Vec<usize>>)` | The selected items; a click writes them. Without it items do not select |
| `.on_selection_frame(\|frame\| ..)` | Gets the last selected item's icon frame, in window points, each time it is laid out: when the selection reaches it, when it scrolls and when the window resizes. A popover then points at the icon, as Finder's Customize Folder does, after a keyboard selection too |
| `.primary_action(\|items: Vec<usize>\| ..)` | Runs on a double click of an item, with the selection, or that item alone without `.selection`; SwiftUI's `primaryAction`, without Return |
| `.section(title)` | SwiftUI's `Section` in a grid, as Finder's groups: the items added next start under a `COLLECTION.header_height` (32) header with the title `COLLECTION.header_inset` (18) in, in bold `TITLE_3` and the secondary label color; each section after the first has a hairline above. A section is one row that scrolls sideways, as Finder's groups; with more items than fit, its header ends in «Show All (N)» in `SUBHEADLINE` and the tertiary label color, which opens the section into rows and turns into «Show Less» (measured 2026-11-30). Arrow keys move through the sections' rows |
| `.editing(index, FieldEditor)` | Draws the [`FieldEditor`](#fieldeditor) in place of the item's name, in a field `COLLECTION.editor_inset` (3) larger than the text, as Finder's inline rename |
| `.rename_action(\|index\| ..)` | SwiftUI's `renameAction`: runs on Return with exactly one item selected and no name being edited |
| `.context_menu(\|items: Vec<usize>\| menu, on_activate)` | SwiftUI's `contextMenu(forSelectionType:menu:)`: a secondary click builds the menu for the selection, for the clicked item alone when it is not selected, or for no items on empty space; `on_activate` gets the chosen id |
| `.draggable(\|items: Vec<usize>\| payload)` | SwiftUI's `draggable(_:)`: a press on an item that moves past `DRAG.threshold` (8) starts a [system drag](05-controls.md#drag-source) of the [`DragPayload`](05-controls.md#drag-source) made from the selection, or from that item alone without `.selection` |
| `.drag_preview(\|index\| png)` | SwiftUI's `draggable(_:preview:)`: the image a drag shows for an item, PNG or SVG bytes, the one the view draws as its icon; without it, the system's icon for the file on macOS and none on Linux |
| `.drop_destination(\|index\| accepts, \|(paths, index)\| ..)` | SwiftUI's `dropDestination(for:action:)`: files dropped on the view reach the closure with the item under the pointer when `accepts` takes it, or `None` |
| `.free_positions(positions, \|positions\| ..)` | Finder's free arrangement (Sort By None): each item's tile at its position in grid cells, `(column, row)` as `f32`; see below |
| `.snaps_to_grid(true)` | In a free arrangement a moved item lands in the nearest free cell, as Finder's «Snap to Grid» |

1. A press on an icon or a name selects as in [`Table`](#table), on the way
   down. A plain press on an item already selected writes nothing. A press on
   the name of the only selected item runs `rename_action` once the
   double-click pause (`TITLEBAR_DOUBLE_CLICK.interval_ms`) passes with no
   other press or drag, as Finder's click-to-rename; `Table` does the same
   for a press on the first column's text of the only selected row. Both
   scroll under a drag that nears their top or bottom edge
   (`DRAG.autoscroll_edge`). A press on `Table`'s empty space, below the rows
   or beside a name, starts a rubber band that selects the rows it crosses
   (⌘ and ⇧ keep the selection), and it scrolls the same way; `CollectionView`'s
   band keeps scrolling every `DRAG.autoscroll_tick_ms` (16) while the pointer
   rests at the edge, as Finder's; a press on a
   row's icon or name drags it. Space springs the item under a file drag at
   once instead of after `DRAG.spring_delay_ms`.
2. A press on empty space clears the selection and starts a rubber band; the
   items whose icon or name it touches are selected, and a band that nears
   the top or bottom edge scrolls the view as a drag does. Shift, Ctrl or Super
   keep the selection the band started with.
3. The arrow keys move the selection through the grid and scroll it into
   view; Shift extends it. ⌘↓ runs `primary_action` on the selection, as
   Finder's Open. ⌥ with an arrow selects the first or the last item; Home,
   End, Page Up and Page Down scroll and leave the selection.
   Typed letters select the first name that starts with them, or the name
   that follows them alphabetically (`type_select`); a pause of
   `COLLECTION.type_select_ms` (1000) starts over. Tab and ⇧Tab select the
   next or previous name alphabetically, whatever the order shown
   (`tab_select`); `Table` does the same with its first column.
4. A name takes `COLLECTION.label_lines` (2) lines of `CALLOUT`, centered
   under the icon, as Finder lays it out (`name_lines`): the first line ends
   at the last space or after the last hyphen that fits (UAX #14 break
   opportunities), or inside a word wider than the tile, and the
   last line keeps its start and its end around an ellipsis, each half as
   wide.
5. The selected item's icon sits on a rounded backing `COLLECTION.icon_inset`
   (3) larger than the icon, and its name on a rounded backing
   `COLLECTION.label_inset_x` (4) wider than the text. The name's backing is
   the selection color while the view has focus in the active window, and
   gray otherwise, as `NSCollectionView` draws an emphasized selection.
6. Its `ScrollView` scrolls the grid under the bars of the `safe_area_bar`s
   around it; the grid fills the height they leave, and the arrow keys reveal an
   item clear of them.
7. The view takes the focus when the window opens with nothing focused, as
   AppKit gives the first responder to Finder's view.
8. A drag held over an item that `drop_destination` accepts draws it selected;
   after `DRAG.spring_delay_ms` (500, macOS's default
   `com.apple.springing.delay`) it runs `primary_action` on the item, as
   Finder's spring-loaded folders. Each dropped file comes as its own Freya
   event; the view gathers them and calls the closure once when the hover
   ends. The closure reads `platform::modifier_flags()` for the keys held.
   A drag within `DRAG.autoscroll_edge` (20) of the top or bottom of the
   visible grid scrolls it, faster nearer the edge: Finder scrolled with the
   pointer held 20 pt above its bottom edge and not at 23 (measured on macOS
   27.2). AppKit repeats the hover while the pointer rests; Linux sends it on
   motion only, so there a resting drag stops scrolling.
   The drag shows Finder's picture: each dragged item's icon and name where
   the view draws them, the name on the active selection's backing, at
   `DRAG.picture_opacity` (0.85; Finder's measured 0.85 to 0.87), at the grab
   offset, with a red count badge `DRAG.badge_size` (19) across, centered
   `DRAG.badge_x`, `DRAG.badge_y` (14, 20) from the pointer, for several
   items. The items stay in place while dragged; nothing lifts at the start
   or settles at the drop, and a refused drop slides back (AppKit's), as
   Finder's (measured on macOS 27.2).
9. With `.free_positions` the tiles stand where their positions put them, and
   may overlap; the topmost (the last) takes a click. An item without a
   position takes the next cell in reading order that no tile overlaps, as
   Finder places a new file; once any item has a position the closure gets
   the new one's, so a resize moves nothing. Dragging the view's own items onto
   space or onto themselves moves them by the pointer's offset, and the
   closure gets every item's position; the dragged items are no drop target
   and do not spring. ⌥ drops them as usual (Finder copies). With
   `.snaps_to_grid` each moved item, in reading order, takes the free cell
   nearest in points (Finder's rows are taller than its columns are wide).
   Arrows step to the nearest tile that way. Positions are in cells because
   Finder keeps them so: at 56 pt icons its tiles keep their cells, gaps
   included, at the new pitch (measured on macOS 27.2).
   `views::collection::clean_up(positions, cleaned, pitch)` is Finder's Clean
   Up: each cleaned item, in reading order, to its nearest free whole cell,
   the others staying put (all items for Clean Up, the selection for Clean Up
   Selection). A drop after the view scrolled under the drag counts the scroll.
   Sections are ignored. A move stops at the last column that fits: the view
   scrolls one way, where Finder's scrolls sideways too.

### `FieldEditor`

`FieldEditor::new(value, on_commit, on_cancel).selection(characters)`: the
name of an item while it is being edited, drawn by `.editing` of
`CollectionView`, `Table` and `Browser` as a focused [`TextView`](#textview).
Return runs `on_commit`, Escape runs `on_cancel`, and losing the focus (a
click elsewhere) runs `on_commit`, as Finder's rename field. The `selection`
characters start selected; without it, the whole name. The view ignores its
own keys while a name is edited. `.text_input_suggestions(names)` lists
`names` in a drop-down under the field, as macOS 27's Suggest File Names; a
choice puts the name in the field, which keeps the keyboard and stays open.

### `select`

`select(current, index, held: Modifiers) -> Vec<usize>` is the click rule of
`Table`, `CollectionView` and `OutlineView`:

| Held | Result |
|---|---|
| Nothing | Only `index` |
| Ctrl or Super (⌘ or ⌃ on macOS) | `current` with `index` added or removed |
| Shift | The range from the last item of `current` (the anchor, kept last) to `index` |

### Style

`CollectionView::style` takes a `CollectionViewStyle` for its tiles. The
fields are in [Styles and themes](../../crates/bk/src/styles/collection_view.rs).

## Trees

### `TreeNode`

`TreeNode::new(title).icon(Image).expanded(bool).expandable(bool).child(TreeNode)`: one node of
a tree. `.tag_dots(dots)` ends a `Browser` row with its [`TagDots`](05-controls.md#adornments), right before the chevron's box, which centers its glyph, or before a chevron's width on a file, as Finder's column view. `.expandable(true)` gives a node its chevron and its column before its
children are known, as `outlineView(_:isItemExpandable:)`. Its fields `title`, `icon`, `expanded`, `expandable` and `children` are public. A
node with `expanded(true)` starts open. A path is the list of child indices
from the root: `[0, 1]` is the second child of the first node.

### `OutlineView`

`OutlineView::new(label, nodes).selection(paths)`: the tree
as indented rows with disclosure chevrons, like SwiftUI's `OutlineGroup` in an
inset `List`. Rows are `DISCLOSURE.row_height` (24) high, inset 10 from the
view, and each level indents 13 inside the selection. The view keeps which
nodes are open. `.selection(State<Vec<Vec<usize>>>)` binds the selected paths;
without it the view keeps its own. Ctrl+click and Shift+click work over the visible rows as in
[`select`](#select). A hairline runs under each row from its title to the end
of the row, except in the last top-level node, next to a selected row and
under the last row. `.scroll_bar(bool)` hides the scroll bar.

`OutlineView` is the AppKit outline: a press on a chevron expands the row over `DURATION_OUTLINE_EXPAND_MS` (200 ms) on `ease_out_appkit`; a collapse and the chevron turn are instant, as `NSOutlineView`. `OutlineViewStyle::animation` changes the expansion. SwiftUI's `List(children:)` is a tree of `DisclosureGroup`s, which animates both ways.

`OutlineViewStyle::classic()` is `NSOutlineView` with the default cell views:
gray icons, no hairlines and the title 19 after the disclosure column;
`OutlineViewStyle::full_width()` is the same with square rows from edge to
edge, like `NSTableView.Style.fullWidth`.

### `Browser`

`Browser::new(label, nodes).selection(path)`: the tree as columns,
like Finder's column view (`NSBrowser`). Choosing a node with children, or
one marked `expandable`, opens the next column. Columns are
`DISCLOSURE.column_width` (200) wide and scroll sideways. A new path scrolls the
last column into view, and each column scrolls its chosen row into view, as
`NSBrowser` does. A column builds only its rows near the page in view, one page
each side, so a column of 259,000 nodes builds a few hundred rows. Each column ends in Finder's divider: a
`DISCLOSURE.column_divider` (11) rounded strip, `DISCLOSURE.column_divider_inset`
(3) in from the column's edge and from the bars, with a two-bar grip
`DISCLOSURE.column_grip_inset` (5) above its foot. Dragging it sets that column's
width, down to `DISCLOSURE.min_column_width` (100, `NSBrowser.minColumnWidth`
read on macOS 27.2). `.sizes_columns_to_fit(true)` gives each column its
longest name's width, row chrome included, within
`DISCLOSURE.fitted_column_width` (164 to 439 pt, the AX frames of Finder's
«Resize columns to fit filenames»); a dragged divider still wins. A double
click on a divider fits its column to that width, and with Option every
column; an Option drag resizes every column with the one dragged
([TidBITS](https://tidbits.com/2026/01/29/make-finder-window-columns-resize-to-fit-filenames/),
O'Reilly's *Mac OS X: The Missing Manual*). The colors are Finder's dark column view; Light mirrors
them and was not measured. Only the last chosen row takes the focus's accent;
the chosen folders before it stay grey, as in Finder.
`.selection(State<Vec<usize>>)` binds the chosen path; without it the view
keeps its own. `.on_selection_frame(|frame| ..)` gets the frame of the chosen
node's icon, in the last column with a selection, as in
[`CollectionView`](#collectionview).

A browser only shows the children of the nodes on the chosen path, so an app
that reads a disk fills only those and marks the other folders `expandable`
(`TreeNode::expandable`): Finder's column view reads a folder when its column
opens. `.preview(|paths| view)` adds a last column with the view when the path
ends on a node without children, or several rows are chosen, with every chosen
path, as Finder's preview column and its summary of several items. A row's
selection band sits `OutlineViewStyle::column_margin` in from its column, 13
from each divider strip by default, and titles that do not fit in it are
shortened in the middle, as in Finder's columns, and
`.editing(path, FieldEditor)` draws a field over the node's title.

`.multiple_selection(State<Vec<usize>>)` is `NSBrowser.allowsMultipleSelection`:
the state holds the rows chosen in the column of the path's last node, which is
the last of them. ⌘-click toggles a row and ⇧-click chooses the range from the
path's last node, both in that column only; a press elsewhere chooses one node.
⇧↑ and ⇧↓ add the next row and ⌘A takes the whole column. Several rows open no
further column, and the columns before them keep one chosen path.
`.draggable(|paths| ..)` drags the chosen nodes, every chosen row when several
are, and `.drop_destination(accepts, |(files, path)| ..)` takes dropped files
with the row they fell on when `accepts` takes it, else with the path of the
column they fell in, once the drag ends, as `CollectionView` and `Table`. A
folder row it accepts, held under the drag, is chosen after
`DRAG.spring_delay_ms` or at once on Space, so its column opens; a drag that
ends without a drop chooses the path and the rows it found again. A spring
never moves the columns under a pointer that stays still: while the drag
springs, they keep the widest width they had and a choice reveals only the new
column, and a drop waits until the pointer moves again over them.
`.rename_action(|path| ..)` is SwiftUI's `renameAction`: Return with one node
chosen, and a second press on the chosen node's name once the double-click
pause (`TITLEBAR_DOUBLE_CLICK`) passes with no other press, as Finder's
click-to-rename in column view.

`.primary_action(|path| ..)` runs on a node's double click or ⌘↓, as
`NSBrowser.doubleAction`. `.context_menu(|column, row| menu, on_activate)`
builds the menu of a secondary click from the path of the column's node and
the clicked row, as `NSBrowser.clickedColumn` and `clickedRow`, and chooses
that row first, as Finder does. A column's empty space gives no row and
chooses the column's node, for Finder's menu of that folder; the preview
column is its node's row. An empty menu opens nothing. The arrow keys move within a
column and between columns ([`column_step`](#tree-helpers)), ⌥↑/⌥↓ and Home/End
go to the column's first or last node, Tab/⇧Tab pick the next or previous node
by title ([`tab_step`](#tree-helpers)), typed letters
pick a node among its siblings, and `.prefers_default_focus(true)` takes the
focus when the window opens with nothing focused. When the path ends on a node
with children (or `expandable`) and no row of its column is chosen, these keys
and ⌘A act in that node's own column and its row stays grey, as Finder's column
view with nothing chosen in the open folder.

### Tree helpers

| Function | Returns |
|---|---|
| `visible_rows(nodes, expanded)` | `(path, depth)` for each row shown when the paths in `expanded` are open |
| `node_at(nodes, path)` | The node at `path`, or `None` |
| `open_paths(nodes)` | The paths of the nodes marked `expanded` |
| `column_step(nodes, path, key)` | The path an arrow key reaches in a `Browser`: ↑ and ↓ within the column, → to the first child, ← to the parent, Home and End to the column's ends; `None` where it cannot move |
| `tab_step(nodes, path, back)` | The path Tab (⇧Tab with `back`) reaches in a `Browser`: the next (previous) node of the column by title, whatever the order shown |

### Style

`OutlineView::style` and `Browser::style` take the same `OutlineViewStyle`,
so a theme draws both alike. The fields are in
[Styles and themes](../../crates/bk/src/styles/outline_view.rs).

```rust
Theme::tengen().style(|s: OutlineViewStyle| OutlineViewStyle { row_shape: Shape::Capsule, ..s })
```

## Tabs

### `TabView`

Pages chosen from a strip of tabs, like SwiftUI's `TabView` and `NSTabView`:
a segmented strip centered on the top edge of a box that holds the page. Each
tab is as wide as its title plus 28.4 (31 in AppKit, whose titles are
narrower), the chosen one is a raised tab, and the strip is opaque.

```rust
TabView::new("Preferences")
    .tab(Symbol::MagnifyingGlass, "Search", search_page)
    .tab(Symbol::SpeakerWave, "Sound", sound_page)
    .selection(tab)
```

| Method | Effect |
|---|---|
| `TabView::new(label)` | An empty tab view; `label` names the strip for accessibility |
| `.tab(Symbol, title, content)` | Adds a tab and its page; the icon only shows in `TabType::Toolbar` |
| `.selection(State<usize>)` | The selected tab; a click on a tab writes it. Without it the view keeps its own |
| `.size(ControlSize)` | Small and mini strips (20 and 16 high), like `controlSize` |

The view switches pages by itself; `.selection` is for the app to remember or choose the tab.
It fills the space it is given.

### Style

`TabView::style` takes a `TabViewStyle`: the strip and its tabs. Its
`tab_type` says where the tabs are, like `NSTabView.tabViewType`:

| `TabType` | `NSTabView.TabType` | Look |
|---|---|---|
| `Automatic` | SwiftUI's `TabView` in a window (macOS 26 and later) | The titles as a glass segmented control centered on the window's bar, the title hidden, the page below: `TabViewStyle::automatic()`; the window is `HiddenTitleBar` |
| `Top` | `.topTabsBezelBorder` | The strip straddles the top edge of the bezel box (default) |
| `Bottom` | `.bottomTabsBezelBorder` | The strip straddles the bottom edge |
| `Toolbar` | `NSTabViewController` `.toolbar` | Icon over title in the window's `Preference` bar, as in a settings window: `TabViewStyle::toolbar()`; the window is `HiddenTitleBar` |
| `NoTabsBezelBorder` | `.noTabsBezelBorder` | The box without a strip |
| `NoTabsLineBorder` | `.noTabsLineBorder` | A square 1 line, no fill |
| `NoTabsNoBorder` | `.noTabsNoBorder` | The page alone |

On a `Top` or `Bottom` strip the pill of the chosen tab slides to the new tab on
`TabViewStyle::animation`, a spring of `SPRING_SHEET_MS`; the page changes with
no animation. The left and right strips of `NSTabView` are not drawn. The tab view that SwiftUI hosts draws the same
box and strip. The fields are in
[Styles and themes](../../crates/bk/src/styles/tab_view.rs); the numbers are in
[the measurements](../research/macos-control-metrics.md#tab-views).

```rust
TabView::new("Settings").style(|_| TabViewStyle::toolbar())
```

A `Toolbar` tab view takes its page's size, its bar included. In a `Settings`
scene with `.window_resizability(WindowResizability::ContentSize)` the window
takes each page's width and height, its top edge fixed and the change animated
on macOS, as a classic preferences window does
([recipe 25](../../.claude/skills/barrierkit-app/recipes.md#25-several-windows)).
Its tabs are 55 wide at least, their title plus 11 otherwise, 1 apart. The
chosen tab stands on Liquid Glass 48 high from the row's top with
`TOOLBAR_TABS.tab_radius` (AppKit's on macOS, the compositor's on Linux,
[15](15-backdrops-and-media.md#on-macos)), its icon and title in the accent.
The other tabs show nothing under the pointer or a press, and the glass jumps
to a new tab with no animation, as Finder's and SwiftUI's.

## Split panes

### `SplitPanes`

Panes in a row or a column with dividers the user drags, like `NSSplitView`. A
pane can be another `SplitPanes`.

```rust
SplitPanes::new("Panes", Direction::Horizontal)
    .pane(list)
    .pane(preview)
    .ratios(ratios.read().clone())
    .on_ratios(move |next: Vec<f32>| ratios.set(next))
```

| Method | Default | Effect |
|---|---|---|
| `SplitPanes::new(label, Direction)` | — | `Horizontal` places panes side by side, `Vertical` stacks them |
| `.pane(view)` | — | Adds a pane |
| `.ratios(Vec<f32>)` | equal | The share of each pane. A list of the wrong length means equal shares |
| `.on_ratios(callback)` | none | Receives the new shares on every pointer move of a drag |
| `.style(f)` | Tengen | A `SplitPanesStyle`: divider width and paint ([Styles and themes](../../crates/bk/src/styles/split_panes.rs)) |

The ratios are controlled: store what `on_ratios` reports and pass it back, or
the divider does not move. A drag changes only the two panes beside the
divider, and neither goes below `SPLIT_PANES.pane_min` (60 px). Dividers are
`SPLIT_PANES.divider` (1 px) thick, the thin divider of `NSSplitView` and the
one of `HSplitView` and `VSplitView`; the pointer grabs them over
`SPLIT_PANES.grab` (5 px). A divider takes the accent while the pointer is over
it or drags it, and a double click gives the two panes beside it equal shares,
through `on_ratios`.

## Text view

### `TextView`

Multi-line editable text without a frame or scrolling, like an `NSTextView`
inside a custom view. For a framed field with find and spelling, see
[6](06-text-and-editing.md).

```rust
TextView::new(text, MONO.family, 13.0, 16.0, color(Palette::current().label))
    .auto_focus(true)
    .on_key(|press: KeyPress| press.key == Key::Named(NamedKey::Tab))
```

| Method | Default | Effect |
|---|---|---|
| `TextView::new(value, family, size, line_height, ink)` | — | `value: State<String>` holds the text; `ink` is a `Color` |
| `.cursor(Color)` | `ink` | Caret color |
| `.width(Size)`, `.height(Size)` | fill, auto | Size |
| `.auto_focus(bool)` | `false` | Takes the focus when mounted |
| `.on_focus_change(callback)` | none | Receives `true` on focus and `false` on blur |
| `.on_key(callback)` | none | Sees each key first; returning `true` consumes it |
| `.selection(Range<usize>)` | none | The characters selected when the view appears, as `NSTextView.selectedRange` |

1. Enter breaks the line.
2. Escape and a click outside release the focus.
3. Ctrl or Super with a letter types nothing, except the editing keys A, C,
   X, V, Z and Y.

### `KeyPress`

What `on_key` receives: `key`, `modifiers` and `cursor_utf16`, the caret
position in UTF-16 units.

### Style

`TextView::style` takes a `TextViewStyle`: the paint of the text and the
caret. `ink` and `.cursor(color)` override it before `.style`
([Styles and themes](../../crates/bk/src/styles/text_view.rs)).

## Feedback

Module `views::feedback`. `ContentUnavailableView` is a rect: it takes Freya's
layout and style methods. `Sheet` is a component and takes none
([modifiers on controls](05-controls.md#modifiers-on-controls)).

### `ContentUnavailableView`

`ContentUnavailableView::new(title, symbol)` draws a large faint symbol over a
line of text, for a view with nothing to show, like SwiftUI's
`ContentUnavailableView`. It fills the space it is given and centers its
content, as SwiftUI's does; an app adds no `center()` of its own.

| Call | Adds |
|---|---|
| `ContentUnavailableView::search(query)` | SwiftUI's `.search(text:)`: a magnifying glass, “No Results for …” and a hint, in the app's language |
| `.description(text)` | A second line under the title |
| `.actions(element)` | A row under the description, such as a `Button` |

Each of them and `.style` rebuild the view, so Freya's layout and style methods
come after them. Sizes, gaps and fonts are the `CONTENT_UNAVAILABLE_*` tokens
([4](04-appearance-and-tokens.md)), the frames SwiftUI reports
([coverage](../research/swiftui-appkit-coverage.md)).

### `Sheet`

`Sheet::new(content)` covers the window with the `Palette::scrim` veil (a gray
at 60%, as the window server veils a window under a sheet) and
shows `content` in a dialog centered in the window. The dialog is filled with
the window background (`DIALOG_SOLID_LIGHT` or `DIALOG_SOLID_DARK` with Increase Contrast, and a lighter veil in light) and has radius 16.8
(`CORNER_SHEET.fitted`, the silhouette of a sheet; an `Alert` takes `CORNER_ALERT.fitted`, 26) with a continuous corner, 20 of padding and the window shadow (`SHADOW`, or
`SHADOW_DARK` in dark), so it floats like a window of its own. Draw it while it should show;
remove it to close it.

In a window, the sheet is a window of its own, like an AppKit sheet: a child
toplevel marked modal with `xdg-dialog-v1`, sized to its content (it starts at
`DIALOG_SHEET_WIDTH` × `DIALOG_SHEET_HEIGHT`). The compositor keeps it centered
on the window that opened it and moves it with that window. It is not a
panel: it takes the keyboard, so the window behind deactivates and dims under
the veil. On macOS it is an AppKit sheet (`beginSheet`): AppKit places it and
veils the window, so the kit draws no veil. Under Malaysia
(`limitless_effects_v1`) the sheet window leaves its fill out and sends one
`behind_window` panel of the `sheet` material with its corner, through the
sidebar's path (`GlassPanels::sheet`); the compositor draws the material, and
its solid with Reduce Transparency. Without a window, in a panel
(tests, shell layers), or on Linux where the kit frames the window (no
`limitless_window_style_v1`), it draws inside the surface over the veil: a
window of its own would have no shadow there, as no compositor draws one. The
veil then takes the window's corner (`CORNER_WINDOW.fitted`).

While a sheet or an [`Alert`](#alert) shows, the window that opened it is modal
as in AppKit: its content takes no clicks, minimize and zoom still work, and the
close light is disabled. The sheet ignores a close request from the compositor:
only removing it closes it.

`.sheet(is_presented, || content)` on a container is SwiftUI's `sheet(isPresented:content:)`: the
sheet shows while the `State<bool>` is `true`, and the app closes it by writing `false`
(from a button of the sheet, as there is no other way to close one). It has no `onDismiss`
and no `item:` form: nothing closes a sheet but the app. A sheet and its window do not
animate in the kit; the compositor or AppKit draws them.

`.alert(is_presented, || Alert::new(..))` is `alert(_:isPresented:actions:message:)`: the alert
shows while the `State<bool>` is `true`, and every button, Enter and Escape write `false` after
their callback, as SwiftUI dismisses an alert from its actions. `.popover(is_presented, size,
content)` is `popover(isPresented:content:)`: it opens a [`Popover`](07-menus-and-popovers.md#popover)
that points at the view it sits on, writes `false` when the user dismisses it (a click outside) and
closes it when the app writes `false`. `size` is the card's, as in `Popover::new`; the closure runs
each time the popover opens, and nothing opens until the view has a size. `.popover` uses a hook:
call it unconditionally. Neither has `onDismiss`, `item:`, `attachmentAnchor` or `arrowEdge`.
Both take a `State<bool>`, as `sheet` does, because the kit has no `Binding`.
The recipe is [`presentations.rs`](../../crates/bk/examples/presentations.rs).

### `Alert`

A [`Sheet`](#sheet) with a title, a message and two buttons, like `NSAlert`. With three or more buttons they stack, like `NSAlert` and SwiftUI's `.confirmationDialog`, which has no layout of its own; two stack too when a title does not fit half the row, as `NSAlert` stacks Finder's «Eliminar y personalizar».

```rust
Alert::new("Forget this network?", "You will have to type the password again.")
    .confirm("Forget", move |_| forget())
    .cancel("Cancel", move |_| close())
    .suppression(dont_ask_again)
```

| Method | Default | Effect |
|---|---|---|
| `Alert::new(title, message)` | — | Title in `HEADLINE`, message below; both wrap, and an empty message takes no room, as `NSAlert`'s message and informative text |
| `.confirm(label, callback)` | "OK", nothing | The primary button, on the right; Enter presses it |
| `.cancel(label, callback)` | "Cancel", nothing | The other button; Escape presses it |
| `.single_button()` | off | Only the confirm button, across the alert's width, as an `NSAlert` given one button (Finder's "The name is already taken"); Escape still dismisses the alert |
| `.suppression(State<bool>)` | none | Adds the "Do not show this message again" checkbox bound to the state, like `NSAlert`'s `showsSuppressionButton` |
| `.destructive()` | off | The primary button takes `ButtonStyle::destructive`, like `NSAlert.hasDestructiveAction` |
| `.icon(view)` | none | A `DIALOG_ALERT_ICON` (64) square above the title, the application icon in `NSAlert`; the title starts `DIALOG_ALERT_ICON_GAP` (16) under it |
| `.critical()` | off | With `.icon`, like `NSAlert.Style.critical`: a caution triangle fills the square and the icon shrinks to `DIALOG_ALERT_BADGE` (32) in its bottom right corner. `NSAlert.Style.warning` and `.informational` look like no style, so they have no method |
| `.shows_help(callback)` | none | A help button, 28 round, 12 from the top and the right, like `NSAlert.showsHelp` |
| `.accessory_view(view)` | none | A view under the message, 16 from it and from what follows, like `NSAlert.accessoryView`; it fills the alert's width less 16 on each side |
| `.add_button(label, callback)` | none | An extra button between the confirm and the cancel buttons; with one the buttons stack, 6 apart, confirm first and cancel last |

The alert grows with its texts, as `NSAlert` does: `DIALOG_ALERT_WIDTH` (260)
with short ones, up to `DIALOG_ALERT_MAX_WIDTH` (304, Finder's rename alerts),
and they wrap beyond. It splits its two large buttons evenly, 16 from the sides
and the bottom (`DIALOG_ALERT_PADDING`), while the texts keep the sheet's 20 and `DIALOG_ALERT_TEXT_INSET` (2) more on each side, AppKit's text field padding;
the buttons stack when a title does not fit half the row. Title and message are one color and 16 a line, 10
apart (`DIALOG_ALERT_SPACING`). Built by hand, it does not close itself: the
callbacks stop drawing it; `.alert(is_presented, ..)` closes it. Its glass and
its shadow are the compositor's.

An assistive app reads it as a modal alert dialog named by its title, with the
message as its description (`AXHelp` on macOS). The confirm button has the `DefaultButton` role
and the Enter shortcut, the cancel button Escape, as AppKit's `AXDefaultButton`
and `AXCancelButton`; AccessKit 0.25's macOS and AT-SPI adapters still show
both as plain buttons.

### `SheetButtons`

The buttons at the bottom of a [`Sheet`](#sheet) that holds a form: Cancel and
the default button on the right.

```rust
SheetButtons::new("Cancel", move |_| close(), "Save", move |_| save())
    .confirm_disabled(name.is_empty())
    .leading(Button::new("Delete").style(|s| s.borderless()).on_press(move |_| delete()))
```

| Method | Default | Effect |
|---|---|---|
| `SheetButtons::new(cancel, on_cancel, confirm, on_confirm)` | — | Cancel in the plain style and the confirm button as `ButtonStyle::bordered_prominent`, `SPACE_2` apart |
| `.confirm_disabled(bool)` | `false` | Dims the confirm button and ignores its presses |
| `.leading(view)` | none | A view at the left, such as a Delete or Reset button |
| `.large()` | off | Both buttons take `ControlSize::Large` and `DIALOG_BUTTON_WIDTH` (84) of width |
| `.equal_width()` | off | The two buttons split the row evenly, as in an [`Alert`](#alert); `.leading` does not show |

The buttons are plain `Button`s: unlike an [`Alert`](#alert), the row binds no
keys and does not close the sheet. The callbacks do.

### Style

`Sheet::style`, `Alert::style` and `ContentUnavailableView::style` take a
[`SheetStyle`](../../crates/bk/src/styles/sheet.rs), an
[`AlertStyle`](../../crates/bk/src/styles/alert.rs) and a
[`ContentUnavailableViewStyle`](../../crates/bk/src/styles/content_unavailable_view.rs).
An `Alert` draws on the `SheetStyle` of the theme and the containers.

## Navigation

### `History`

`History<T>` keeps a back-and-forward list of pages.

| Method | Effect |
|---|---|
| `History::new(root)` | A history at `root` |
| `.current()` | The page shown |
| `.push(page)` | Goes to `page` and drops the forward pages. Pushing the current page does nothing |
| `.back()`, `.forward()` | Move one step if possible |
| `.can_go_back()`, `.can_go_forward()` | Whether a step is possible |
| `.back_list()`, `.forward_list()` | The pages before the current one, oldest first, and after it, nearest first (`WKBackForwardList`) |
| `.go(offset)` | Moves `offset` pages, back when negative; past either end it does nothing |

### `NavigationButtons`

`NavigationButtons::new(State<History<T>>)` draws ‹ and › in a
[`ToolGroup`](05-controls.md#toolbar-controls) capsule. Each button is disabled at its end of
the history. It also answers the shortcuts of `GO_BACK` and `GO_FORWARD`. The
pair is 73 × 36 and has no divider between the arrows, like the navigational
items of an `NSToolbar` ([measures](../research/macos-control-metrics.md#toolbar-items-and-navigation-buttons)).

```rust
let mut history = use_state(|| History::new(Page::Home));
let open_settings = move |_| history.write().push(Page::Settings);
Titlebar::new().left(NavigationButtons::new(history))
```

### `GO_BACK` and `GO_FORWARD`

Two [`Action`](13-app.md#actions-and-shortcuts)s: `go-back` ("Back", Alt+←) and `go-forward`
("Forward", Alt+→).

### Style

`NavigationButtons` takes no style of its own: its group takes
`ToolGroupStyle` and its arrows `IconButtonStyle`
([Styles and themes](../../.claude/skills/barrierkit-app/styles.md#which-controls-take-a-style)).

### `NavigationStack`

`NavigationStack::new(path, root, destination)` is SwiftUI's `NavigationStack`: the
root page, and one page per route of a `NavigationPath<R>` the app keeps in a
`State` ([ADR 0085](../decisions.md) keeps the kit without `Binding`; the path is
a `State`, like `History`).

| Item | What it does |
|---|---|
| `NavigationPath::new()`, `push`, `pop`, `pop_to_root`, `truncate(len)`, `len`, `is_empty` | The routes pushed over the root, last on top |
| `NavigationStack::new(path, root, \|route\| page)` | Draws the root and the page of each route |
| `NavigationLink::new(label, route)` | A button that pushes `route` onto the path of the stack above |
| `use_navigation_path::<R>()` | The path of the stack above, for a page that pops or pushes from code |

A push moves the new page in from the right edge on a critically damped spring
of `SPRING_PUSH_MS`, as SwiftUI does on macOS; the page below stays, with no
parallax (`NAVIGATION_PARALLAX` 0) and no dimming (`NAVIGATION_DIM` 0). A pop is
the same reversed. Any change of the path animates, not only a `with_animation`
one. Only the pages in motion are mounted: once the stack
settles only the top page is drawn, so a page rebuilds its state when the path
pops back to it.

## Search

### `SearchIndex`

A list of entries searched by title and keywords, ignoring case and accents.

```rust
let mut index = SearchIndex::new();
index.add("wifi", "Wi-Fi", &["network", "wireless"]);
let hits = index.search("WIREL");
```

| Method | Effect |
|---|---|
| `SearchIndex::new()` | An empty index; the key type `K` is any `Clone` |
| `.add(key, title, keywords)` | Adds an entry |
| `.search(query)` | The entries whose folded title or a keyword contains the folded query, in the order added. A blank query finds nothing |

`SettingsWindow` builds one from its panes
([`index`](12-patterns.md#index)).

### `Entry`

`Entry { key, title, keywords }`: one result of `search`.

### Search helpers

| Function | Returns |
|---|---|
| `fold(text)` | `text` in lowercase without accents: combining marks dropped, `ß` → `ss`, `ø` → `o`, `ł` → `l` and similar |
| `word_start(name, query)` | `true` if `query` starts a word of `name` other than the first |

Next: [12. Patterns](12-patterns.md).
