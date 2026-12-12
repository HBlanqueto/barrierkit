# 4. Appearance and tokens

**Goal:** paint a view with the system's colors, type, symbols and sizes, follow
the user's appearance without a restart, and add a token when one is missing.
**Scope:** from the Tengen JSON files to the palette a view paints with. It
covers `style`, `theme`, `symbol`, fonts, the whole of `ctdesign` and the
whole of `ctappearance`. Backdrops and their tints are in
[15](15-backdrops-and-media.md); traffic lights as a control in
[9](09-titlebars.md); the language of the text in [17](17-languages.md); how
`build.rs` reads the JSON in [Tengen](tengen.md). The desktop's own settings
(wallpaper, menu bar, Dock, notifications), glass and tokens are not part of
the kit.
**Reader:** anyone who designs an app or a component.
**Input:** an app from [2](02-first-app.md). **Output:** a view that uses only
tokens and the palette, and follows the user's appearance.

## Steps

1. Read the palette inside the component: `let palette = Palette::current();`
   ([The palette](#the-palette)).
2. Write text with a type token: `text("Storage", HEADLINE, palette.label)`
   ([Text, shapes and colors](#text-shapes-and-colors)).
3. Size and space with tokens: `.padding(SPACE_3)`,
   `.corner_radius(continuous_corner(BUTTON.radius))`
   ([Tokens](#tokens-ctdesign)).
4. Convert palette colors for Freya with `color`:
   `.background(color(palette.content_background))`.
5. Add a symbol:
   `Image::system(Symbol::Folder).size(SYMBOL.grid).color(palette.secondary_label)`
   ([Symbols](#symbols)). A one-color image takes the theme's color with
   `.rendering_mode(TemplateRenderingMode::Template)`
   ([Images and template rendering](#images-and-template-rendering)).
6. If the view needs a value Tengen does not have, add it:
   [Adding a token](#adding-a-token).
7. Run `./dev.sh check`. `scripts/check-design-tokens.sh` rejects color
   literals and UI measurements outside `ctdesign`.

The result:

```rust
use bk::prelude::*;
use bk::style::continuous_corner;
use ctdesign::{BUTTON, SYMBOL};

fn storage_row() -> impl IntoElement {
    let palette = Palette::current();
    HStack::new()
        .padding(SPACE_3)
        .corner_radius(continuous_corner(BUTTON.radius))
        .background(color(palette.content_background))
        .child(
            Image::system(Symbol::Folder)
                .size(SYMBOL.grid)
                .color(palette.secondary_label),
        )
        .child(text("Storage", HEADLINE, palette.label))
}
```

## Where a value comes from

| Source | Who decides | Where it lives |
|---|---|---|
| **Tokens**: base colors, spacing, type, durations, per-component metrics | The design system | `crates/ctdesign/tengen/tokens.json` and `components.json` |
| **Appearance**: mode, accent, tints, contrast, motion | The user | `~/.config/malaysia/appearance.domain` |
| **Variants** and **styles** of a control: a preset such as `ButtonStyle::bordered_prominent`, tint, tinted backdrop, a `SliderStyle` | The app | The app's code ([styles](../../.claude/skills/barrierkit-app/styles.md)) |

The kit resolves the first two into a `Resolved` value
([Resolution](#resolution)) and the `Palette` that views paint with.

## The palette

`style::Palette` holds the semantic colors of the current context. A view or a
component paints only with them.

| Method | Returns |
|---|---|
| `Palette::current()` | The palette in effect here: the one a `Backdrop` provides ([15](15-backdrops-and-media.md)), otherwise `Palette::system()`. In an inactive window `accent` and `toggle_accent` become `accent_inactive`, `selected_content` becomes `selected_content_inactive`, and `on_accent` and `on_selected_content` follow them. |
| `Palette::system()` | The palette of the resolved appearance, without backdrop and without the active-window rule. |

| Field | Use | AppKit |
|---|---|---|
| `label` | Primary text | `NSColor.labelColor` |
| `secondary_label` | Secondary text | `NSColor.secondaryLabelColor` |
| `tertiary_label` | Tertiary text and placeholders | `NSColor.tertiaryLabelColor` |
| `separator` | Separators: black at 10% in light, white at 12% in dark, as `NSColor.separatorColor` measures | `NSColor.separatorColor` |
| `outline` | Hairline edge of a field, box, well or panel | — |
| `control_border` | Edge of a control | — |
| `window_background` | Window background | `NSColor.windowBackgroundColor` |
| `content_background` | Background of lists, tables and groups | `NSColor.controlBackgroundColor` |
| `control_background` | Face of a control at rest | `NSColor.controlColor` |
| `control_hover` | Face of a control under the pointer | — |
| `selected_control` | Face of a selected control | `NSColor.selectedControlColor` |
| `accent` | Accent | `NSColor.controlAccentColor` |
| `accent_inactive` | Accent in an inactive window | — |
| `on_accent` | Ink on the accent | `NSColor.alternateSelectedControlTextColor` |
| `destructive` | Destructive actions | `NSColor.systemRed` |
| `raised_background` | Raised surfaces | — |
| `sunken_background` | Sunken surfaces | — |
| `scrim` | Gray veil behind sheets and over a window under an overlay sidebar | — |
| `card_border` | Edge of a card | — |
| `system_fill` | Track of a checkbox, radio, switch or slider that is off | `NSColor.systemFillColor` |
| `control_background_disabled` | Face of a disabled control | — |
| `text_background` | Background of a text, search or token field | `NSColor.textBackgroundColor` |
| `toggle_accent`, `toggle_accent_disabled` | Fill of a checkbox, radio, switch or slider that is on, and of a disabled switch | — |
| `ring_accent` | Arc of a determinate ring | — |
| `selected_content`, `selected_content_inactive` | Selected rows in an active and in an inactive window | `NSColor.selectedContentBackgroundColor`, `NSColor.unemphasizedSelectedContentBackgroundColor` |
| `on_selected_content` | Ink on a selected row | — |
| `separator_strong` | Grid lines of a table | — |
| `combo_button` | Face of a combo button | — |
| `segment_divider` | Divider between segments | — |

With `contrast = true` ([The appearance file](#the-appearance-file)) the palette takes
the `contrast` colors of its theme (`ContrastPalette`), measured from `NSColor` and
from AppKit controls with Increase Contrast on: ink, separator, control border and
fill, system fill, text background, accent, selected content, toggle accent and focus
ring (`docs/research/macos-control-metrics.md`). Outlines use the separator.

## Pixel grid

SwiftUI lays every view on whole device pixels. Torin keeps fractions, which
soften edges and move centered views by a pixel, so after each layout the kit
rounds the edges of every area to the nearest device pixel (a half rounds up).
A view thinner than a pixel keeps one. Glyphs inside a text and the paths of a
symbol keep Skia's own placement.

An animated length that carries other views is rounded to a device pixel
before the layout (`animation::pixel_aligned`): the sidebar and inspector
widths, the unrolled height of a disclosure and the page offset of a
`NavigationStack`. The views that travel with it keep their place on the grid,
so none shifts a pixel against its neighbours. Views centered in a pane that
resizes still do.

## Text, shapes and colors

| Function | What it does |
|---|---|
| `style::text(content, face, ink) -> Label` | A one-line Freya `label` with the family, size, weight and line height of a `Font` token and the color `ink`. For text that wraps, use `Text` ([2](02-first-app.md)). |
| `style::continuous_corner(radius) -> CornerRadius` | A corner radius with macOS's continuous curve, smoothed as `CORNER_SMOOTHING` says (0.745, what the window server draws for `cornerCurve = .continuous`; [Corners](#corners)). |
| `style::panel_edges(body, radius, fill) -> Rect` | A card filled with `fill` and framed like a panel window: the glass inner line in dark (`panel_inner_line`: brighter top and bottom edges, inward glow), the window inner line otherwise, and the outer line, each one physical pixel wide. Same colours and widths as the compositor's panel frames. |
| `theme::color(rgba) -> Color` | Converts a Tengen `Rgba` to Freya's `Color`. |

## Symbols

`Image::system(symbol)` draws a line icon, like SwiftUI's
`Image(systemName:)`: by default at `BODY` in SF points (an SF symbol at
16 pt fills the kit's 20 px grid), in the `label` color of the `Palette`.
`.size(f32)` and `.color(Rgba)` change them. `.font(Font)` is SwiftUI's
`.font(_:)` on a symbol: the font's size in SF points and its weight. A symbol
lays out in its own SF frame, not a square: each one's width and height per
point, measured with SwiftUI from 10 to 32 pt, so a stack of symbols and text
spaces as SwiftUI's within 1 px (`tray` at 13 pt is 19 × 13). The icons
are drawn on a grid of `SYMBOL.grid` (16) with a stroke of `SYMBOL.stroke`
(1), like SF Symbols at regular weight and medium scale. Inside a `SymbolTile`
they take `SYMBOL.fine_stroke` (also 1).
`Bolt`, `CircleHalf`, `Play`, `Pause`, `Forward`, `Backward`, `Battery`, `Dot`, `DiamondFill` and the four `Triangle*` are solid shapes without a stroke.

On macOS the kit draws the system's own symbol. `Image::system` asks AppKit for
`NSImage(systemSymbolName:)` with an `NSImage.SymbolConfiguration` of the point
size (`size / 1.25`), weight, scale and rendering mode, rasterizes it on whole
device pixels at the window's scale and tints it with the color; hierarchical
layers keep their opacity. It lays out in the image's own frame, which AppKit
rounds to whole points per size and weight, so it can differ by 1 pt from the
frame below. A sidebar row, a toolbar `IconButton`, an icon-only `MenuButton`
and a `PathControl` symbol draw it as Finder does: medium weight, large scale, at
the whole point size whose large glyph fills their box (13 pt for 21 px). The
sidebar's eject button draws `eject.fill` at 13 pt regular small in the tertiary
label color, a section's chevron 11 pt semibold, a pop-up `MenuButton`'s
indicator 13 pt semibold small and a pull-down's 10.5 pt bold small, a
`PopUpButton`'s arrows semibold small at its font size (13 pt, 11 pt when small), and a
`PathControl` separates its items with AppKit's own `NSPathLocationArrow`. All of them
were measured pixel for pixel on Finder's window, and all center the symbol's
cap-height box (`NSImage.alignmentRect`) in their box, as an `NSImageView` does;
the kit's glyph in those places is centered the same way with `Symbol::cap_ratio`.
Check marks and the other glyphs that controls are sized to keep the kit's drawing
on every platform. Each raster is cached by symbol, size, weight, scale, mode,
window scale and color.

The SF Symbols license allows the symbols only on Apple platforms, so the kit
never ships them: on Linux, and on macOS for the 12 variants without a public SF
name (`Bluetooth`, `Vpn`, `AppStore`, the four `Triangle*`, `Dot`, and
`Checkmark`, `Star`, `StarFill` and `QuestionMark`, which controls are sized to),
the kit draws its own glyph, below.

A symbol is fitted to the SF Symbol at 16 pt, regular weight, medium scale, drawn at 20 px: one grid unit is 1.25 px and one em is 12.8 units. SF's regular stroke at medium scale is 1.31 pt on average (1.19 to 1.40 by symbol), which is 1.05 on the grid, so `SYMBOL.stroke` is 1. A symbol wider than 1.25 em does not fit the grid. The inventory of the SF names, their ink and what the kit has is in [Icons macOS uses](../research/macos-icons.md).

```rust
Image::system(Symbol::Folder)
    .size(TITLE.size as f32)
    .color(Palette::current().accent)
```

`Image::font_weight`, `Image::image_scale` and `Image::symbol_rendering_mode`
are SwiftUI's `.fontWeight(_:)`, `.imageScale(_:)` and `.symbolRenderingMode(_:)`
for one symbol. `SymbolWeight`, `ImageScale` and `SymbolRenderingMode` are in the
prelude.

```rust
Image::system(Symbol::InfoCircle)
    .font_weight(SymbolWeight::Semibold)
    .image_scale(ImageScale::Large)
    .symbol_rendering_mode(SymbolRenderingMode::Hierarchical)
```

| Modifier | Values | What the kit draws |
|---|---|---|
| `font_weight` | `UltraLight`, `Thin`, `Light`, `Regular` (default), `Medium`, `Semibold`, `Bold`, `Heavy`, `Black` | The stroke is `SYMBOL.stroke` times `SYMBOL_WEIGHT_STROKE_<scale>[weight]`: 0.29, 0.45, 0.76, 1, 1.22, 1.38, 1.60, 1.91 and 2.20 at medium scale. |
| `image_scale` | `Small`, `Medium` (default), `Large` | The box is `size` times `SYMBOL_SCALE_SIZE`: 0.793, 1 and 1.275. The stroke grows less than the box (0.90 and 1.10 of medium at regular weight), so it is a separate table per scale. |
| `symbol_rendering_mode` | `Monochrome` (default), `Hierarchical` | Hierarchical draws a second layer of 31 symbols at `SYMBOL_HIERARCHY[1]` (0.5) or `[2]` (0.25) of the color; the mark stays at 1. The other symbols draw the same in both modes. |

The tables were measured on macOS 27.2.1 with SwiftUI's `ImageRenderer` ([Icons macOS uses](../research/macos-icons.md#1-method-and-reference-frame)). A weight and a scale apply to `Image::system` only, and to one image: SwiftUI's environment versions that reach a whole subtree do not exist, so a control that draws a symbol keeps regular weight and medium scale. Palette and multicolor rendering are not drawn.

`Symbol` names the icon. `Image` and `Symbol` are in the prelude:

| Group | Variants |
|---|---|
| Navigation | `ChevronRight`, `ChevronLeft`, `ChevronUp`, `ChevronDown`, `ChevronUpDown`, `ChevronDoubleRight`, `GoBackward`, `GoForward` |
| Actions | `MagnifyingGlass`, `XMark`, `Plus`, `Minus`, `Ellipsis`, `Checkmark`, `Expand`, `Contract`, `QuestionMark`, `Info` |
| Media | `Play`, `Pause`, `Shuffle`, `ChevronLeftForwardSlashChevronRight`, `Backward`, `Forward`, `SpeakerWave`, `Captions`, `Film`, `Tv` |
| Layout | `ListBullet`, `ListBulletIndent`, `SquareGrid`, `SquareGrid3x1BelowLineGrid1x2`, `SlidersVertical`, `SidebarLeft`, `SquaresBelowRectangle` |
| Places and things | `House`, `Folder`, `FolderBadgePlus`, `Document`, `Star`, `StarFill`, `Clock`, `Bookmark`, `CircleHalf`, `Accessibility`, `Display`, `MenubarDockRectangle`, `Photo`, `Flower`, `Moon`, `Bell`, `Bed`, `Person`, `Person2`, `Person2Fill`, `Briefcase`, `Printer`, `Phone`, `SquareOnSquare`, `Keyboard`, `OpticalDisc`, `Pc`, `CircleBadge2` |
| Connections and power | `Wifi`, `Bluetooth`, `Network`, `Bonjour`, `Vpn`, `Lock`, `Bolt`, `Battery` |
| Row actions | `EllipsisCircle` |
| Shapes | `Square`, `Circle`, `CircleFill`, `CapsuleOnRectangle`, `CapsuleOnRectangleFill`, `Dot`, `DiamondFill`, `TriangleLeft`, `TriangleRight`, `TriangleUp`, `TriangleDown` |
| Sidebar and places | `ArrowDownCircle`, `ICloud`, `InternalDrive`, `ExternalDrive`, `Trash`, `Tag`, `TagSlash`, `MusicNote`, `DesktopComputer`, `Eject`, `EjectFill`, `AppStore`, `PersonCropCircle` |
| Share and edit | `SquareAndArrowUp`, `SquareAndArrowDown`, `DocOnDoc`, `Scissors`, `ArrowUturnBackward`, `ArrowUturnForward`, `ArrowClockwise`, `ArrowCounterclockwise`, `RotateLeft`, `RotateRight` |
| Find and organize | `ArrowUpArrowDown`, `Line3HorizontalDecrease`, `Heart`, `Flag`, `Key`, `Calendar`, `Envelope`, `Eye`, `PaperPlane`, `Mic`, `Camera`, `GearShape`, `Gear`, `WrenchAndScrewdriver` |
| Arrows | `ArrowLeft`, `ArrowRight`, `ArrowUp`, `ArrowDown`, `ArrowUpForward`, `ArrowDownToLine`, `ArrowRightCircle`, `ArrowLeftCircle`, `ArrowUpCircle`, `ChevronRightCircle`, `ChevronLeftCircle` |
| Layout and text | `MacWindow`, `SidebarRight`, `TextAlignLeft`, `TextAlignCenter`, `TextAlignRight`, `TextJustify` |
| States | `InfoCircle`, `PlusCircle`, `MinusCircle`, `XMarkCircle`, `CheckmarkCircle`, `ExclamationMarkCircle`, `QuestionMarkCircle`, `ExclamationMarkTriangle`, `NoSign` |
| States, filled | `XMarkCircleFill`, `PlusCircleFill`, `MinusCircleFill`, `CheckmarkCircleFill`, `ExclamationMarkCircleFill`, `InfoCircleFill`, `QuestionMarkCircleFill`, `ExclamationMarkTriangleFill` |
| Links, edit and files | `Link`, `Pencil`, `SquareAndPencil`, `DocText`, `Tray`, `Repeat`, `CheckmarkSquare`, `FaceSmiling` |
| Privacy | `LockOpen`, `LockFill` |
| Sound and transport | `SpeakerSlash`, `SpeakerWave1`, `StopFill`, `PlayCircle`, `PauseCircle` |
| Window menus | `XMarkRectangle`, `PlusRectangle`, `RectangleOnRectangle`, `RectangleDashed`, `MacWindowOnRectangle` |
| Filled | `HeartFill`, `CameraFill` |

The `*Fill` states, `PersonCropCircle`, `LockFill`, `StopFill`, `Pencil` and `AppStore` are solid shapes (the mark is cut out of them). `Wifi`, `MusicNote`, `Scissors`, `HeartFill`, `CameraFill`, `CapsuleOnRectangleFill` and `Ellipsis` are filled and stroked. `StarFill` is a solid star. Every symbol is fitted this way except `Checkmark`, `Star`, `StarFill`, `QuestionMark` and `Dot`: they keep their shapes because the checkbox, the menu check, the rating indicator, the help button and the date picker are sized to them ([Icons macOS uses](../research/macos-icons.md#33-the-65-older-symbols)). The kit caches the SVG of each symbol.

### How the kit's glyphs are drawn

The kit's glyphs are its own work, drawn from scratch on the 16 grid. Only
numbers come from the SF symbol: its frame per point, its ink box, the centroid
and the mass of its ink, and the stroke of each weight. No outline is traced,
overlaid, vectorized or exported from the SF Symbols app or its fonts; the names
are kept so the API matches SwiftUI's.

1. Draw `NSImage(systemSymbolName:)` at 160 pt with `crate::platform::system_symbol`
   and divide by 10, so AppKit's rounding of the frame to whole points drops out.
2. Rasterize the kit's SVG at the same scale and compare the two: ink box, ink
   center, centroid and mass, in points at 16 pt.
3. Move, scale or redraw the kit's glyph until the four agree within 0.5 pt and
   the mass within 10 %.

On 2026-11-27 the 153 glyphs with an SF name had a median difference of 0 pt in
ink width, 0.25 pt in height and 0 pt in center; 90 % were within 0.75 pt. The
rest stay as they are because a control is sized to them (`ChevronLeft`,
`ChevronRight`, `ChevronUpDown`, `DiamondFill`) or nothing on Linux shows them yet.
Where AppKit centers a symbol's cap-height box rather than its frame (sidebar rows,
toolbar items, the eject button, chevrons), `Symbol::cap_ratio` holds how far that
box sits from the frame's center per point, read the same way at 160 pt; only the
20 symbols where it reaches a quarter point at 13 pt are listed.
The limits: the numbers fix where the ink is and how much there is, not its shape,
so a glyph reads as the same idea and not as Apple's drawing; two drawings of one
idea can still look alike, and this method is not legal advice.

Add a symbol in four steps:

1. Find the SF name in [Icons macOS uses](../research/macos-icons.md) and read its ink at 16 pt.
2. Draw the path on the 16 grid so that its ink box is the SF's, divided by 1.25 px per unit; draw at stroke 1.0.
3. Add the variant to `Symbol` and its SF name to `Symbol::system_name`. If SF dims a layer in hierarchical mode, add it to `Symbol::dimmed` (the sub-paths to dim and the level).
4. Add the row with its Apple name to the [glossary](20-glossary.md#symbol-variants).

`Image` draws from an `ImageStyle`: `size`, `stroke` and `foreground`. `.size`
and `.color` override them for one image and a theme for every image; a
`SymbolTile` draws at `SYMBOL.fine_stroke`. The fields
are in [Styles and themes](../../crates/bk/src/styles/image.rs).

## Images and template rendering

The kit's symbols are SVG. A symbol the kit does not have is an SVG too, never a PNG:
an SVG stays sharp at every scale and takes the theme's color.

`Image::data(bytes)` draws SVG, PNG or JPEG bytes. `Image::rgba(width,
height, rgba)` draws straight-alpha pixels, such as a status item's `Pixmap`.
Both draw the image's own colors by default.

`Image::deferred(key, fallback, load)` gets its bytes from `load` only once it is
drawn, and draws the `fallback` symbol when `load` gives none. Two with the same
`key` are the same image. A list builds one for each of its rows, and only the rows
it mounts load theirs. A file manager's views build one per file, and a folder of
259,000 files then loads icons only for those in view.

`symbol::pixel_size(bytes)` reads a picture's width and height in pixels, or an
SVG's own size (its `width` and `height`, else its view box), so a view can show it
at its own size, as Quick Look does. An SVG in `.frame(width, height)` rasterizes
at the frame's longer side. `symbol::rotated_png(bytes,
clockwise)` turns a picture a quarter turn, as a file manager's Rotate Left and Right.

`.frame(width, height)` gives an image that keeps its own colors a rectangle that
is not a square, such as an illustration, like SwiftUI's `.frame(width:height:)`.
A template image and a plate are square: they use `.size`.

`.rendering_mode(TemplateRenderingMode::Template)` keeps only the image's
alpha and paints it in the foreground color, like SwiftUI's
`.renderingMode(.template)` and AppKit's `isTemplate`. The foreground is
`label` unless `.color` changes it, so the image is black in light and white
in dark, and changes with the appearance.

```rust
Image::data(include_bytes!("wifi-symbolic.svg").as_slice())
    .rendering_mode(TemplateRenderingMode::Template)
    .size(SYMBOL.grid)
```

| Image | Mode |
|---|---|
| A symbol: `Image::system`, or an SVG drawn with `currentColor` | Always template |
| A one-color icon in SVG or PNG, such as a freedesktop `-symbolic` icon | `Template` |
| An app icon, a photo or an illustration | `Original`, the default |

A template image rasterizes at the window's scale and is cached by bytes,
size and color.

`symbol::overlay_text(image, side, text, center, size)` returns a PNG of the image `side`
pixels square with `text` over it, centred at `center` (fractions of the side) and `size` × the
side tall. The system fonts draw it, so an emoji keeps its colors; an SVG cannot hold it, as the
SVG renderer has no fonts. A file manager stamps a folder's emoji this way, at 0.32 of the
edge, as Finder does.

`symbol::overlay_image(image, side, overlay, center, size, ink)` draws `overlay` (SVG, PNG or JPEG)
over the image in the one color `ink`, fitted with its proportions in a box `size` × the side, `(width, height)`,
centred at `center`. A file manager presses a folder's symbol into it this way, as Finder does.

`symbol::fit_png(image, side)` decodes a PNG, JPEG, WebP, GIF, BMP or SVG and returns a PNG
that fits in `side` pixels, proportions kept and never enlarged. A file manager writes its
thumbnails this way, off the UI thread, without a thumbnailer process for plain pictures.

`FolderPalette` (in `ctdesign`, re-exported by `styles`) holds the folder colors of the Malaysia
icon theme's `folder-palette.json`. `.tint(svg, tint)` gives a light folder of the theme in a
color, keeping its shading: each light color becomes the tint's hue at the file's lightness and
share of the saturation. It deserializes with serde; `bk` turns on `ctdesign`'s `serde` feature.

```rust
let palette: FolderPalette = serde_json::from_str(&json)?;
let red = palette.tint(&folder_svg, Rgba::rgb8(255, 56, 60));
Image::data(red.into_bytes())
```

### Icon styles

`.icon_style(IconStyle)` restyles an app icon the way macOS does: `Tinted`
maps black to a dark shade and white to a light shade of the icon color
(`icon_color`, or the accent), and `Clear` turns the luminance into
transparency over a gray. `Default` and `Dark` draw the icon untouched; a dark
icon is the theme's dark twin, which the shell picks. A gray icon color gives
monochrome icons. One icon serves every style, and no file is generated per
style. A shell passes `theme::resolved().icon_style`, the `icon_style` key
below.

`IconStyle::dark(tone, scheme_dark)` says whether the icons draw their dark
look: `Default` never does; the others follow `icon_tone`, where `Automatic`
follows the color scheme. `Resolved::icon_dark` holds the answer and
`Resolved::icon_tint` the icon color.

```rust
Image::data(include_bytes!("app.svg").as_slice())
    .icon_style(theme::resolved().icon_style)
    .size(64.0)
```

### App icons

`.app_icon()` draws an app's own icon the way macOS draws one that does not fill
the squircle: on a plate, on the 1024 grid, in the user's icon style and in the
current color scheme. The icon keeps its art; the plate comes from its colors.

1. The icon is read pixel by pixel in OKLCH. Hues that carry chroma fall into
   `ICON_PLATE.hue_bins` bins; runs of bins with `hue_bin_occupied` of the peak
   or more form lobes.
2. A bright icon (mean lightness `ICON_PLATE.bright_lightness` or more) takes
   the hue of its darkest lobe with at least `lobe_min_share` of the chroma; a
   dark icon takes the lightest lobe. A bright gray icon gets the silver plate
   (`ICON_PLATE_SILVER`).
3. `icon_style` and `icon_dark` pick the plate: the icon's hue by default,
   macOS's dark gray for a dark `Dark`, the opaque grays of `Clear` and the
   icon color for `Tinted`, all measured on the renders of macOS 27
   (`ictool`, NSWorkspace) for the same icon.
4. The plate is cut as macOS cuts an icon: a square with continuous corners
   (`ICON_PLATE.corner` of its side) under a blurred drop shadow
   (`shadow_blur`, `shadow_offset`, `shadow_opacity`).
5. The plate gets its rim. On default and dark plates white light is added
   along the top and the bottom edge (`light_top`, `light_bottom`); it fades
   from the edge over `rim_decay` and with the `rim_power` of the edge's slope,
   and the sides lose `shade` of gray. Clear and tinted plates lay their own
   color, lifted by `light_tone`, over a band of `light_band` that fades to
   `rim_tail` past `rim_band_fade` and keeps whole from `rim_angle_to` degrees
   of slope.
6. The icon is scaled to `logo_scale` of the plate's body, centered on what it
   draws, with a soft shadow, and recolored by `Clear` or `Tinted`.

```rust
Image::data(include_bytes!("firefox.svg").as_slice())
    .app_icon()
    .size(64.0)
```

An icon that brings its own plate gets no second one. An icon counts as one when its opaque
pixels cover `ICON_PLATE.own_plate_coverage` of the square around what it draws, as a
full-bleed rounded square does and a round logo does not.

1. The icon fills the plate's body and is clipped to it.
2. The plate's color is read on the ring along its edge (`plate_seed_ring` of
   its side): the most common color with its neighbours, so that a gradient
   counts as one, averaged in the top and the bottom half.
3. Default keeps its colors. Dark, clear and tinted draw the kit's plate and only
   what the icon draws on its own: pixels near the plate's color that reach the
   ring through that color fade out between `plate_key_from` and `plate_key_to`
   of difference, so a mark in the plate's color inside the art stays. A dark
   mark drawn on the plate (luma under `dark_mark_to`, wholly under
   `dark_mark_from`) turns white where the nearest pixel that is not dark is
   plate, so it stays readable; inside an opaque shape it keeps its color. Dark keeps
   the colors and gives near-white parts (`dark_white`) the plate's color, as
   macOS darkens Finder; clear and tinted recolor the rest as a logo.

The plate and the ends of the icon's color ramp are the `ICON_PLATE*` and `ICON_LOGO_*`
tokens. `app_icon` works on SVG and on PNG and is cached with the icon style.

### Icon Composer documents

`Image::contents_of_file(path)` opens a picture file, or an Icon Composer `.icon`
document: a folder with `icon.json` and its layers' SVG or PNG files in `Assets`.
`.app_icon()` draws a document as macOS 27 draws it (`ictool`'s renders, measured
per property in `fushi-lab/scratch/icon-research/glass-1to1/`), on the kit's plate.

1. The appearance is light, dark (`icon_dark`) or, for `Clear` and `Tinted`, the
   document's tinted (mono) look. Each property takes its specialization for that
   appearance on the Mac, else the one without an appearance, else its own value.
2. In light the document's fill covers the plate, always top to bottom: a solid,
   a gradient, `automatic-gradient` (its color with `automatic_top` times the
   light at the top) or `system-light` and `system-dark` (`system_*` grays).
   `automatic` and `none` leave the kit's plate. Dark takes the fill's own dark
   specialization, else `system-dark`; then a layer's near-white pixels
   (`dark_white`) take the light fill, unless it has a gradient.
3. The groups and their layers draw back to front on the 1024-point canvas, which
   fills the plate's body. A layer's fill paints its shape, eased (smoothstep) from
   its orientation's start to its stop across the layer's bounds; its opacity,
   position, hidden state and `blend-mode` apply inside its group, and so do a
   group's opacity and position.
4. Liquid Glass applies to layers with `glass`, as macOS draws it:
   - the group's `shadow` falls `layer_shadow_offset` down, blurred by
     `layer_shadow_blur`, at `layer_shadow_opacity` of its opacity: black for
     `neutral`, the layer's colors multiplied at `layer_shadow_chromatic` times
     for `layer-color`;
   - `translucency` lets `smoothstep(value × depth)` of what lies under show
     through, from the layer's top (0) to its bottom (1);
   - `specular` dodges the layer's edges that face up or down
     (`specular_strength`, blurred by `specular_blur`, with the
     `specular_power` of the slope) and takes `specular_shade` from just outside
     the edges that face the sides.
5. The plate's rim draws over the layers, as on every app icon.
6. Clear and tinted drop the fill: the layers are recolored as a logo on the kit's
   clear or tinted plate.

```rust
Image::contents_of_file("/usr/share/icons/hicolor/scalable/apps/org.example.App.icon")
    .app_icon()
    .size(64.0)
```

The kit skips what macOS 27's renders do not show or what it cannot draw:
`lighting` (combined and individual draw alike), `blur-material` (it blurs only
what lies under the icon on screen; the renders change by under 1 ΔE),
`refractivity` (no visible change in the renders), the caustic that brightens
the plate just under a glass layer's shadow, `asset-mirroring`, localizations
and the watchOS circles. Non-glass layers take no shadow, translucency or
specular, as in macOS. A shadow under a tinted or clear layer is neutral, since
the kit recolors the layers after it draws them. Without `.app_icon()` a document
draws its light layers without a fill.

Dark icons suit `Clear` best: the plate has the low luminance that becomes
the transparency. The ends of the tint and the clear gray are the
`ICON_STYLE` tokens.

A style rasterizes at the window's scale and is cached
like a template image. It does not apply to `Template` images or to symbols.

## Fonts

`register_font(bytes) -> bool` adds a typeface from the bytes of a TrueType or
OpenType file. Its family is then available to text, menus and the
font panel of that thread. It returns `false` when the bytes are not a font.
Call it on the thread that runs the window, before opening it:

```rust
bk::register_font(include_bytes!("../fonts/Display.otf"));
```

The type tokens name Adwaita Sans and Geist Mono ([Type](#type)), but text
shows the system's own faces, as a native app's does: `.AppleSystemUIFont` and
`.AppleSystemUIFontMonospaced` (SF and SF Mono) on macOS, fontconfig's
`sans-serif` and `monospace` (the desktop's default faces) on Linux. A family
the app names itself, or registers with `register_font`, stays as it is.

CoreText picks a face's optical size (`opsz`) and its `trak` tracking from the
point size; Skia pins both. So on macOS the kit lays out every type token as
CoreText does: a copy of the face at `opsz` equal to the size, and the `trak`
value as letter spacing. A 22 pt bold title is then as wide as in AppKit.
Set sizes with `Text::font`, or `Text::font_size` for a size outside the text
styles: it takes the face at that size and SwiftUI's line height for
`.system(size:)` (`SYSTEM_SIZE_*`, measured 8-96 pt).
Linux keeps the face as it is.

## Theme functions

`bk::theme` connects the resolved appearance with Freya.

| Function | What it does |
|---|---|
| `resolved() -> Resolved` | The resolved appearance of this point of the tree: the one `use_appearance` provides, otherwise the window's, otherwise it reads the files. |
| `use_appearance(adjust)` | Hook. Changes the appearance for this component and its children: `adjust` edits a copy of the user's `AppearanceConfig`. It follows later changes of the user's appearance. |
| `surface_background(resolved, kind) -> Rgba` | Background of a surface: the window color for `SurfaceKind::Toplevel`; the bar color for `SurfaceKind::LayerShell`, tinted when the tint covers the desktop. |
| `menu_palette(resolved, kind) -> MenuPalette` | Menu colors over that surface. A tinted surface lifts the menu background and recomputes its separator. |
| `popover_palette(resolved, kind) -> MenuPalette` | `menu_palette` with the metrics of a pop-up menu (`MENU_POPOVER`). |
| `apply_popover_metrics(palette) -> MenuPalette` | Replaces the padding, widths, item size, check mark and separator and dot-row insets of a `MenuPalette` with `MENU_POPOVER`. |
| `over_glass(palette) -> MenuPalette` | The palette of a menu or popover the compositor draws its glass under: a transparent `bg`, translucent inks (`glass_fg`, `glass_shortcut_color`, `glass_disabled_fg`) so the glass shows through the text, and `search_bg` the faint ink `glass_disabled_fg` as a translucent fill, so the search field reads as a field on the glass. The inks follow the glass the compositor reports under the popup (`limitless_focus_surface_v1.glass`): dark on a light panel and white on a dark one, whatever the colour scheme; until it reports, they are the scheme's. With Increase Contrast it returns the palette as it is; Reduce Transparency alone leaves the glass, as macOS does. Where the system draws no popup surface (Linux without `limitless_window_style_v1` version 2) it returns the palette as it is too, solid, and the kit draws the surface ([7](07-menus-and-popovers.md#the-popup-surface-on-linux)). |

`SurfaceKind` has two variants: `Toplevel` (an app window) and `LayerShell`
(a shell surface such as the menu bar).

Force dark mode in one part of a window:

```rust
use bk::theme::use_appearance;
use ctappearance::ColorScheme;

fn dark_panel() -> impl IntoElement {
    use_appearance(|config| config.color_scheme = ColorScheme::Dark);
    storage_row()
}
```

## Custom colors in an app

An app picks a variant, or changes the style of a control that takes one
([Styles and themes](../../.claude/skills/barrierkit-app/styles.md)).

| I want… | Like this | Where |
|---|---|---|
| A system color that follows light and dark (SwiftUI's `.red`) | `.fill(ShapeStyle::System(SystemColor::Red))`, `.foreground_style(ShapeStyle::System(SystemColor::Blue))` | [Styles and themes](../../.claude/skills/barrierkit-app/styles.md#value-types) |
| A control in another color | `.tint(Tint::Color(ACCENT_SWATCHES[4].1))` on `Switch`, `Checkbox`, `Slider`, `LevelSlider`, `RadioGroup`, `ProgressView` | [5](05-controls.md) |
| A control filled with the backdrop gradient | `.tint(Tint::Backdrop)` inside a `Backdrop` | [15](15-backdrops-and-media.md) |
| Another accent for a whole area | `Backdrop::new(..).accent(Accent::Own(color))` or `Accent::FromBackdrop`; it holds only while the user's accent is automatic | [15](15-backdrops-and-media.md) |
| Let the user pick a color | `ColorWell::new("Color", &ACCENT_SWATCHES, chosen)`, with `chosen: State<Option<usize>>` | [5](05-controls.md) |
| Light or dark in one area | `theme::use_appearance(..)` | [Theme functions](#theme-functions) |
| Any color, shape, size or motion of a control that takes a style (sliders, buttons, menu buttons, switch, checkbox, choices, stepper, toggle group, segmented control, tool group, text fields) | `.style(\|s\| ..)`, `.control_style(\|s: SliderStyle\| ..)` or `Theme` | [Styles and themes](../../.claude/skills/barrierkit-app/styles.md#which-controls-take-a-style) |
| The text color, background or shadow of a view | `.foreground_style(..)`, `.background_style(..)`, `.shadows(..)` | [Styles and themes](../../.claude/skills/barrierkit-app/styles.md#paint-on-views) |

In an inactive window every tint uses the inactive accent.

## User appearance: `ctappearance`

`ctappearance` reads the user's appearance, resolves it into colors and
watches it. The compositor, the shell, the portal and the kit share it, so all
of them agree. On Linux the kit's runner watches the files: when the appearance or the
wallpaper changes, every window repaints without a restart. On macOS the
system's appearance drives the repaint ([18](18-platform.md#the-macos-runner)).

### The system's light or dark

The desktop's light or dark wins over `color_scheme` (ADR 0114).
`load_appearance()` applies the scheme the runner recorded with
`set_system_scheme`, so every reader of the appearance, `use_appearance`
included, sees it. An app does not choose its own scheme; a part of a window
may still force one with `use_appearance`.

| System | Source | Live |
|---|---|---|
| macOS | `NSApp.effectiveAppearance`: Aqua or Dark Aqua | Key-value observing of `effectiveAppearance` |
| Linux | `org.freedesktop.appearance` `color-scheme` of the Settings portal: `1` dark, `2` light, `0` no preference | The portal's `SettingChanged` signal |

- A `dark_tint` file stays `dark_tint` when the system asks for dark.
- The system's scheme turns `automatic_scheme` off: the system already decides by the hour.
- With no preference, or no portal, `color_scheme` holds.
- The `shell` feature skips the portal: Malaysia's shell is the desktop, and its
  portal backend serves `color_scheme` from this file.
- The system's Increase Contrast and Reduce Motion add to the file's keys on
  macOS; Reduce Transparency there is the system's alone, since the file's
  default is solid ([18](18-platform.md#who-provides-what-on-each-platform)).

### The appearance file

`appearance_path()` is `config_dir()/appearance.domain`. `config_dir()` is
`$MALAYSIA_CONFIG_DIR`, or `$XDG_CONFIG_HOME/malaysia`
(`~/.config/malaysia`). A missing key takes its default; an invalid value takes
its default and logs a warning.

```toml
# ~/.config/malaysia/appearance.domain
color_scheme = "dark"
accent = "purple"
window_color = "accent"
tint_parts = ["sidebars", "window", "groups", "controls", "menus"]
```

| Key | Type (`AppearanceConfig` field) | Values | Default |
|---|---|---|---|
| `color_scheme` | `ColorScheme` | `light`, `dark`, `dark_tint`; [the system's](#the-systems-light-or-dark) light or dark wins | `light` |
| `automatic_scheme` | `bool` | Light by day and dark from `automatic_dark_from` until `automatic_dark_until`, local time; a `dark_tint` scheme stays dark-tint at night. Reading the domain puts the scheme of the hour in `color_scheme` | `false` |
| `automatic_dark_from`, `automatic_dark_until` | `u8` | Hours from 0 to 23 | `19`, `7` |
| `accent` | `Option<String>` | A name of `ACCENTS`: `blue`, `purple`, `pink`, `red`, `orange`, `yellow`, `green` or `graphite`; an unknown name is ignored. Absent means Multicolor: the controls are blue and apps keep their own accent | absent |
| `accent_color` | `Option<[f32; 3]>` | RGB from 0 to 1, a color macOS has no name for. One that equals the light `control` of a named accent, as the settings wrote before accents had names, reads as that accent | absent |
| `wallpaper_accent` | `bool` | Derives the accent from the wallpaper's dominant color; a monochrome wallpaper has none and falls back to graphite | `false` |
| `contrast` | `bool` | | `false` |
| `reduced_motion` | `bool` | | `false` |
| `reduce_transparency` | `bool` | | `true` |
| `scroll_bars` | `ScrollBars` | `automatic`, `when_scrolling`, `always` | `automatic` |
| `scroll_bar_click` | `ScrollBarClick` | `next_page`, `clicked_spot` | `next_page` |
| `window_color` | `WindowColorMode` | `neutral`, `accent` (an old `wallpaper` reads as `neutral`) | `neutral` |
| `tint_strength` | `TintStrength` | `subtle`, `normal`, `strong`, `intense` | `normal` |
| `tint_parts` | `TintParts` | list of `sidebars`, `window`, `groups`, `controls`, `menus`, `bars` (the menu bar and the Dock) | all but `bars` |
| `traffic_lights` | `TrafficLightStyle` | `standard`, `accent`, `wallpaper` | `standard` |
| `wallpaper_tinting` | `bool` | | `false` |
| `wallpaper_tinting_in_light` | `bool` | | `false` |
| `show_borders` | `bool` | | `false` |
| `differentiate_without_color` | `bool` | | `false` |
| `text_size` | `f32` | a value of `TEXT_SIZES` | `1.0` |
| `text_sizes` | `TextSizes` | table with an optional `barrierkit`, a value of `TEXT_SIZES` | empty: the kit uses `text_size` |
| `icon_style` | `IconStyle` | `default`, `dark`, `clear`, `tinted`; the retired `monochrome` reads as `tinted` with a graphite `icon_color` | `default` |
| `icon_tone` | `IconTone` | `light`, `dark`, `automatic` (follows the color scheme); `default` ignores it | `automatic` |
| `icon_color` | `Option<[f32; 3]>` | RGB from 0 to 1 for tinted icons and folders; absent means the accent | absent |

Notes on the values:

- The old value `"auto"` reads as `light`; `is_dark()` is true for `dark` and
  `dark_tint`.
- A number reads as the nearest value of its token list.
- A `sidebar_style` key from an older file is ignored: the sidebar has one look ([Glass](10-sidebar.md#glass)).
- `TintStrength::factor()` multiplies the accent tint and the wallpaper tint by
  `TINT_STRENGTH`: 0.5, 1, 1.5 or 2.
- `scroll_bars = "automatic"` is macOS «Automatically based on mouse or
  trackpad». On macOS it takes `NSScroller.preferredScrollerStyle`: legacy
  scrollers read as `always`, overlay ones as `when_scrolling`, and a change
  of mouse applies at once. On Linux the bar stays after a mouse wheel and
  hides after a touchpad scroll.
- `wallpaper` derives the lights from the wallpaper's dominant color, or from
  the accent while there is none. The old value `"macos"` still reads as
  `standard`, with a warning.
- `traffic_light_shape` is retired: the lights are discs, as in macOS 27. A file
  that still has it loads, and the next write removes it.
- `glass_blur` is retired: macOS has no blur strength to set, so every blur is
  the measured one of its surface. A file that still has it loads, and the next
  write removes it.
- The accessibility keys follow macOS System Settings › Accessibility ›
  Display. The kit applies three of them in its control styles:
  `show_borders` draws a `ControlBorder` line around icon buttons and tool
  groups; `differentiate_without_color` keeps the traffic-light
  symbols on while the window is focused; `text_size` scales `Text`, sidebar
  items (and their height) with `Font::scaled`; `Button` scales its text and
  symbol the same way when it draws them, and keeps its height. The other
  accessibility keys (`invert_colors`, `display_contrast`, the color filter, the
  pointer keys and `menu_bar_size`) belong to the desktop, not to the kit.

### Reading and writing

| Function | What it does |
|---|---|
| `config_dir()`, `data_dir()` | The desktop's shared folders: `$MALAYSIA_CONFIG_DIR` or `$XDG_CONFIG_HOME/malaysia`; `$MALAYSIA_DATA_DIR` or `$XDG_DATA_HOME/malaysia`. They hold `appearance.domain`, `window.domain`, `language.domain` and the wallpaper state; an app keeps its own settings in its own folder ([13](13-app.md#settings-and-restoration)). |
| `appearance_path()` | `config_dir()/appearance.domain`. |
| `wallpaper_state_path()` | `data_dir()/wallpaper.state`, where the wallpaper's dominant color and grid live. |
| `load_appearance()` | The file's config, or the default on any error. |
| `replace_file(path, text)` | Writes `text` to a temporary file beside `path`, syncs it and renames it over `path`. Creates the directory with `create_private_dir`. |
| `create_private_dir(dir)` | Creates `dir` and its missing parents with mode `0700`, as the XDG Base Directory specification asks. |
| `load_dominant()` | Reads `dominant` from `wallpaper.state`. |

The wallpaper each desktop shows, the user's collections, the writers of
the config files and the wallpaper's grid (`write_appearance`,
`write_double_click_titlebar`, `WallpaperState`, `WallpaperGrid`, `ini`) are not
part of the kit: they live in `ctshell`.

### Resolution

`resolve(&config, dominant, native_lights) -> Resolved` turns the config and
the wallpaper's dominant color into colors. `native_lights` is true where the
system draws its own traffic lights: each backend passes its `NATIVE_LIGHTS`,
true on macOS, where only the graphite accent changes them. `dominant` comes from the backend's `dominant()`: `load_dominant` on Linux, `None` on macOS, where WindowServer tints the windows. `palette(scheme)` returns the base
`ctdesign::Palette` of a scheme (`LIGHT`, `DARK` or `DARK_TINT`).
`palette_in(scheme, contrast)` adds the scheme's `ContrastPalette` with
Increase Contrast; `Resolved::palette()` is that of a resolved appearance.
`traffic::looks(style, standard, accent, dominant)` returns the three traffic
lights of a style ([Traffic-light geometry](#traffic-light-geometry)).

| `Resolved` field | What it holds |
|---|---|
| `scheme` | The `ColorScheme`. |
| `accent_colors` | The `AccentColors` of the accent in this scheme and contrast: every color it decides ([Accents](#accents)). The fields below are copies of its members. |
| `control_accent` | `NSColor.controlAccentColor`: the fill of controls (`ShapeStyle::Accent`). |
| `toggle_accent`, `ring_accent`, `toggle_accent_disabled` | The fill of a checkbox, radio, switch and slider that is on, of a determinate ring, and of a disabled switch. |
| `accent`, `on_accent` | The accent for selected rows and its ink: `NSColor.selectedContentBackgroundColor` (`selected_content`). With a color macOS has no name for, the ink stays light and the fill is darkened until it reaches 4.5:1 (rule 3). |
| `automatic_accent` | True without `accent`, `accent_color` or a wallpaper accent: an `Accent::Own` or `Accent::FromBackdrop` keeps its color. |
| `focus_ring` | `NSColor.keyboardFocusIndicatorColor`: translucent, opaque with `contrast`. A color macOS has no name for moves until it reaches 3:1 on the window with `contrast` (rule 7). |
| `link` | The accent moved until it reaches 4.5:1 on the window and on content. |
| `window_tint` | Tint color and amount, or `None`: the accent, or the wallpaper after `behind_window`. |
| `wallpaper_tinting` | `backdrop::WallpaperTinting` of the wallpaper behind a window (`chroma` and `lift`), or `None` when it is off. `Resolved::behind_window(color)` tints the `tint_parts` with that color (rule 4). |
| `tint_parts` | Copy of the config. |
| `traffic_lights` | The `TrafficLooks` of the user's `traffic_lights` style, in this scheme and contrast. On macOS the style is `standard`, or `accent` with the graphite accent. |
| `contrast`, `reduced_motion`, `scroll_bars`, `scroll_bar_click` | Copies of the config. |
| `reduce_transparency` | `AppearanceConfig::transparency_reduced()`: true with `reduce_transparency` or `contrast`. |
| `show_borders`, `differentiate_without_color`, `icon_style` | Copies of the config. |
| `icon_dark`, `icon_tint` | `IconStyle::dark` for `icon_tone` and the scheme, and `icon_color` or the accent. |
| `text_size` | `text_sizes.barrierkit`, or the preferred `text_size`. |
| `menu`, `menu_parent` | `MenuPalette` and the window color a menu sits on. `Resolved::menu_separator(panel_bg)` gives the separator over another background. |
| `sidebar` | `SidebarSurface`: `bg`, its `SidebarPalette` and `glass`. `glass` is a `SidebarGlass` with `base` (the tone of the glass at rest, tinted with the accent when the accent is the window color), `solid` (the tone of a window that is not active) and `chroma` (the share of the wallpaper's chroma, `GLASS.accent_share` of it under an accent) and is always set; on macOS the kit leaves it out with reduced transparency, on Linux the compositor draws its solid ([Glass](10-sidebar.md#glass)). |
| `toolgroup` | `ToolgroupSurface`: `bg` and its `ToolgroupPalette`. |
| `surfaces` | `Surfaces`: `window`, `titlebar_inactive`, `toolbar`, `toolbar_line`, `sunken`, `surface`, `raised`, `control`, `hover`, `line`, already tinted except `toolbar_line` and `control`. `line` is the separator color. |

The Dock, menu-glass and notification surfaces are not part of the kit:
`ctshell::resolve` builds them.

The rules `resolve` applies:

1. `reduce_transparency` or `contrast` picks the `_OPAQUE` variants of the
   shell, menu, sidebar and toolgroup colors. In macOS the two are separate
   switches and Increase contrast alone keeps the blur of every material
   ([macOS materials](../research/macos-materials.md)); how the shell surfaces
   change with it was not measured, so the kit keeps them solid.
2. A tint takes the chroma of the tint color into each surface, in OKLab, so
   a surface keeps its lightness (`backdrop::take_chroma`, as the wallpaper
   tint does). The amount is `WINDOW_TINT_ACCENT` (light, dark), times the
   strength factor, times the `LAYER_FACTOR_*` of that layer, times
   `ACCENT_CHROMA_GAIN` for an accent. A part left out of `tint_parts` stays
   neutral.
3. `on_accent` is always the light ink, as in macOS. A named accent selects
   with its measured `selected_content`, even where the ink does not reach
   4.5:1, as macOS does. A color macOS has no name for, where the ink does not
   reach 4.5:1 (`ON_ACCENT_MIN_CONTRAST`), is darkened just enough
   (WCAG 2.2 §1.4.3). Without Increase Contrast, controls keep `control_accent` as chosen.
4. Wallpaper tinting is on with `wallpaper_tinting` and a neutral
   `window_color`, with any accent (malaysia ADR 0065), unless
   `reduce_transparency` or `contrast` is on. It
   applies in dark schemes, and in light ones with
   `wallpaper_tinting_in_light`. Its `chroma` is `WALLPAPER_TINTING` (light,
   dark) and its `lift` is `WALLPAPER_TINTING_LIFT`, both times
   `tint_strength`. As in macOS 26, `WallpaperTinting::take` tints only the
   window background: it takes `chroma` of the wallpaper's OKLab chroma
   (`backdrop::take_chroma`) and moves its lightness `lift` of the way to
   `WALLPAPER_TINTING_TARGET` (`backdrop::lift`). The layers over a macOS
   window are translucent, so every opaque layer of `tint_parts` takes the
   window's OKLab shift as it is, without `LAYER_FACTOR_*`; a translucent one,
   like `line`, already shows it and stays. The sidebar takes its own,
   `WallpaperTinting::sidebar`: `WALLPAPER_TINTING_SIDEBAR` times the chroma
   and `WALLPAPER_TINTING_SIDEBAR_LIFT` times the lift. `sidebar.glass.base`
   and `sidebar.glass.solid` take it too, saturating towards the glass cap,
   when `tint_parts` has `sidebars`.
5. The accent is, in this order: the named `accent`; `accent_color`; with
   `wallpaper_accent`, the wallpaper's dominant color, graphite while it has
   none; else Multicolor, which is blue for the controls.
   `automatic_accent` lets an area keep its own only for Multicolor.
6. Menu hover takes `control_accent`, as macOS does, and `accent` with
   Increase Contrast or a color macOS has no name for. Sidebar selection takes
   the accent's `sidebar_selection` (`accent` for a color macOS has no name
   for); the shell's active tile takes `accent`.
7. The focus ring is the measured `focus_ring` of the accent: translucent
   (49.8%) in normal contrast, opaque with `contrast`. A color macOS has no
   name for takes the rule's ring at that alpha; a translucent ring can fall
   under the 3:1 non-text contrast of WCAG 2.2 §1.4.11 on a light or busy
   surface, so with `contrast` that ring moves until it reaches
   `ACCENT_MIN_CONTRAST_ON_WINDOW` on the window. The accent tint of the
   window does not change a translucent ring; it does move an opaque one.

### Accents

The accent picker of System Settings has nine choices: Multicolor and eight
named colors. `ctdesign::ACCENTS` lists the eight, in the order of the picker,
each with the colors it decides in four looks: `light`, `dark`,
`light_contrast` and `dark_contrast`. Every value is measured on macOS 27.2.1
with the accent set per process (`-AppleAccentColor`), never in the system
([measurements](../research/macos-control-metrics.md#accent-and-selection)).
Multicolor is no entry: with no `accent` the controls are blue and
`automatic_accent` is true, so an app keeps its own accent.
macOS has its own value for every accent in every look, so one color for light and dark is wrong.

`Accent::colors(dark, contrast)` returns the `AccentColors` of one look:

| Field | macOS | The kit draws with it |
|---|---|---|
| `control` | `controlAccentColor` | Controls (`Resolved::control_accent`), menu highlight, the ring of the chosen swatch |
| `selected_content` | `selectedContentBackgroundColor` | Selected rows of lists and tables (`Resolved::accent`) |
| `selected_text` | `selectedTextBackgroundColor` | Selected text |
| `focus_ring` | `keyboardFocusIndicatorColor` | The keyboard focus ring: translucent, opaque with Increase Contrast |
| `toggle`, `toggle_disabled` | the fill of a checkbox, radio, switch and slider that is on, and of a disabled switch | `Resolved::toggle_accent`, `toggle_accent_disabled` |
| `ring` | the arc of a determinate ring | `Resolved::ring_accent` |
| `pressed`, `pressed_toggle` | a pressed default button; a pressed checkbox or radio that is on | `PressedPalette` |
| `segment_disabled` | the chosen segment of a disabled segmented control | `DisabledPalette` |
| `sidebar_selection` | the selected item of a sidebar | `Resolved::sidebar.palette.selected_bg` |

Blue's entries point to the `accent` tokens of the themes, except
`selected_text`. The other seven are measured one by one.

Three things hold in macOS for every accent. Increase Contrast makes
`selected_content` equal to `control`. It darkens `control` until white text on
it reaches about 4.6:1. `selected_text` is the `control` over the window at 30%:
over white in light and over `#5a5a5a` in dark (`ACCENT_RULE.selected_text_*`).

A color macOS has no name for, from `accent_color` or the wallpaper, has only
its `control`. `ctappearance::accent::derived` gives the rest by the rule fitted
to the named accents: `selected_text` is exact, `selected_content` and
`focus_ring` are an OKLab shift (`OklchShift`: lightness scale and offset,
chroma scale, hue shift) that stays within 6 levels of every named accent
(`ACCENT_RULE`), and the fills of a toggle, a pressed control and a disabled
one mix the `control` toward black in light and toward white in dark by a
measured amount per look (`ACCENT_RULE.*_mix`). The ring and the sidebar selection are the `control`. With Increase
Contrast the `control` is first darkened until white text reaches 4.5:1
(`ON_ACCENT_MIN_CONTRAST`), as rule 3 above asks. An `accent_color`
that equals the light `control` of a named accent is that accent, so a
configuration written before accents had names keeps its look and gains the
dark and Increase Contrast values.

`ColorWell::accents(label, chosen)` is the picker. Its swatches are 24 wide, 12 apart,
in the `control` of the current appearance; the chosen one has a ring 1 away and
3 wide in the accent, and its name below in the secondary label color, as in
System Settings. `MULTICOLOR` are the 25 stops of the Multicolor swatch, 15° apart from the
top clockwise.

### Glass over a backdrop

The compositor draws the glass of the menus, the Dock and the notifications;
the colour it shows over a backdrop is the compositor's.

`menu::dark_ink_over(luma)`, with the panel's `Rgba::luma`, says whether its ink is dark: above
`MENU_DARK_INK_ABOVE` (0.4) it is, below it the ink is light. A light panel
over black has luma 0.48 and takes dark ink; a dark one has 0.17 and takes
light ink.

### Wallpaper behind a window

Each window takes the average color of the wallpaper behind it into the
parts of `tint_parts`, with the strength of `tint_strength` (malaysia ADR
0065). `ctshell::wallpaper_state::WallpaperGrid` does the same
from a grid of average colors:

1. `malaysia-wallpaper` builds it with `WallpaperGrid::from_rgba8(rgba8,
   width, height)`: `WALLPAPER_TINTING_GRID` cells per side and the image's
   `aspect`. It writes it to `wallpaper.state` next to `dominant`.
2. The compositor reads it with `ctshell::wallpaper_state::load_wallpaper_state()` and takes
   `grid_for(desktop)`, the grid of the window's desktop. `grid.behind(output,
   window)` averages the cells behind the window rectangle, weighted by area,
   with the wallpaper scaled to cover the output.
3. The compositor sends that color to the window with the `wallpaper` event of
   `limitless_focus_surface_v1` (version 3).
4. The kit keeps one `Resolved` per window: the global one passed through
   `behind_window(color)`. It recomputes it when the appearance changes and,
   when the event brings a new color, fades to it over `DURATION_BASE` with a
   smoothstep, one step per frame callback. Reduce motion swaps it at once.

### Watching

On Linux, `watch::AppearanceWatch::new()` watches `config_dir()` and `data_dir()` with
inotify. It is a file descriptor (`AsFd`) for an event loop; `drain()` returns
what changed as `AppearanceEvent`s:

| Event | File |
|---|---|
| `Appearance` | `appearance.domain` |
| `Wallpaper` | `wallpaper.state` |
| `Defaults(name)` | any other `.domain` in the config folder or in a folder added with `watch_app_folder(path)`; `name` is its file name, `None` after a lost event |

If a watched folder is deleted or moved, `drain()` creates it again and watches it again.
The kit's runner adds the settings folder of each app ([13](13-app.md#settings-and-restoration)).

`AppearanceEvent::restyles()` is true for `Appearance` and `Wallpaper`. The kit's runner already
uses it; an app needs it only with its own event loop.

### Window behavior

`window::read_window_behavior()` reads `config_dir()/window.domain` into a
`WindowBehavior`:

| Key | Type | Values | Default |
|---|---|---|---|
| `double_click_titlebar` | `DoubleClickAction` | `fill`, `minimize`, `zoom`, `none` | `zoom` |
| `green_button` | `GreenButtonAction` | `focus` (also `fullscreen`), `zoom`, `none` | `focus` |

`green_action(action, fixed_width)` and `double_click_action(action, zoomable)`
turn them into a `TitlebarAction`: `Focus`, `Maximize`, `Minimize` or `None`.
A fixed-width window maximizes instead of entering focus mode; a double click
never enters focus mode. The titlebar uses them ([9](09-titlebars.md)).

`ctshell::write::write_double_click_titlebar(path, action)` rewrites only
`double_click_titlebar` in that file and keeps the compositor's other keys.
System Settings uses it.

### Traffic-light geometry

`ctappearance::traffic` holds the geometry and look of the close, minimize and
zoom lights, shared by the kit and the compositor:

| Item | What it does |
|---|---|
| `inset(bar_height)` | Distance of the lights from the left edge of a bar: `TITLEBAR.buttons.inset` (9) in the 32 px bar and `inset_compact` (12) in the `TITLEBAR_CLIENT_HEIGHT` (40) bar, as measured on macOS. The lights stay centred vertically: 9 and 13 from the top. |
| `button_rect(index) -> (x, y, size)` | Rectangle of light `index` in a server-side titlebar. |
| `TrafficInput` | `focused`, `group_hovered`, `pressed`, `zoom_supported`, `fullscreen` (minimize is disabled). |
| `visual(looks, input) -> [ButtonVisual; 3]` | The fill and ring stops, the glyph color, the scale and the dodge of each light for that input. |
| `ButtonVisual` | `fill` (4 stops, top to bottom), `ring` (3 stops), `glyph` (`None` without hover), `scale` and `dodge` (1.0 and 0.0 unless pressed), `lit` (only a lit light has a halo). |
| `looks(style, standard, accent, dominant) -> TrafficLooks` | The `standard` look as it is, or recolored with the tone that `accent` or `wallpaper` gives. |
| `Glyph` | `Close`, `Minimize`, `ZoomEnter`, `ZoomExit` (full screen) and `Plus`; `Glyph::of(index, fixed_width, fullscreen)` picks the one of a light. |
| `rounded(triangle) -> [Corner; 3]` | The corners of a zoom triangle rounded on `TRAFFIC_GLYPHS.zoom_corner`. |
| `TrafficPointer` | Pointer state machine: `on_group_enter`, `on_button_enter`, `on_leave_button`, `on_press`, `on_release` (returns the clicked light), `on_leave`, `hovered`, `pressed_visual`. |

```rust
// ✗ geometry computed again
let x = 8.0 + i as f64 * (12.0 + 8.0);
// ✓ the shared function
let (x, y, d) = ctappearance::traffic::button_rect(i);
```

### Corners

`ctappearance::corner` holds the radius of a nested corner, with the measurements in [macOS corners](../research/macos-corners.md). The CPU reference of a rounded corner (`edge`, `coverage` and `tile`, the mask to compare with a capture) is `ctshell::corner`. A corner has a nominal `radius`, a `smoothing` (0 is the circle, `CORNER_SMOOTHING` the continuous curve of `cornerCurve = .continuous`):

| Item | What it does |
|---|---|
| `concentric(container, inset_x, inset_y, minimum) -> f32` | The radius of a nested corner (`NSViewCornerRadius.containerConcentric`, SwiftUI `ConcentricRectangle`): the container's radius minus the smaller inset, `minimum` outside the container's corner region (`CORNER_CONCENTRIC_REGION`). |

Draw a window with `CORNER_WINDOW.fitted` (16.8), not its `radius` (16, the API's): the capture of a window is a continuous corner of the larger radius. The other elements have a `CornerShape` each (section [Windows and titlebars](#windows-and-titlebars)). The parity check, with its tolerance, is in [macOS corners](../research/macos-corners.md#9-parity).

```rust
// ✗ the API radius for the silhouette
let radius = WINDOW_CORNER.titlebar as f32;
// ✓ the measured silhouette
let radius = ctdesign::CORNER_WINDOW.fitted;
```

The kit draws every `CornerStyle::Continuous` shape through one function, `style::continuous`, with `CORNER_SMOOTHING`; no shape holds its own number. That smoothing, 0.745, is what the window server draws, not the 0.61 of a CPU render. A control is continuous where its layer in macOS is (push, pop-up, segmented, text field, combo box, checkbox, group box, tab view, sidebar item, rows, cards, sheet) and circular where it is not or nobody measured it. A text field and a combo box take their radius from `ControlSize` (4, 5, 6, 7, 9) and the combo button 2.5, 3.5, 4.5, 5.5, 6.5. A `Sheet` is `CORNER_SHEET.fitted` and an `Alert` `CORNER_ALERT.fitted`. A shape nested in a rounded one takes `style::concentric(outer, inset)` unless its radius was measured. The table of every radius, the Skia tolerance and the parity tests are in [macOS corners](../research/macos-corners.md#12-the-kit).

### Backdrop colors

`ctappearance::backdrop` derives colors from an image, for tinted backdrops
([15](15-backdrops-and-media.md)) and for the wallpaper's dominant color:

| Item | What it does |
|---|---|
| `palette_from_pixels(rgba8) -> Option<ImagePalette>` | Three representative colors (`colors`) and the most vivid one (`vivid`), by k-means in OKLab. |
| `dominant_from_pixels(rgba8) -> Option<Rgba>` | The dominant chromatic color, with lightness kept inside `DOMINANT_LIGHTNESS`. `None` for a grey image. |
| `Backdrop` | Three gradient `layers` and a `base`. `from_colors`, `solid`, `mix`, `average`, `ink`, `highlight(color)`, `highlights`. |
| `ink_on(background) -> Rgba` | The light or dark ink with more contrast on that background. |
| `Oklab` | A color in OKLab: `from_rgba`, `to_rgba`. |

### Language

`ctappearance::language` finds the language the user asked for
([17](17-languages.md)):

| Function | What it does |
|---|---|
| `read_language(path)` | The `language = "…"` of a `.domain` file; an empty value is `None`. |
| `system_language()` | `read_language` of `config_dir()/language.domain`. |
| `requested_languages(app_language, preferred)` | The app's language, else the system's, else what `preferred` returns. The kit passes its backend's list ([17](17-languages.md#how-the-language-is-chosen)). |
| `locale_languages()` | `LANGUAGE` followed by the first of `LC_ALL`, `LC_MESSAGES`, `LANG`, as tags such as `es-MX`. The `C` locale requests nothing. |

### Directories

`ctappearance::xdg` follows the XDG Base Directory specification and ignores
relative paths:

| Function | Returns |
|---|---|
| `config_home()` | `$XDG_CONFIG_HOME` or `~/.config` |
| `data_home()` | `$XDG_DATA_HOME` or `~/.local/share` |
| `data_dirs()` | `$XDG_DATA_DIRS` or `/usr/local/share` and `/usr/share` |

`ctshell::ini` reads and edits the INI files that GTK 3 (`settings.ini`)
and qt5ct and qt6ct read, and keeps every other line:

| Function | Does |
|---|---|
| `value(ini, section, key)` | The value of `key` in `[section]`, or `None` |
| `set(ini, section, key, Some(value))` | Sets the key in place, adding the section if missing |
| `set(ini, section, key, None)` | Removes the key |

## Tokens: `ctdesign`

`ctdesign` is Tengen in Rust. `build.rs` reads `tengen/tokens.json` and
`tengen/components.json` and writes one constant per token into
`$OUT_DIR/tengen.rs`. The struct of each constant is in `src/lib.rs`. An app
imports them from `ctdesign`; the prelude re-exports the type and spacing
tokens.

### Adding a token

A color, size or duration never goes into `bk`. It goes into Tengen:

1. Add the key: under its component in `components.json`, or as a base value
   in `tokens.json`. A color per theme goes under `themes.light` and
   `themes.dark`; `themes.dark-tint` holds only the colors that differ from
   dark.
2. Add its field or constant and regenerate `docs/barrierkit/tengen.css`, as
   [Tengen](tengen.md#steps-to-add-a-constant) says.
3. Use it: `SPLIT_VIEW.key_step`.
4. Add its row to the [glossary](20-glossary.md).
5. Run `./dev.sh check`.

### Token types

| Type | What it is |
|---|---|
| `Rgba` | sRGB color with straight alpha, channels from 0 to 1. `TRANSPARENT`, `rgb8`, `rgba8`, `to_rgba8`, `premultiplied`, `mix` (keeps its own alpha), `blend` (mixes with alpha, premultiplied), `darken`, `lighten`, `to_linear`, `from_linear`, `luma` (Rec. 709 of the stored channels, `Rgba::LUMA`), `relative_luminance`, `contrast_ratio`, `to_hsl`, `from_hsl`. |
| `Font` | `family`, `size`, `line_height` (pixels) and `weight`. |
| `Palette` | Base colors of a theme: `titlebar_bg`, `hairline`, `inner_line`, `panel_inner_line`, `outer_border`, `title`, `row_title`, `text`, `ink_strong`, `ink_muted`, `ink_faint`, `line`, `line_strong`, `separator`, `accent`, `selected_content`, `accent_toggle`, `control`, `control_disabled`, `accent_inactive`, `on_accent`, `danger`, `scrim`, `selected_control`, `card_border`, `system_fill`, `text_background`, `separator_strong`, `selected_content_inactive`, `combo_button`, `segment_divider`, `accent_ring`, `accent_toggle_disabled`. |
| `ContrastPalette` | The Increase Contrast colors of a theme: `ink`, `ink_muted`, `ink_faint`, `separator`, `line_strong`, `bg_control`, `bg_control_disabled`, `combo_button`, `system_fill`, `text_background`, `accent`, `selected_content`, `accent_toggle`, `accent_toggle_disabled`, `accent_ring`, `separator_strong` and `focus_ring`; `Palette::contrasted` takes all but `focus_ring`; `CONTRAST_LIGHT`, `CONTRAST_DARK`, `CONTRAST_DARK_TINT`. |
| `DisabledPalette` | The fixed fills of disabled controls, measured from AppKit: `off`, `on`, `slider_fill`, `switch_off`, `stepper_chevron`, `segment` and `segment_label`; `DISABLED_LIGHT`, `DISABLED_DARK`, `DISABLED_DARK_TINT` and the `DISABLED_CONTRAST_*` set under Increase Contrast. |
| `FrameLines` | The window's frame lines measured on macOS 27.2.1: `outer`, `inner`, `outer_inactive`, `inner_inactive`; `FRAME_LINES_*` and `FRAME_LINES_CONTRAST_*` ([9](09-titlebars.md#frame-lines-outside-malaysia)). |
| `PressedPalette` | The fills of pressed controls: `bezel`, `accent`, `toggle_accent` and `off`; `PRESSED_*` and `PRESSED_CONTRAST_*`. |
| `BezelPalette` | The square, textured and inline bezels of `ButtonStyle` and their pressed fills; `BEZEL_*` and `BEZEL_CONTRAST_*`. |
| `GaugeContrast` | `ring_track`, `level_track` and `level_border` of the gauges under Increase Contrast; `GAUGE_CONTRAST_*`. |
| `RelevancyPalette` | The `fill` behind the lines of a relevancy indicator and its `line`, measured from AppKit; `RELEVANCY_*` and `RELEVANCY_CONTRAST_*`. Its track is `RELEVANCY_TRACK_*`. |
| `CalendarPalette` | The card of a graphical date picker: `background`, `border`, `border_width`, `edge` (the line along its bottom) and `separator` (under the weekdays); `CALENDAR_*` and `CALENDAR_CONTRAST_*`. |
| `FocusPair` | A color for the focused window and one for the unfocused. |
| `PanelLine` | Inner line of a focused panel, menu or dialog: `sides`, `edges` (top and bottom) and the `glow` under the edges. |
| `TrafficLooks` | The traffic lights of a scheme: `close`, `minimize`, `zoom`, `inactive` (`TrafficLook`: `base`, `fill`, `ring`, `glyph`), the `halo` (`TrafficHalo`: `color`, `blur`, `dy`) and the `backdrop` that a pressed light brightens against. `TRAFFIC_LIGHTS_*` and `TRAFFIC_LIGHTS_CONTRAST_*`. |
| `ShellPalette` | Menu bar and Dock: `bar`, `full_screen_bar`, `dock`, `text`, `full_screen_text`, `tile`, `tile_active`, `tile_text_active`. Its `_OPAQUE` twin is what macOS 27.2.1 shows under Reduce Transparency: a solid menu bar (`#dadada` light, `#202020` dark), a Dock the shell leaves clear, which the compositor fills from its blurred backdrop with `DOCK_REDUCED_MIX_DARK` or `DOCK_REDUCED_MIX_LIGHT`; dark tint borrows the dark values, not measured. Over a full screen window the menu bar is black with white text in light and dark alike. |
| `MenuPalette` | Colors and metrics of a menu: background, padding, item size, inks, inks over glass, hover, separator, check mark, header and search field. |
| `SidebarPalette` | Sidebar inks: item, icon, selection, inactive selection, section, section chevron, count, line. |
| `ToolgroupPalette` | Toolbar group: `separator`, `rim`. |
| `ShadowLayer` | `blur`, `y_offset`, `opacity`, `color`. |
| `MaterialThickness` | `opacity` and `blur` of one material thickness. |
| `ShadowStyle` | `ambient` and `contact` layers. |
| `BoxShadow` | One blurred box moved down, measured on macOS 27.2.1: `sigma`, `y_offset` and `opacity`, in points. |
| `WindowShadow` | The `BoxShadow` of the `main` window and of the others (`inactive`); `WINDOW_SHADOW_*`. |
| `WindowCorner` | Window radii (`titlebar`, `unified_compact`, `unified`, `utility`; all 16), curve `expansion` and superellipse `exponent`. |
| `CornerShape` | `radius` (the API's or the design value), `fitted` (the radius that draws the measured silhouette) and `smoothing` of one element. |
| `CornerControls` | The corner radius of each control at mini, small, regular, large and extra large: `push`, `circular`, `help`, `text_field`, `popup`, `combo_button`, `checkbox`, `radio`, `segmented`, `segmented_square`, `slider_track`, `slider_knob`, `progress_bar`. |
| `WindowStyle` | `corner_radius` and `superellipse_exponent` of a dialog or pop-up. |
| `WindowResize` | Width of the resize band at an `edge` and a `corner`. |
| `Titlebar` | Server-side titlebar: `thickness`, `buttons`, `font`. |
| `TitlebarButtons` | `order` of the three lights, `diameter`, `spacing`, `inset` (from the left of the 32 px bar), `inset_compact` (from the left of the `TITLEBAR_CLIENT_HEIGHT` bar). |
| `Button` | One traffic light: its `kind`. |
| `ButtonKind` | `Close`, `Minimize`, `Maximize`. |
| `TrafficGlyphs` | Glyph geometry: `stroke`, `zoom_corner`, `close`, `minimize`, `zoom`, `zoom_exit`, `plus`. |
| `Segment`, `Triangle` | A line from `a` to `b`; three points. |
| `DoubleClick` | `interval_ms` and pointer `slop` of a double click. |
| `SettingsStrength` | Part of `SettingsMetrics`: the tint-strength scale. |
| `*Metrics` | Sizes of one component; see the tables below. |

### Spacing

| Constant | Value |
|---|---|
| `SPACE_1`, `SPACE_2`, `SPACE_3`, `SPACE_4` | 4, 8, 12, 16 |
| `STACK_COLUMN_GAPS` | The gap in a `VStack` between a view of one kind and the next, 5 × 5 (above, below) for text, symbol, label, checkbox and any other control, read from SwiftUI; `HStack` is always `SPACE_2` |
| `STACK_TEXT_SIZES`, `STACK_TEXT_ABOVE`, `STACK_TEXT_BELOW` | What a text of each size adds to the gap under it and over it beside a view that is not a text (`.largeTitle` 8 and 5, `.title` 5 and 3, `.title2` 3 and 2, `.title3` 1 and 0), read from SwiftUI on macOS 27.2 |
| `HAIRLINE` | 1, the width of a separator |

### Type

| Constant | Size / line height | Weight | SwiftUI |
|---|---|---|---|
| `LARGE_TITLE` | 26 / 31, pitch 32 | 400 | `Font.TextStyle.largeTitle` |
| `TITLE` | 22 / 26 | 400 | `.title` |
| `TITLE_2` | 17 / 21, pitch 22 | 400 | `.title2` |
| `HEADLINE` | 13 / 16 | 700 | `.headline` |
| `BODY` | 13 / 16 | 400 | `.body` |
| `CALLOUT` | 12 / 15 | 400 | `.callout` |
| `CAPTION` | 11 / 14 | 500 | the kit's own, between `.subheadline` and `.caption` |
| `TITLE_3` | 15 / 19, pitch 20 | 400 | `.title3` |
| `SUBHEADLINE` | 11 / 14 | 400 | `.subheadline` |
| `FOOTNOTE` | 10 / 13 | 400 | `.footnote` and `.caption` |
| `CAPTION_2` | 10 / 13 | 500 | `.caption2` |
| `MONO` | 13 / 16 | 400 | `Font.monospaced()` |
| `TOOLBAR_TITLE` | 15 / 16 | 600 | the window title in a unified toolbar; the line is what centers its glyphs where AppKit draws them (ink rows 19–31 in a 52 px bar) |
| `ABOUT_NAME` | 22 / 26 | 650 | the app name of `AboutView` |

The line is the height of a SwiftUI `Text` on macOS 27.2 (`fittingSize`):
13 pt is 16 high, 12 pt 15, 15 pt 19, 17 pt 21, 26 pt 31, 22 pt 26, 11 pt 14 and 10 pt 13. Sizes and
weights are `NSFont.preferredFont(forTextStyle:)` on macOS 27.2. A control's text is centered in its box, so the line height only matters where a text sets the height of a row.
A wrapped `Text` advances each line by the style's `line_pitch`: a point more than
the line in `.largeTitle`, `.title2` and `.title3`, as SwiftUI's (five lines of
`.title3` are 99 high), while one line keeps the line height. `glyph_lift` raises
the glyphs in their line where Skia sets them lower than CoreText: 1 in `TITLE`,
`TITLE_2` and `FOOTNOTE`.

All name Adwaita Sans and `MONO` names Geist Mono; text shows the system's
faces instead ([Fonts](#fonts)). `SANS_FAMILIES` is the fallback list after the
system's sans (Adwaita Sans, Inter,
Noto Sans CJK SC, system-ui, sans-serif). `TEXT_LINE_HEIGHT` (1.3) is the
factor that turns a font size into the height of one line when
the kit measures text without laying it out.

### Motion

| Constant | Value |
|---|---|
| `DURATION_FAST_MS`, `DURATION_BASE`, `DURATION_SLOW_MS` | 120, 250, 420 ms |
| `NAVIGATION_PARALLAX`, `NAVIGATION_DIM` | 0 and 0: the page below a push stays and is not dimmed, as in SwiftUI on macOS (UIKit moves it 0.3 of the width and lays a black of 0.13 over it) |
| `SCROLL_POCKET_BLUR`, `SCROLL_POCKET_SCALE_*`, `SCROLL_POCKET_OFFSET_*` | 3.4 pt, and the tone `scale * content + offset` (0 to 1 units) of a scroll pocket: 0.5 and 0.5349 in light, 0.4 and 0.0976 in dark; fitted to the pixels of macOS 27.2.1 ([Shader needs](../research/shader-needs.md)) |
| `SCROLL_EDGE` | The native macOS looks: a soft edge shows the material at `fade_whole` (0.6) and `fade_tail` (0) over `fade_stops`, as the SwiftUI window over a red row shows it at half; the full-screen sidebar pocket runs `pocket_overrun` (10 pt) past its bottom, ramps over `pocket_ramp` (30 pt), veils from `pocket_veil_start` at `pocket_veil` (0.85) and captures at `backdrop_scale` (0.5); under an `OnHover` bar the window color lies over the detail at `detail_veil` (0.56: white reads 130/255, macOS 27.2) |
| `DURATION_LIST_ROW_MS` | 248 ms: rows of a SwiftUI `List` inserted, removed or moved, measured on macOS ([containers](../research/macos-motion-containers.md#rows-selection-outline)) |
| `SPRING_SHEET_MS`, `SPRING_PUSH_MS` | 344, 503 ms: the perceptual duration of a critically damped spring (`bounce` 0) of a sheet and its detents and the pill of a tab strip (`ω0` 18.3), a push and pop (`ω0` 12.5, SwiftUI on macOS) |
| `DESKTOP_SWITCH_OMEGA`, `DESKTOP_SWITCH_DAMPING`, `DESKTOP_GAP` | 23 rad/s, 1.72, 64 pt: the overdamped spring (`ω0`, `ζ`) the compositor moves the Desktops with on ctrl+Left and ctrl+Right, and the gap between two Desktops ([macOS measurements](../research/macos-measurements-2026-11-26.md#3-animations)) |
| `DESKTOP_GAP_COLOR` | `Rgba` | Opaque black: the band between two Desktops during the slide. Observed on macOS on 2026-11-26, not measured |
| `DESKTOP_BACKGROUND` | `Rgba` | Opaque `#19191f`: what a Desktop with no wallpaper shows. Not from macOS; a placeholder until the wallpaper |
| `CURSOR_FALLBACK_SIZE`, `CURSOR_FALLBACK_COLOR` | `i32`, `Rgba` | 16 pt and opaque white: the plain square the compositor draws when it has no cursor image. Not from macOS; a placeholder until a cursor theme is loaded |

### Materials

`MATERIAL: MaterialMetrics` holds one `MaterialThickness` per
`styles::Thickness`. A `ShapeStyle::Material` paints the glass tint of its
context (the window color, or the `Backdrop` base) at `opacity`; the kit blurs
nothing, and `blur` is for the compositor. With Reduce Transparency the tint is
opaque.

| Field | `opacity` | `blur` |
|---|---|---|
| `ultra_thin` | 0.35 | 12 |
| `thin` | 0.5 | 20 |
| `regular` | 0.65 | 28 (`MEDIA.material_blur`) |
| `thick` | 0.8 | 36 |
| `ultra_thick` | 0.92 | 44 |

### Window materials

`ctappearance::material::Material` names the 14 materials of
`NSVisualEffectView.Material`. Their looks (blur, saturation, veil, cap, floor,
gain and bias, with `MATERIAL_<NAME>_LIGHT` and `_DARK`, `MaterialSet`,
`MaterialLook`, `looks` and `over`) belong to the desktop and live in `ctshell`;
the measurements are in
[research](../research/macos-materials.md#10-materials-in-windows-measured-2026-11-22).

### Liquid Glass

The compositor draws the glass a window asks for from `LIQUID_GLASS_*`
([research](../research/macos-liquid-glass.md#6-the-model) sections 4 to 6).

| Constant | Type | Value |
|---|---|---|
| `LIQUID_GLASS_REGULAR_LIGHT`, `_REGULAR_DARK`, `_CLEAR_LIGHT`, `_CLEAR_DARK` | `GlassSet` | One `GlassLook` per state (`active`, `inactive`, `reduced`, `increased_contrast`, `reduced_contrast`), the `GlassRim` table and the `GlassScale` size rules |
| `LIQUID_GLASS_TINT_REGULAR_LIGHT`, `_REGULAR_DARK`, `_CLEAR_LIGHT`, `_CLEAR_DARK` | `GlassTint` | The knots of the Liquid Glass slider |
| `RIM_ANGLE_BIN`, `RIM_START`, `RIM_FINE_BINS`, `RIM_FINE_STEP`, `RIM_COARSE_STEP`, `RIM_SHADOW_FROM`, `RIM_REFERENCE` | `f32`, `usize` | The `GlassRim` tables' layout: 7.5° angle bins; 24 distance bins of 0.5 pt from −8, then 2 pt ones; the shadow from 1.75 pt out, measured on a 200 px circle |
| `LIQUID_GLASS_LENS` | `GlassLens` | The lens profile, 0.831 and 3.462 |
| `LIQUID_GLASS_BLUR_CAP` | `f32` | The largest blur sigma, 28 px |
| `LIQUID_GLASS_UNION` | `f32` | The smooth union's `k` as a share of the spacing, 0.8 |
| `LIQUID_GLASS_SHADOW_OFFSET` | `[f32; 2]` | The outer shadow's offset, (0, 8) |
| `LIQUID_GLASS_SHADOW_COLOR_REGULAR`, `_CLEAR` | `Rgba` | The outer shadow's colour, black at 0.3 for regular and 0.1 for clear (`ShadowColorMatrixFillColor`) |

`GlassSet::adapted` applies the size rules, measured on the active look, to that look
and the rim and keeps the other looks as measured; `GlassLook::adapted` does it for one
look and drops the tone delta of a shape too small to blur (64 pt and under), `GlassRim::adapted` weakens the shadow part
of the rim by the shadow-opacity rule, `GlassLook::lens_offset`
gives the lens's displacement, `GlassRim::levels` the rim and `smooth_union`
joins two shapes: the CPU reference a shader is checked against.

### Colors

| Constants | Type | What they are |
|---|---|---|
| `LIGHT`, `DARK`, `DARK_TINT` | `Palette` | Base palette of each theme. |
| `BG_WINDOW_LIGHT`, `BG_WINDOW_DARK`, `BG_WINDOW_DARK_TINT` | `Rgba` | Window background. |
| `BG_SURFACE_LIGHT`, `BG_SURFACE_DARK`, `BG_SURFACE_DARK_TINT` | `Rgba` | Content and group background. |
| `BG_SUNKEN_LIGHT`, `BG_SUNKEN_DARK`, `BG_SUNKEN_DARK_TINT` | `Rgba` | Sunken background. |
| `BG_RAISED_LIGHT`, `BG_RAISED_DARK`, `BG_RAISED_DARK_TINT` | `Rgba` | Raised background (menus). |
| `BG_HOVER_LIGHT`, `BG_HOVER_DARK`, `BG_HOVER_DARK_TINT` | `Rgba` | Control face under the pointer. |
| `LAYER_FACTOR_BG_SUNKEN`, `LAYER_FACTOR_SURFACE`, `LAYER_FACTOR_RAISED`, `LAYER_FACTOR_CONTROL`, `LAYER_FACTOR_LINE` | `f32` | Share of the window tint each layer takes: 1.4, 1, 0.6, 1.2, 1.2. |
| `WINDOW_TINT_ACCENT` | `[f32; 2]` | Accent tint amount in light and dark. |
| `ACCENT_CHROMA_GAIN` | `f32` | Gain (2.5) of the accent's chroma share, so the chroma-only tint looks as strong as the old sRGB mix did. |
| `WALLPAPER_TINTING`, `WALLPAPER_TINTING_LIFT`, `WALLPAPER_TINTING_TARGET`, `WALLPAPER_TINTING_SIDEBAR`, `WALLPAPER_TINTING_SIDEBAR_LIFT` | `[f32; 2]`, `[f32; 2]`, `f32`, `f32`, `f32` | Share of the wallpaper's OKLab chroma a window takes in light and dark (0.2, 0.15), and share of the way its lightness moves to the target (0, 0.14), measured on macOS 26 (malaysia ADR 0065); that target, L 0.43; the sidebar's share of the chroma (1.8 times) and of the lift (0.5 times). |
| `TINT_STRENGTH` | `[f32; 4]` | Factor of each `TintStrength`: 0.5, 1, 1.5, 2. |
| `ACCENT_MIN_CONTRAST_ON_WINDOW`, `ON_ACCENT_MIN_CONTRAST` | `f32` | 3 and 4.5: contrast of the accent on the window and of ink on the accent. |
| `DOMINANT_LIGHTNESS`, `DOMINANT_MIN_CHROMA` | `[f32; 2]`, `f32` | Lightness range and minimum chroma of a wallpaper's dominant color. |
| `ACCENTS` | `[Accent; 8]` | The named accents with their colors in four looks ([Accents](#accents)); blue, purple, pink, red, orange, yellow, green, graphite. The keyboard focus ring is each one's `focus_ring`. |
| `ACCENT_SWATCHES` | `[(&str, Rgba); 8]` | The name and light `control` of each accent. |
| `TAG_COLORS`, `TAG_COLORS_DARK` | `[Rgba; 7]` | Finder's tag dots: red, orange, yellow, green, blue, purple, gray. Dark measured on Finder 27's Settings ▸ Tags; light is each light system color moved 22 % toward white, as the dark dots are (not measured). |
| `ACCENT_RULE` | `AccentRule` | The fitted rule for an accent without a name ([Accents](#accents)). |
| `MULTICOLOR` | `[Rgba; 25]` | The stops of the Multicolor swatch, from the top clockwise, measured on System Settings; the last is the first. |
| `LEVEL_INDICATOR_COLORS`, `LEVEL_INDICATOR_COLORS_DARK`, `LEVEL_INDICATOR_COLORS_CONTRAST`, `LEVEL_INDICATOR_COLORS_CONTRAST_DARK` | `[Rgba; 3]` | Normal, warning and critical colors of a level indicator, in light, dark and Increase Contrast. |
| `SHELL_LIGHT`, `SHELL_LIGHT_OPAQUE`, `SHELL_DARK`, `SHELL_DARK_OPAQUE`, `SHELL_DARK_TINT`, `SHELL_DARK_TINT_OPAQUE` | `ShellPalette` | Menu bar and Dock, translucent and opaque. |
| `THEME_SHADOW_OPACITY` | `f32` | Shadow opacity of a shell's theme. |
| `MENU_LIGHT`, `MENU_LIGHT_OPAQUE`, `MENU_DARK`, `MENU_DARK_OPAQUE`, `MENU_DARK_TINT`, `MENU_DARK_TINT_OPAQUE` | `MenuPalette` | Menus, translucent and opaque. |
| `SIDEBAR_LIGHT`, `SIDEBAR_LIGHT_OPAQUE`, `SIDEBAR_DARK`, `SIDEBAR_DARK_OPAQUE`, `SIDEBAR_DARK_TINT`, `SIDEBAR_DARK_TINT_OPAQUE` | `Rgba` | Sidebar background, measured on macOS 27: `#ededed` in light and `#262626` in dark; the `_OPAQUE` ones are the same with Reduce Transparency on: `#f7f7f7` in light and `#141414` in dark. |
| `TOOLBAR_BG_LIGHT`, `TOOLBAR_BG_DARK`, `TOOLBAR_BG_DARK_TINT` | `Rgba` | Background of the unified title bar beside a sidebar (`Surfaces::toolbar`): `#ffffff` in light and `#262626` in dark. |
| `TOOLBAR_LINE_LIGHT`, `TOOLBAR_LINE_DARK`, `TOOLBAR_LINE_DARK_TINT` | `Rgba` | The 1 px line under that bar (`Surfaces::toolbar_line`): `#0000001a` in light and `#ffffff13` in dark. |
| `SIDEBAR_GLASS_BASE_LIGHT`, `SIDEBAR_GLASS_BASE_DARK`, `SIDEBAR_GLASS_BASE_DARK_TINT` | `Rgba` | Tone of the sidebar glass at rest: a gray `#202020` in dark (L 0.245 in OKLab) and `#e5e7e8` in light (L 0.927), a little darker than the `#ebedee` measured on macOS so that the tint shows; dark tint is an estimate. |
| `SIDEBAR_GLASS_SOLID_LIGHT`, `SIDEBAR_GLASS_SOLID_DARK`, `SIDEBAR_GLASS_SOLID_DARK_TINT` | `Rgba` | Tone of the sidebar glass when its window is not active. Light is `#f1f2f3`, measured; dark is the tone at rest. |
| `SIDEBAR_PALETTE_LIGHT`, `SIDEBAR_PALETTE_DARK`, `SIDEBAR_PALETTE_DARK_TINT` | `SidebarPalette` | Sidebar inks per theme: the selection (`#0270f5` in light, `#007aff` in dark) and the rest. |
| `TOOLGROUP_BG_LIGHT`, `TOOLGROUP_BG_LIGHT_OPAQUE`, `TOOLGROUP_BG_DARK`, `TOOLGROUP_BG_DARK_OPAQUE`, `TOOLGROUP_BG_DARK_TINT`, `TOOLGROUP_BG_DARK_TINT_OPAQUE` | `Rgba` | Toolbar group background; with Reduce Transparency (`_OPAQUE`): `#ffffff` in light and `#333333` in dark, measured on macOS 27. |
| `TOOLGROUP_PALETTE_LIGHT`, `TOOLGROUP_PALETTE_DARK`, `TOOLGROUP_PALETTE_DARK_TINT` | `ToolgroupPalette` | Toolbar group lines per theme. |
| `RING_TRACK_*`, `BAR_TRACK_*`, `LEVEL_TRACK_*`, `LEVEL_BORDER_*`, `SEARCH_CLEAR_*`, `TOKEN_FILL_*`, `DISCLOSURE_TRIANGLE_*`, `DATE_FIELD_*`, `DATE_FIELD_BORDER_*`, `STEPPER_DIVIDER_*` | `Rgba` | One control's color per theme, read by its style; the last five have `_CONTRAST_*` twins. |
| `TABLE_HEADER_SORTED_*`, `TABLE_HEADER_LINE_*` | `Rgba` | A `Table` header's sorted title and the second hairline of the line under it, per theme, as Finder's list view. |

`MENU_*_OPAQUE` are their translucent twins painted over the theme's window
background; `SHELL_*_OPAQUE`, `SIDEBAR_*_OPAQUE` and `TOOLGROUP_BG_*_OPAQUE`
are the colors measured with Reduce Transparency. `resolve` picks them for
`reduce_transparency` or `contrast`.

### Windows and titlebars

| Constant | Type | Read by |
|---|---|---|
| `WINDOW_MIN_SIZE`, `WINDOW_DEFAULT_SIZE` | `(u32, u32)` | 480 × 360, which an app passes to `.min_size(Some(..))`, and 640 × 420, the default `WindowOptions::size` ([8](08-windows.md)) |
| `WINDOW_CORNER` | `WindowCorner` | `style::panel_edges` (`expansion`), the compositor |
| `CORNER_WINDOW`, `CORNER_SHEET`, `CORNER_ALERT`, `CORNER_MENU`, `CORNER_TOOLTIP` | `CornerShape` | The kit and the compositor: the measured radius and curve of each element |
| `CORNER_CONTROLS` | `CornerControls` | The radii of the controls by size, read from the API |
| `CORNER_SMOOTHING`, `CORNER_CONCENTRIC_REGION` | `f32` | `style::continuous` and `ctappearance::corner::concentric`: the smoothing of the continuous curve (0.745) and the width of the concentric region as a share of the container's radius (1.0) |
| `WINDOW_RESIZE` | `WindowResize` | `platform` |
| `WINDOW_CASCADE_STEP` | `i32` | The compositor: 29 pt, right and down, from the window in front to a new window. Measured on macOS on 2026-11-25 with two windows of the same app (Finder 700 × 600, TextEdit 603 × 505); where the cascade starts again at the edge of the display was not measured |
| `WINDOW_CENTER_TOP` | `f32` | The compositor: 0.25, the share of the free height that stays above the first window of a Desktop, which is centered horizontally (`NSWindow.center()`: "somewhat above center"). Measured on macOS at two points, on the Open panel with no window; for a document window it was not measured |
| `EXPANSION_OMEGA`, `EXPANSION_DAMPING` | `f32` | The compositor: the critically damped spring (`ω0` 25, `ζ` 1) that moves every window to its slot in Expansion and back ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#5-animations)) |
| `EXPANSION_MARGIN_SIDE`, `EXPANSION_MARGIN_TOP`, `EXPANSION_MARGIN_BOTTOM` | `i32` | The compositor: the area Expansion spreads the windows in, 20 pt from each side, 40 below the Spaces strip and 15 above the Dock ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#1-window-layout)) |
| `EXPANSION_HOVER_RING_WIDTH`, `EXPANSION_HOVER_RING_OFFSET` | `i32` | The compositor: the ring around the window under the pointer in Expansion, 4 pt wide at every scale, its inner edge 3 pt outside the window's content, so right outside its outline, and concentric with the window; its colour is the accent's `ring` ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#4-thumbnail-decoration)) |
| `EXPANSION_DRAG_FLOOR_SCALE` | `f32` | The compositor: a window held in Expansion shrinks linearly with the pointer's y, from its slot's scale where the drag started to .074 of its size at the expanded strip's bottom edge, and stays at that floor above it, keeping its grab point ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#5-animations)) |
| `EXPANSION_WINDOW_GAP`, `EXPANSION_WINDOW_GAP_MIN`, `EXPANSION_LONE_INSET`, `EXPANSION_LONE_HEIGHT_INSET` | `f32` | The compositor: the layout of Expansion. Two windows closer than 12.5 pt on both axes are pushed apart toward a gap of 15.5; a window alone keeps 17 pt from the top and bottom of the area and its height is capped 41 pt short of it ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#8-the-layout-as-an-algorithm)) |
| `EXPANSION_DROP_OMEGA`, `EXPANSION_DROP_DAMPING` | `f32` | The compositor: a window released in Expansion flies on this spring (`ω0` 17, `ζ` 1) back to its slot, to its miniature in the thumbnail of the Desktop it was dropped on, or into the placeholder of a full-screen Space; it changes Desktop when it lands. The fits gave `ω0` 16 to 17 for the return and 16.5 to 17 for the flights ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#5-animations)) |
| `EXPANSION_TITLE_FONT`, `EXPANSION_TITLE_HEIGHT`, `EXPANSION_TITLE_PADDING`, `EXPANSION_TITLE_COLOR`, `EXPANSION_TITLE_FILL` | `Font`, `i32`, `Rgba` | The compositor: the title of the window under the pointer in Expansion, black, about 14 pt medium (low confidence), in a capsule 29 high with 14 of side padding at the centre of the window. The fill, gray 244 at alpha .365, is the flat colour that gives the one measured pixel, (251, 251, 89) over yellow; macOS draws a light material there, which is not measured on other backdrops ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#4-thumbnail-decoration)) |
| `EXPANSION_CAPTION_COLOR`, `EXPANSION_GRID_GAP` | `Rgba`, `i32` | The compositor: App Exposé (Control+Down), the windows of one app in a grid. The title under each window is white, as measured; the gap between the cells, 40, is a placeholder ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#5-animations)) |
| `FULL_SCREEN_OMEGA`, `FULL_SCREEN_DAMPING` | `f32` | The compositor: the spring of a window growing from its frame to the display when it goes full screen, and back when it leaves (`ω0` 25, `ζ` 1.4); started from rest it is half way at 84 ms and at 90 % at 238 ms ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#the-transition)) |
| `FULL_SCREEN_BACKGROUND` | `Rgba` | The compositor: what shows around a full-screen window that is smaller than the display, pure black as on macOS; xdg-shell gives solid black as its example ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#inside-the-space)) |
| `SPLIT_DIVIDER_WIDTH`, `SPLIT_HANDLE_WIDTH`, `SPLIT_HANDLE_HEIGHT`, `SPLIT_MIN_TILE`, `SPLIT_HANDLE_ACTIVE`, `SPLIT_HANDLE_INACTIVE` | `i32`, `Rgba` | The compositor: Split View, two windows side by side in one full-screen Space. The divider between them is 12 wide and black; its handle is 4×64 with round ends, gray 217 when the left app is active and 140 when the right one is; a tile is never narrower than 87 ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#split-view)) |
| `SWIPE_DISTANCE_VERTICAL`, `SWIPE_DISTANCE_HORIZONTAL`, `SWIPE_LOCK_DISTANCE`, `SWIPE_HISTORY_MS`, `SWIPE_FLING_VELOCITY`, `SWIPE_DECELERATION` | `f64`, `u64` | The compositor: three-finger swipes on a touchpad, in libinput's unaccelerated units. A swipe of 300 up or down moves Expansion all the way, of 400 sideways one Space; the axis is chosen after 16; the release velocity is taken over the last 150 ms; under 0.6 per ms the nearest end wins, above it the swipe is projected with a deceleration of .997 per ms. macOS's rule is not measured: these are gnome-shell's (`swipeTracker.js`) |
| `MATERIAL_SIDEBAR_BLUR`, `MATERIAL_SIDEBAR_TINT_LIGHT`, `MATERIAL_SIDEBAR_SATURATION_LIGHT`, `MATERIAL_SIDEBAR_CAP_LIGHT`, `MATERIAL_SIDEBAR_INACTIVE_LIGHT`, `MATERIAL_SIDEBAR_TINT_DARK`, `MATERIAL_SIDEBAR_SATURATION_DARK`, `MATERIAL_SIDEBAR_FLOOR_DARK`, `MATERIAL_SIDEBAR_INACTIVE_DARK`, `MATERIAL_SIDEBAR_REDUCED_LIGHT`, `MATERIAL_SIDEBAR_REDUCED_DARK`, `MATERIAL_SIDEBAR_EDGE_NEAR_LIGHT`, `MATERIAL_SIDEBAR_EDGE_NEAR_LENGTH_LIGHT`, `MATERIAL_SIDEBAR_EDGE_FAR_LIGHT`, `MATERIAL_SIDEBAR_EDGE_NEAR_DARK`, `MATERIAL_SIDEBAR_EDGE_NEAR_LENGTH_DARK`, `MATERIAL_SIDEBAR_EDGE_FAR_DARK`, `MATERIAL_SIDEBAR_EDGE_FAR_REACH`, `MATERIAL_SIDEBAR_BLEED_NEAR`, `MATERIAL_SIDEBAR_BLEED_FAR`, `MATERIAL_SIDEBAR_BLEED_REACH`, `MATERIAL_SIDEBAR_BLEED_SATURATION_LIGHT`, `MATERIAL_SIDEBAR_BLEED_SATURATION_DARK` | `f32`, `Rgba` | The compositor: the `sidebar` material behind a window, as the sidebar of a real app shows it, not as the `NSVisualEffectView` tile of the same name. The backdrop is blurred with a Gaussian of sigma 27.6 pt that sees only its own region and, its saturation is raised about the Rec. 709 luma (7 light, 4.8 dark); a veil goes over it (gray 237 light, gray 38 dark) that lets .5 % through far from the window's edges and more near each of them: `MATERIAL_SIDEBAR_EDGE_NEAR_*` times e^(−d / `EDGE_NEAR_LENGTH_*`) plus `MATERIAL_SIDEBAR_EDGE_FAR_*` times e^(−d / (`MATERIAL_SIDEBAR_EDGE_FAR_REACH` × the material's width)), with d the distance to that edge, measured on six window sizes on 2026-11-30; no cap and no floor. The `BLEED` tokens are the kit's: where the compositor draws the pane, `SplitView` lets the content drawn beside a sidebar or an inspector into it, blurred and saturated (3.4 light, 2.2 dark), by `BLEED_NEAR` and `BLEED_FAR` with the same two lengths counted from the divider and `BLEED_REACH` in place of the reach. An inactive window gets the solid instead, gray 242 or 37, with no blur, and Reduce Transparency the solid `REDUCED_*`, gray 247 or 20 ([macOS materials](../research/macos-materials.md) section 13, [measurements](../research/macos-measurements-2026-11-26.md) section 4) |
| `MATERIAL_MENU_*`, `MATERIAL_POPOVER_*`, `MATERIAL_TOOL_TIP_*`, `MATERIAL_SHEET_*`, `MATERIAL_HUD_WINDOW_*` | `f32`, `Rgba` | The compositor: the `menu`, `popover`, `tool_tip`, `sheet` and `hud_window` materials of `NSVisualEffectView`, measured on macOS 27.2 ([macOS materials](../research/macos-materials.md) sections 10.3 and 10.4) in the units of section 10.10: `BLUR` is the Gaussian's sigma in pt (27.6; 0 for the sheet, which does not blur), `SATURATION_*` the factor about the Rec. 709 luma, `TINT_*` the veil as straight RGBA, `CAP_*` and `FLOOR_*` fractions of 1; where section 10.2 has no such layer the token holds the neutral (cap 1, floor 0, and saturation 1 for the sheet), so every material has the same constants. `INACTIVE_*` is the solid of a window that is not active, `REDUCED_*` the solid under Reduce Transparency, `REDUCED_CONTRAST_*` with Increase Contrast too. A real menu or popover of macOS 27 is glass; these are the materials of the same names |
| `MATERIAL_ALERT_TINT_DARK` | `Rgba` | The compositor and `SheetStyle`: the `alert` material, the fill of an `Alert`'s window. Finder's three rename alerts read a flat (45, 45, 46) in dark, in the stored bytes of their captures. Light, a window that is not active and Reduce Transparency have no Finder reference, so they have no token |
| `SPACES_STRIP_HEIGHT` | `i32` | The compositor: 40 pt, the Spaces strip before it grows; the window area starts below it ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#2-spaces-strip)) |
| `SPACES_STRIP_EXPANDED_HEIGHT`, `SPACES_STRIP_EXPAND_OMEGA`, `SPACES_STRIP_EXPAND_DAMPING` | `i32`, `f32` | The compositor: the strip grows from 40 to 146 pt when the pointer enters it, on a critically damped spring (`ω0` 16, `ζ` 1) ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#2-spaces-strip), [5](../research/macos-mission-control-2026-11-26.md#5-animations)) |
| `SPACES_STRIP_ENTRY_OMEGA`, `SPACES_STRIP_ENTRY_DAMPING`, `SPACES_STRIP_EXIT_OMEGA`, `SPACES_STRIP_EXIT_DAMPING` | `f32` | The compositor: the strip slides in from above as one piece when Expansion opens (`ω0` 31, `ζ` 1.15) and back up when it closes (`ω0` 23, `ζ` .88), on its own spring, not the windows' ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#5-animations)) |
| `SPACES_STRIP_ENTRY_DELAY_MS` | `u64` | The compositor: when Expansion opens, the strip starts 21 ms after the windows, the middle of the 14 to 28 ms measured; on the way out both start together ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#5-animations)) |
| `SPACES_STRIP_BLUR`, `SPACES_STRIP_SATURATION`, `SPACES_STRIP_TINT`, `SPACES_STRIP_CAP`, `SPACES_STRIP_LINE` | `f32`, `Rgba` | The compositor: the strip's material (dark). The backdrop under the strip is blurred with a Gaussian of sigma 27.5 pt that sees only the strip's own region, its saturation is raised by 1.6 about the Rec. 709 luma, a veil of gray 46 at alpha .40 goes over it and each channel is capped at 169. Over grays 0, 128 and 255 that gives 18, 95 and 169, as measured. The line under it, on the first row below the body, is black at alpha .224 on every backdrop ([macOS blur](../research/macos-blur.md), [macOS Mission Control](../research/macos-mission-control-2026-11-26.md#2-spaces-strip)) |
| `SPACES_STRIP_SHADOW` | `BoxShadow` | The compositor: the soft shadow below the strip, black. Fitted, not measured: a blurred box (σ 17.2, offset 9.5, opacity .188) that matches the measured curve alpha(d) = .137 · (1 − d/48)^1.8 with rms about .0016 ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#2-spaces-strip)) |
| `SPACES_THUMBNAIL_HEIGHT`, `SPACES_THUMBNAIL_TOP`, `SPACES_THUMBNAIL_GAP` | `i32` | The compositor: a Desktop's thumbnail in the expanded strip, 90 pt high (160 wide, 1/16 of the display), its top at y 29, 32 pt apart ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#2-spaces-strip)) |
| `SPACES_LABEL_CELL`, `SPACES_LABEL_PILL_HEIGHT`, `SPACES_LABEL_PILL_TOP`, `SPACES_LABEL_PILL_RADIUS`, `SPACES_LABEL_PILL_LIFT` | `i32`, `f32` | The compositor: the cell of a Desktop in the collapsed strip (95 wide) and the current Desktop's pill in it (24 high at y 7, radius about 8, low confidence). `SPACES_LABEL_PILL_LIFT` is 35/255, the share of white added over the strip on every backdrop ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#2-spaces-strip)) |
| `SPACES_LABEL_FONT`, `SPACES_EXPANDED_LABEL_FONT`, `SPACES_LABEL_GAP`, `SPACES_LABEL_COLOR` | `Font`, `i32`, `Rgba` | The compositor: the name of a Desktop in the strip, white: about 14 pt regular in its cell and about 12 pt (`CALLOUT`) under its thumbnail, both low confidence, from the width of the ink only. The line of the name starts 5 below the thumbnail, so its ink starts 7 below in Adwaita Sans, as measured ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#2-spaces-strip)) |
| `SPACES_RING_WIDTH`, `SPACES_RING_GAP` | `i32` | The compositor: the ring on the current thumbnail, 3 pt wide and 1 pt outside it; its colour is the accent's `ring` ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#2-spaces-strip)) |
| `SPACES_ADD_SIZE`, `SPACES_ADD_STROKE`, `SPACES_ADD_INSET`, `SPACES_ADD_EXPANDED_CENTER`, `SPACES_ADD_COLOR` | `i32`, `f32`, `Rgba` | The compositor: the "+" button, arms of 20 and a stroke of 2 in gray 229, its centre 26.5 pt from the right edge, at y 19.5 in the collapsed strip and y 77.5 in the expanded one ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#2-spaces-strip)) |
| `SPACES_CLOSE_SIZE`, `SPACES_CLOSE_COLOR`, `SPACES_CLOSE_CROSS_COLOR` | `i32`, `Rgba` | The compositor: the close button on a thumbnail's top-left corner, a white circle of 22 with a gray 152 cross ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#2-spaces-strip)) |
| `SPACES_CLOSE_CROSS_SIZE`, `SPACES_CLOSE_CROSS_STROKE` | `i32`, `f32` | The compositor: the close cross's arm (8) and stroke (1.5). Not measured: placeholders ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#13-not-measured)) |
| `SPACES_CLOSE_DELAY_MS`, `SPACES_CLOSE_PRESSED_COLOR` | `u64`, `Rgba` | The compositor: the close button shows in one frame, with no fade, 1000 ms after the pointer first moves inside a thumbnail, and its circle dims to gray 229 while pressed ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#2-spaces-strip)) |
| `SPACES_SPLIT_PLACEHOLDER_LEFT`, `SPACES_SPLIT_PLACEHOLDER_RIGHT`, `SPACES_SPLIT_PLACEHOLDER_PLUS` | `Rgba` | The compositor: while a window is dragged over a full-screen Space's thumbnail, the share it would take in the Split View is a gray placeholder, a gradient from (70, 70, 86) at its left edge to (78, 78, 99) at its right, with a white "+" of `SPACES_ADD_SIZE` at its centre. The "+" size is not measured ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#5-animations)) |
| `SPACES_SPLIT_LABEL_FADE_MS` | `u64` | The compositor: when the held window leaves that thumbnail without a drop, the label returns at once and the joined label fades out over it, its alpha falling by e every 60 ms (one run, medium confidence) ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#5-animations)) |
| `SPACES_ADD_PREVIEW_REACH` | `i32` | The compositor: how near the right edge, 80 pt, the pointer must be in the grown strip for a new Desktop to open as a preview at the end of the Desktops. A placeholder: the preview is not measured ([macOS Mission Control](../research/macos-mission-control-2026-11-26.md#13-not-measured)) |
| `WINDOW_TILE_MARGIN` | `i32` | The compositor: the margin in points around a tiled window. Not measured; 0 until it is, which is macOS with "Tiled windows have margins" off and Split View. macOS's default is a margin of several points |
| `DIALOG_PADDING`, `DIALOG_ALERT_*`, `DIALOG_BUTTON_WIDTH`, `DIALOG_SHEET_WIDTH`, `DIALOG_SHEET_HEIGHT`, `DIALOG_SOLID_*` | `f32`, `u32`, `Rgba`, `[f32; 2]` | `views::feedback`, `styles` (`AlertStyle`, `SheetStyle`, `AboutViewStyle`) |
| `POPUP` | `WindowStyle` | The compositor, for pop-up corners; `platform` (the macOS popover arrow) |
| `PANEL_GLOW_DEPTH` | `f32` | `style::panel_edges` and the compositor: depth in points of the `PanelLine::glow` |
| `FRAME_LINE_WIDTH` | `f32` | The compositor and the kit: width in points of each `FrameLines` line, the outline outside the window and the inner line inside it |
| `SHADOW`, `SHADOW_DARK` | `ShadowStyle` | `styles` (`SheetStyle`) |
| `WINDOW_SHADOW_LIGHT`, `WINDOW_SHADOW_DARK`, `WINDOW_SHADOW_SPREAD` | `WindowShadow`, `f32` | The compositor: the shadow of each window, the strong one under the main window; the box is the frame grown by `WINDOW_SHADOW_SPREAD` points ([macOS measurements](../research/macos-measurements-2026-11-26.md#1-window-shadows)) |
| `TITLEBAR` | `Titlebar` | Server-side titlebar of the compositor, `ctappearance::traffic`, `traffic`, `styles` (`TitlebarStyle`) |
| `TITLEBAR_CLIENT_HEIGHT`, `TITLEBAR_PADDING_X` | `u32`, `f32` | `styles` (`TitlebarStyle`) ([9](09-titlebars.md)) |
| `TITLEBAR_EXPANDED_TITLE_HEIGHT`, `TITLEBAR_EXPANDED_TITLE_GAP`, `TITLEBAR_EXPANDED_TOOLBAR_BOTTOM` | `f32` | The expanded `Titlebar` (SwiftUI `.expanded`): a 28 high title row with the title 15 after the lights, and a toolbar row whose items sit 8 above its middle, 4 under the title row ([9](09-titlebars.md)) |
| `TITLEBAR_PREFERENCE_TOOLBAR_HEIGHT` | `f32` | The toolbar row of the preference `Titlebar` (AppKit `.preference`), 56 under the 32 high title row ([9](09-titlebars.md)) |
| `TITLEBAR_TOOLBAR_START` | `TitlebarToolbarStart` | Where the first toolbar item starts: 16 (unified) and 22 (compact) after the lights, 11 from the edge of the expanded toolbar row ([9](09-titlebars.md)) |
| `TITLEBAR_SYSTEM_VEIL` | `Rgba` | White at 9/255: what AppKit's title bar lays over the window material, 8 levels in Dark and none in Light ([9](09-titlebars.md)) |
| `TITLEBAR_FULLSCREEN_START` | `TitlebarToolbarStart` | Where the title or the first item starts in full screen, with no lights: 22 (unified), 14 (compact), 11 (expanded) from the edge ([9](09-titlebars.md)) |
| `TITLEBAR_DOUBLE_CLICK` | `DoubleClick` | `titlebar`, the compositor |
| `FULLSCREEN_BAR`, `FULLSCREEN_GLASS` | `FullscreenBarMetrics`, `FullscreenGlassMetrics` | `platform` (`FULLSCREEN_BAR`), `styles` (`TopGlassStyle`) |
| `HUD_BACKGROUND` | `Rgba` | Background of a HUD window (`platform`) |

### Traffic lights

| Constant | Type | What it is |
|---|---|---|
| `TRAFFIC_GLYPHS` | `TrafficGlyphs` | Geometry of the close, minimize, zoom and plus glyphs, in the 14 pt box of the light. |
| `TRAFFIC_RING_WIDTH`, `TRAFFIC_MARGIN` | `f32` | Width of the ring along the edge of a light, and the margin of its image around the 14 pt disc. |
| `TRAFFIC_GLYPH_FADE_MS` | `u64` | Cross-fade of the zoom glyph between its enter and exit shapes. |
| `TRAFFIC_PRESS` | `TrafficPress` | Scale and `dodge` of a pressed light. |
| `TRAFFIC_CLOSE_MINIMIZE_DARKEN`, `TRAFFIC_ZOOM_LIGHTEN` | `f32` | Shifts that derive tinted lights from one color. |

### Control metrics

| Constant | Type | Read by |
|---|---|---|
| `BUTTON`, `BUTTON_DESTRUCTIVE_FILL` | `ButtonMetrics`, `f32` | `styles`, `font_panel` |
| `ICON_BUTTON` | `IconButtonMetrics` | `controls`, `styles` |
| `SWITCH` | `SwitchMetrics` | `styles` |
| `CHECKBOX` | `CheckboxMetrics` | `styles` |
| `SLIDER`, `SLIDER_FAT`, `SLIDER_KEY_STEP` | `SliderMetrics`, `SliderFatMetrics`, `f32` | `styles`, `level` |
| `KNOB_SHADOW` | `ShadowLayer` | `styles` |
| `MATERIAL` | `MaterialMetrics` | `styles` ([Materials](#materials)) |
| `SEGMENTED` | `SegmentedMetrics` | `styles` |
| `STEPPER` | `StepperMetrics` | `styles` |
| `HELP_LINK` | `HelpLinkMetrics` | `styles` |
| `TOOLBAR_SEARCH_WIDTH` | `f32` | `styles` |
| `TEXT_FIELD`, `SEARCH_FIELD`, `TEXT_EDITOR` | `TextFieldMetrics`, `SearchFieldMetrics`, `TextEditorMetrics` | `styles` |
| `TOKEN_FIELD` | `TokenFieldMetrics` | `styles` |
| `SPELLING` | `SpellingMetrics` | `spelling` |
| `COMBO_BOX` | `ComboBoxMetrics` | `styles` |
| `PATH_CONTROL` | `PathControlMetrics` | `styles` |
| `ICON_PICKER` | `IconPickerMetrics` | `styles` |
| `TAG_DOTS` | `TagDotsMetrics` | `adornments` |
| `DATE_PICKER` | `DatePickerMetrics` | `styles` |
| `IMAGE_WELL` | `ImageWellMetrics` | `styles` |
| `LEVEL_INDICATOR`, `GAUGE` | `LevelIndicatorMetrics`, `GaugeMetrics` | `styles`; `indicator` reads the number of stars |
| `LEVEL_BOTTOM`, `LEVEL_RING_RADII` | `[f32; 4]` | `styles` (the capacity indicator) |
| `PROGRESS` | `ProgressMetrics` | `styles` |
| `BADGE` | `BadgeMetrics` | `styles` (`BadgeStyle`) |
| `FOCUS_RING` | `FocusRingMetrics` | `interaction` |
| `SYMBOL` | `SymbolMetrics` | `symbol`, `styles` |
| `TOOLTIP` | `TooltipMetrics` | `tooltip`, `styles` (`ChartStyle`) |
| `POPOVER` | `PopoverMetrics` | `popover`, the compositor |
| `MENU_POPOVER` | `MenuPopoverMetrics` | `theme`, `popup_button`, `styles` |
| `MENU_MARK_TEXT_GAP`, `MENU_ICON_TEXT_GAP`, `MENU_SUBMENU_INTENT_MS`, `MENU_SCROLL_TICK_MS` | `f32`, `u64` | `menu` ([7](07-menus-and-popovers.md)) |
| `MENU_SEPARATOR_INK_MIX` | `f32` | `Resolved::menu_separator` |
| `DRAG` | `DragMetrics` | `drag` |
| `GESTURE` | `GestureMetrics` | `gesture` |
| `SCROLL_PHYSICS` | `ScrollPhysicsMetrics` | `scroll_physics` |

### View metrics

| Constant | Type | Read by |
|---|---|---|
| `GLASS` | `GlassMetrics` | Per color scheme (`_light`, `_dark`): `chroma` (0.22, 0.05), the share of the wallpaper's OKLab chroma the glass takes; `chroma_cap` (0.05, 0.04), the chroma it saturates towards (`backdrop::take_chroma_capped`); `lightness` (0.00, 0.00), the share of the lightness of what is behind that shows through; `blur_passes` (4, 6), how many times the glass blurs what is behind it, also for the edge; `edge_intensity` (0.70, 0.70), `edge_span` (53, 60 logical pixels), `edge_chroma` (0.58, 0.45), `edge_lightness` (0.00, 0.10) and `edge_cap` (0.08, 0.18), `rim_lift` (0.03, 0.06) and `rim_lift_edge` (0.02, 0.05) and `edge_offset` (11 logical pixels outside the window): the wallpaper that shows along the left, top and bottom edges of a panel and fades inwards. Shared: `accent_share` (0.35), the part of `chroma` that stays when the accent tints the sidebar; `content_span` (200 logical pixels) and `content_opacity` (0.60): on a panel that does not reach the window's right edge, the glass's `base` veils the fill, growing smoothly from `content_span` before that edge to `content_opacity` at it, so the wallpaper's colours fade towards the content without disappearing; `rim_opacity` (1.00), `rim_chroma` (1.35) and `rim_cap` (0.25): the glass panel's border is derived from the fill under it, `rim_lift` lighter (`rim_lift_edge` more where the wallpaper shows) and `rim_chroma` times its chroma with its hue, up to `rim_cap`; `shadow_opacity` (0.13), `shadow_lightness` (0.20), `shadow_span` (25) and `shadow_tint` (1.00): the glass panel's shadow on the window, only in light; `glass_shadow` gives none in dark. Read `chroma` per scheme with `glass_chroma`, and the others with `ctshell::resolve` ([Glass](10-sidebar.md#glass)). Values chosen by the owner on the sidebar mockup |
| `SIDEBAR` | `SidebarMetrics` | `sidebar`, `styles` (the sidebar styles); `item_weight` and `item_selected_weight` (both 400) weigh the row labels |
| `TOOLGROUP` | `ToolgroupMetrics` | `compact`, `titlebar`, `views::split`, `styles` (`ToolGroupStyle`) |
| `SPLIT_VIEW` | `SplitViewMetrics` | `views::split`, `styles` |
| `SPLIT_PANES` | `SplitPanesMetrics` | `views::split_panes`, `styles` (`SplitPanesStyle`) |
| `TABLE` | `TableMetrics` | `views::table`, `styles` (`TableStyle`); `plain_row_height`, `row_size_font`, `row_size_icon`, `source_list_row_height`, `icon_box` and `icon_gap` are the classic `NSTableView` styles |
| `COLLECTION` | `CollectionMetrics` | `styles` (`CollectionViewStyle`) |
| `LIST_GROUP` | `ListGroupMetrics` | `views::form` |
| `LIST_SECTION` | `ListSectionMetrics` | `views::list` |
| `GROUP_BOX` | `GroupBoxMetrics` | `styles` (`GroupBoxStyle`) |
| `COLOR_PICKER` | `ColorPickerMetrics` | `color_picker`, `styles` (`ColorPickerStyle`) |
| `CIRCULAR_SLIDER` | `CircularSliderMetrics` | `styles` (`CircularSliderStyle`) |
| `DISCLOSURE` | `DisclosureMetrics` | `font_panel`, `styles` (`DisclosureGroupStyle`, `OutlineViewStyle`, `RuleEditorStyle`); `column_padding`, `column_chevron`, `column_icon` and `column_label_gap` are Finder's column view, for an app's `Browser` style |
| `TAB_VIEW` | `TabViewMetrics` | `views::tabs`, `styles` (`TabViewStyle`); the arrays hold light, dark, then both with Increase Contrast |
| `TOOLBAR_TABS` | `ToolbarTabsMetrics` | `styles` (`TabViewStyle`) |
| `SCROLL_BAR` | `ScrollBarMetrics` | Scroll views, tables and outlines, `styles` (`ScrollViewStyle`); `opacity` and `track_opacity` hold light, dark, then both with Increase Contrast; `sidebar_opacity` and `sidebar_track_opacity` are the sidebar's fainter ones |
| `SETTINGS` | `SettingsMetrics` | `app`, `patterns::settings`, `platform`, `titlebar`, `styles` |
| `FONT_PANEL` | `FontPanelMetrics` | `font_panel` |
| `CHART` | `ChartMetrics` | `charts`, `styles` (`ChartStyle`); `hover_opacity` is the highlight of the hovered row of horizontal bars |
| `MEDIA` | `MediaMetrics` | `media`, `styles`; `button_font_weight` is the weight of the `MediaButton` label |
| `BACKDROP` | `BackdropMetrics` | `backdrop`, `ctappearance::backdrop`, `styles` (`BackdropStyle`) |
| `BACKDROP_SCENES` | `BackdropScenes` | Preset gradient `dusk` (recipe `titlebar_over_gradient`) |
| `LABEL_ICON_WIDTH`, `LABEL_ICON_HEIGHT`, `LABEL_ICON_FRAME`, `LABEL_GAP` | `f32` | `Label`: the box of its symbol (16 × 16.5), the kit's symbol frame per point of the font (1.25) and the gap before the title (6), as SwiftUI lays out `Label("Doc", systemImage:)` |
| `CONTENT_UNAVAILABLE_ICON`, `CONTENT_UNAVAILABLE_ICON_LINE`, `CONTENT_UNAVAILABLE_ICON_GAP`, `CONTENT_UNAVAILABLE_TITLE`, `CONTENT_UNAVAILABLE_DESCRIPTION`, `CONTENT_UNAVAILABLE_DESCRIPTION_GAP`, `CONTENT_UNAVAILABLE_ACTIONS_GAP` | `f32`, `Font` | `ContentUnavailableView`: the symbol frame (45, the kit's frame for SF's 36 pt) and its 44 high line, the gaps above the title, the description and the actions (20, 6, 19) and the two fonts, as SwiftUI lays them out |

### Shell

The kit reads these shell values: `ctappearance` puts the glass in `Resolved`,
and the popover shapes draw the Dock's label and menu. The
shell's own tokens are not part of the kit.

| Constants | What they size |
|---|---|
| `MENUBAR_HEIGHT` | The menu bar's slim height, which the focus-mode bar takes |
| `MENUBAR_ITEM_PADDING_X` | The space on each side of a menu-bar title: 10 pt, Malaysia's old shell value; macOS's was not measured |
| `MENUBAR_MENU_GAP` | The space between the bar and the top of a menu it opens: 1 pt, measured on Finder's menus ([macOS menu bar](../research/macos-menu-bar.md)) |
| `MENU_DARK_INK_ABOVE` | The luma above which a menu panel takes dark ink ([Glass over a backdrop](#glass-over-a-backdrop)) |
| `DOCK_LABEL_RADIUS` | The corner of the name label over a Dock icon |
| `DOCK_LABEL_ARROW_WIDTH`, `DOCK_LABEL_ARROW_HEIGHT`, `DOCK_LABEL_ARROW_TIP_RADIUS`, `DOCK_LABEL_ARROW_FILLET` | The arrow of that label, a popover with the `Label` shape |
| `DOCK_MENU_ARROW_TIP_RADIUS`, `DOCK_MENU_ARROW_FILLET` | The arrow of an icon's menu: tip and fillet of the `Menu` shape |
| `DOCK_REDUCED_MIX_DARK`, `DOCK_REDUCED_MIX_LIGHT` | The Dock fill under Reduce Transparency, drawn by the compositor over its blurred backdrop in sRGB: per channel `out = [0] g + [1] luma(g) + [2]`, where `g = c^[3]` (2 in dark, 1 in light) and luma is Rec. 709. Fitted on macOS 27.2.1 over red, green, striped and gradient wallpapers ([Reduce Transparency](../research/reduce-transparency.md)) |
| `DOCK_REDUCED_OUTLINE_DARK`, `DOCK_REDUCED_OUTLINE_LIGHT` | The 1 pt line round the top and sides of that Dock, over the wallpaper itself, outside the wash |
| `DOCK_REDUCED_RIM_DARK`, `DOCK_REDUCED_RIM_LIGHT` | Its inner rim, added to the washed fill: `[0]` on the first row inside the top, `[1]` on the last row inside the bottom, `[2]` on the next row in from each, fading to 0 over `DOCK_REDUCED_RIM_GLOW_DEPTH` pt. macOS draws them additively, so a colour over the fill cannot match them |
| `DOCK_REDUCED_SEPARATOR_DARK`, `DOCK_REDUCED_SEPARATOR_LIGHT` | The 1 pt separator before the Trash, added to the washed fill (negative in light), so the wallpaper's hue stays in it |

## Helpers

| Item | What it does |
|---|---|
| `init_tracing()` | Installs the `tracing` subscriber: logs to stdout filtered by `RUST_LOG` (default `info`), and to Tracy with the `tracy` feature ([19](19-profiling.md)). Call it once, first thing in `main`. |
| `ProbeExt::probe(id)` | Sets the accessibility id of a `rect`, so tests and tools can find the node: `rect().probe("sidebar-toggle")`. |

Next: [5. Controls](05-controls.md).
