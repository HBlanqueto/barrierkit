# 15. Backdrops and media

**Goal:** paint a backdrop tinted from an image, place media pieces over it,
and merge glass shapes.
**Scope:** `bk::backdrop`, `media`, `glass_container` (with `.glass_effect`)
and `group`.
The window's own glass bars are in [9. Titlebars](09-titlebars.md); the
palette a backdrop replaces is in
[4. Appearance and tokens](04-appearance-and-tokens.md); the controls that
take a `Tint` are in [5. Controls](05-controls.md).
**Reader:** anyone who makes apps with cover art or photos.
**Input:** an app with a window and the bytes of an image. **Output:** a view
whose background, text and accent follow that image, with media controls.

## Steps

1. Move the content that sits on the backdrop into its own component. It must
   read the palette below the `Backdrop`, not in the parent:

   ```rust
   #[derive(PartialEq)]
   struct Player;

   impl Component for Player {
       fn render(&self) -> impl IntoElement {
           VStack::new()
               .child(Text::new(tr!("now-playing")).font(HEADLINE))
               .child(MediaButton::new(tr!("play")).symbol(Symbol::Play))
       }
   }
   ```

2. Wrap it in a `Backdrop` with the image bytes, and take the accent from the
   image:

   ```rust
   Backdrop::new(BackdropSource::Image(cover), Player).accent(Accent::FromBackdrop)
   ```

3. Load the cover off the interface thread with `use_artwork`, and show it
   when it arrives:

   ```rust
   let artwork = use_artwork(cover_path);
   rect().maybe_child(artwork.read().clone().map(|handle| image(handle).expanded()))
   ```

4. Blend the cover into the window with a `Scrim`, and put glass behind
   floating controls with `Material` or a `GlassContainer`.

## Backdrop

`Backdrop` paints a color backdrop and gives its content a palette that is
legible on it.

| Item | What it is |
|---|---|
| `Backdrop::new(source, child)` | The backdrop and its content; it fills its parent |
| `.accent(accent)` | The accent inside it; default `Accent::System` |

| `BackdropSource` | Result |
|---|---|
| `Image(bytes)` | Decodes the image on a background thread, scales it to `BACKDROP.samples` pixels a side and takes three colors with k-means in OKLab |
| `Colors([a, b, c])` | Uses the three colors given |
| `None` | No backdrop: the window surface color and the system palette |

1. It paints a base color and three linear gradients, at the angles in
   `BACKDROP.angles` (127°, 217°, 336°), with dithering so no banding shows.
2. It picks one ink, light or dark, from the backdrop's average color. Labels,
   separators, control and content backgrounds derive from that ink, so the
   result is the same in light and dark mode.
3. When the source changes, it fades from the old colors to the new ones over
   `DURATION_SLOW_MS`, in-out cubic, or at once with reduced motion.
4. Inside it, a [`Titlebar`](09-titlebars.md#titlebar) has no background, and a
   `ToolGroup` capsule takes its fill, separator and rim from the backdrop's
   palette, so its icons stay legible.

| `Accent` | The accent inside the backdrop is… |
|---|---|
| `System` (default) | The system accent |
| `Own(color)` | The app's color |
| `FromBackdrop` | The most vivid color of the image, adjusted to stay legible on the ink; with `Colors`, the first color |

`Own` and `FromBackdrop` apply only while the user's accent is automatic: an
accent the user chose in `appearance.domain` wins, as macOS keeps an app's
accent color only under Multicolor.

The content gets the palette through context. Code evaluated in the parent,
before the `Backdrop` renders, still reads the system palette.

✗ `Backdrop::new(source, Text::new(title))`, built in the parent's render.
✓ `Backdrop::new(source, Player)`, with `Player` a `Component`.

`Backdrop::style(|s| ..)` changes the angles and opacity of the gradient
layers and the fade of a new source; the fields are in
[Styles and themes](../../crates/bk/src/styles/backdrop.rs).

### Tint

Controls with a fill take `.tint(Tint)`: `Slider`, `Switch`, `Checkbox`,
`RadioGroup`, `ProgressView` and `LevelSlider`.

| `Tint` | The fill is… |
|---|---|
| `Accent` (default) | The accent of the palette in context |
| `Color(color)` | A fixed color |
| `Backdrop` | A horizontal gradient of the backdrop's three colors; the accent outside a `Backdrop` |

In an inactive window `Backdrop` falls back to the palette's accent. The tint
sets the `fill` of the control's style, so a `Color` tint stays.

## Media

`bk::media` has the pieces of a media view. Their colors and sizes
are the `MEDIA` tokens of `ctdesign`, fixed for a dark image behind them.

| Item | What it is |
|---|---|
| `MediaButton::new(label)` | A light button `MEDIA.button_height` (38) high with radius `MEDIA.button_radius` (10); `.symbol(symbol)` adds an icon, `.on_press(..)` the action |
| `RoundButton::new(symbol, label)` | A round button with an icon, a translucent `MEDIA.round_glass` fill and a rim; `label` is its accessible name; `.selected(true)` fills it light; `.on_press(..)` |
| `Scrim::new(edge)` | A gradient rect that fades from the ground color to transparent; size and place it yourself with Freya's layout methods |
| `ScrimEdge::Leading`, `Bottom` | The edge the scrim is solid on |
| `ground()` | The color under the content: the backdrop's average inside a `Backdrop`, the window background outside |
| `Material::new(corner_radius)` | A layer that fills its parent with the compositor's blurred material ([below](#who-draws-the-blur)), or else an opaque `MEDIA.material_tint` fill and a hairline rim |
| `TopGlass::new()` | The progressive glass band along the top edge |
| `.safe_area_bar(VerticalEdge, bar)` | SwiftUI's `safeAreaBar(edge:)`: `bar` floats over the view's top or bottom on the system's hard scroll edge, an even blur behind the whole bar that stops sharp at its inner side, as Finder's toolbar and path bar (both hard, measured 2026-11-27). The outermost top bar asks for its edge only while a `ScrollView` under it has scrolled from its start or a `Table` pins its header under it, as Finder's toolbar shows no band over an icon view at rest and continues its band over the list header (measured 2026-12-10); every vertical `ScrollView` inside insets its content by the bar's height there, so rows pass behind it and the first and last scroll clear. A bottom bar stops at an inspector the detail lays out under (`SplitView::automatically_adjusts_safe_area_insets`). The bar lies on a layer above the content, so the pointer over it is the bar's (hover, enter and presses). Without a compositor's material the bar paints `TopGlass`'s opaque fill |
| `use_artwork(path)` | Reads and decodes an image in the background; returns `State<Option<ImageHandle>>`, `None` until it is ready |
| `use_artwork_from(load)` | The same with bytes from `load: FnOnce() -> Option<Vec<u8>> + Send` |

`use_artwork` loads again when its path changes; `use_artwork_from` loads once per
component. Loads share three reading threads and three
decoding threads, so a grid of covers does not start a thread per cover and one slow
file does not block the rest. A component that unmounts before its turn skips the
load. `use_artwork` keeps the last 32 decoded files, keyed by path and modification
time; `use_artwork_from` has no key and keeps none.

`Material` and `TopGlass` are positioned absolutely: put them as the first
child of the element they sit behind, and put what draws over the glass (the
title bar, the buttons) in that same element. Under a compositor that composes
the blur ([below](#who-draws-the-blur)) that element is the chrome.

When the user reduces transparency (`reduce_transparency` or `contrast` in
`appearance.domain`, on by default, or the system setting alone on macOS), the glass
is solid and sharp: `Material` fills with the opaque
`MEDIA.material_tint`, `GlassContainer` with the window's opaque glass color
in light or dark, and `Material` keeps its rim; `TopGlass` is an opaque band
in the window color, `FULLSCREEN_GLASS.height` deep.

### Who draws the blur

[ADR 0091](../decisions.md) gives the blur of `Material`, `TopGlass`, the glass
bars of [9](09-titlebars.md) and the sidebar to the compositor,
[ADR 0098](../decisions.md) is how the kit does it and
[ADR 0100](../decisions.md) says what is moved and what is not. The kit checks
the compositor once per window:

| Compositor | `Material` and `TopGlass` |
|---|---|
| `limitless_effects_v1` (and `wl_subcompositor`) | Paint nothing and declare themselves: `TopGlass` a soft scroll edge, `Material` a `within_window` backdrop of `MaterialStyle::material` with its corner radius. The compositor draws the material, with its measured blur, saturation and tint |
| Another compositor, no global | The opaque solid the kit draws under Reduce Transparency |
| Either, with `reduce_transparency` | Malaysia: the same declarations, and the compositor draws each one's solid (`COMPOSITOR_DRAWS_REDUCED`). Elsewhere and on macOS: the kit's opaque solid; on macOS a glass (a toolbar item, `glass_effect`, `GlassContainer`) stays AppKit's, which keeps its shape and draws its own solid, as Finder's toolbar |

In the first row the element that holds the glass is the window's chrome: it and
everything inside it draw on a synchronized sub-surface above the window, so
they stay sharp over the compositor's blur. Four rules follow:

1. Put the glass and what draws over it in one element, and give that element
   something beside it in the window: a glass in the window's only top-level
   element has nothing below it to blur and declares nothing.
2. The chrome covers its element and its glass, cut to the window. What it
   paints outside is cut.
3. The chrome draws above everything else of the window, whatever the layers of
   the rest. Popovers and menus are their own windows and are not affected.
4. One chrome holds one material and one scroll edge: the first of each.
   Malaysia serves effects on every sub-surface of a window, up to 16 rects
   each, so a window opens at most `MOST_CHROMES` (8) chromes, as on macOS, and
   the material of one chrome does not blur another's. Put a second material in
   another element.

A scroll edge (`limitless_scroll_edge_effect_v1`: `set_edge`, `set_style`,
`set_depth`) asks Malaysia for the system's pocket over the window's own content,
`depth` logical pixels in from the edge. Measured on macOS 27.2 in dark, over a
white field on a 31 gray background:

- **Hard** (`safe_area_bar`, Finder's toolbar and path bar): an even blur over
  the whole depth, about 10 px wide, toned so white reads 64 under a bottom bar
  and about 120 under a top bar while the background stays 31 to 40; it ends in a
  sharp step at the inner side, with a 1 px line of 47 on it.
- **Soft** (`TopGlass`): the same blur faded out across the depth toward the
  inner side, with no step and no line, as the kit's own fallback fades by
  `SCROLL_EDGE.fade_stops`.

The kit draws no tint of its own in that mode, so `tint` and `border` of
`MaterialStyle` have no effect there. A glass (`glass_effect`, a `GlassContainer`,
the toolbar's groups) keeps its HAIRLINE rim in the toolbar group's `rim`
colour on macOS, where AppKit draws it; on Linux the compositor that serves the
glass draws its rim (`SYSTEM_GLASS_RIM`), and a glass the kit draws itself keeps
the HAIRLINE. The kit tells it which glass is a toolbar capsule
(`limitless_glass_effect_v1.set_place`, version 2), so it draws Finder's toolbar
look there (`GLASS_TOOLGROUP_*`); under Reduce Transparency that capsule is
Finder's opaque one, `GLASS_TOOLGROUP_REDUCED_*`: `#191919` with a `#121212`
outline outside and a `#282828` line inside in dark, `#ffffff` with a `#dadada`
outline in light. From version 3 each capsule also carries the id of the layout
node that declares it, stable while the capsule lives, and the «»» capsule is
marked (`set_ids`, `set_overflow`), so the compositor can move a capsule's edges
on Finder's springs instead of jumping. The sidebar stays
the kit's own `behind_window` panel: no split view of the system draws it on
Linux (`NATIVE_PANES`). The inspector's pane does not: a chrome of its own
holds the effects protocol's `inspector` material over its rect (version 2;
before it, a square `regular` glass with no rim), below the toolbar's chromes,
so the compositor blurs the detail laid out under it with Finder's inspector
material (`MATERIAL_INSPECTOR_*`): no lens, rim or shadow. The kit blurs nothing itself: where the
compositor does not serve a glass, `GlassContainer` draws a flat rounded
rectangle of its tint (the opaque solid under Reduce Transparency), and a
`ShapeStyle::Material(Thickness)` paints its tint with no blur. The sidebar is
a `behind_window` visual effect of the `sidebar` material
([18](18-platform.md#wayland-protocols)). A real session needs Malaysia to serve the
requests ([18](18-platform.md#glass-over-the-windows-content)).

### On macOS

WindowServer is the compositor, so the same declarations become native views
(`platform/macos/blur.rs`), as in the table's first row. The kit draws no blur
or glass of its own on macOS: before macOS 26 a `GlassContainer` is a flat
fill, and a `ShapeStyle::Material` paints its tint. It draws
the content and the ink over the glass,
and SwiftUI on the same macOS is the reference for both. Why is
[ADR 0118](../decisions.md#0118--on-macos-appkit-composes-every-blur-and-glass-and-swiftui-is-the-reference).

| Declaration | Native view |
|---|---|
| The sidebar's panel (`WindowGlass`, `Sidebar`) | An `NSSplitViewController` with an empty `NSSplitViewItem(sidebarWithViewController:)`, sized to the panel: AppKit draws the sidebar of the running macOS. On 26 it is the sidebar glass (the same `NSGlassEffectView` as SwiftUI's `NavigationSplitView`) above the content view, which it reads past its edge as SwiftUI's does, and the `Sidebar`'s rows are a chrome above it; its split view lets every event through to the kit. Before 26 it is below the content view, which leaves the panel transparent. `WindowGlass` gets a behind-window `NSVisualEffectView` (`Sidebar`) under the whole content view instead. Under Reduce Transparency the kit paints the flat sidebar |
| The inspector's pane (`SplitView::inspector`, with the sidebar's glass on 26) | A second `NSSplitViewController` with a collapsed content item and an empty `NSSplitViewItem(inspectorWithViewController:)`, above the content view and sized to the pane: the same `NSGlassEffectView` as SwiftUI's `.inspector`. The pane's view and its separator are a chrome above it |
| `SplitView::background_extension` (with the panes' glass) | Drawn in the content view, under the panes: the glass shows it as SwiftUI's shows `.backgroundExtensionEffect()` |
| The window's background (`ShapeStyle::WindowBackground`) | Nothing: a titled window keeps AppKit's own background material, an `NSVisualEffectView` that takes its tint from the wallpaper, and the kit's layer leaves it uncovered. A theme that tints the window paints its color |
| `Material` | An `NSVisualEffectView`, `withinWindow`, of `MaterialStyle::material`, with the corner radius, over the content |
| `TopGlass` | An `NSVisualEffectView` of the `Titlebar` material, `withinWindow`, along the edge, faded by a gradient mask |
| A hard scroll edge (`safe_area_bar`) | From macOS 26.1 a titled window's content view is the fixed document of an `NSScrollView` (no wheel events, its clip pinned at the origin, out of the accessibility tree) in the one item of a split view that fills the window, so AppKit draws Finder's scroll pockets over the kit's Metal content. A top bar at the window's top, as tall as the title bar, makes the title bar opaque, with the kit's row riding above it as for `Effect::Titlebar`; the title bar's pocket lies under it (white reads 119 in a probe, Finder's toolbar 114 to 121). A bottom bar at the window's bottom is that item's bottom-aligned `NSSplitViewItemAccessoryViewController`, as tall as the bar, with `preferredScrollEdgeEffectStyle` `.hard`: white reads 64 over the unchanged background, under a 1 px line of 47 and 56, as Finder's path bar. AppKit keeps the kit's view's tracking area from seeing the pointer over an accessory, so the accessory's view tracks it and hands it on. In full screen, for any other bar and in an untitled window, the bar gets instead an empty split item's accessory over the content, behind which AppKit draws its hard pocket (white 76 over 38, no line). The sidebar's split holds no collapsed content item, which takes the bottom pocket away, except while AppKit's tab bar shows: the tab bar starts at that item, so it then starts at the sidebar as Finder's, the bottom bar falls back to the split accessory's edge, and a top bar no taller than the title bar takes its pocket over the tab bar too. A pocket spans the window's width, under the sidebar's glass and a pane the kit draws beside a bottom bar, but stops at an inspector whose glass reaches the window's top: the item's safe area leaves out the inspector's width while it shows (measured 2026-11-27). An inspector under a top bar's band starts at the bar's bottom, and the safe area then keeps its width: the toolbar's pocket runs over the inspector to the window's edge in one color, and the bottom pocket lies under the inspector's glass, as Finder's toolbar runs over its preview pane and its path bar stops at it (measured 2026-11-30). Before 26.1 the edge is the `TopGlass` view without its mask |
| The glass of a `ToolGroup` (the toolbar capsules, the sidebar toggle) | An `NSGlassEffectView` of the default style, as AppKit's toolbar uses (setting `regular` gives another glass), one `HAIRLINE` inside the group, because AppKit draws the glass rim outside its frame, with the inner capsule's radius; two or more in one chrome sit in an `NSGlassEffectContainerView` and merge when near. On macOS 27 the glass is interactive (`effectIsInteractive`): it takes the pointer events over it, lights a press where it lands and hands every event on to the kit's view. An `IconButton` on it draws SwiftUI's 32 pt circle over that light, for hover and press (`TOOLBAR_ITEM_HIGHLIGHT`). On macOS before 26 the group paints its own fill |
| The chosen tab of a `TabView` of `TabViewStyle::toolbar()` | One `NSGlassEffectView` of the default style at the tab's frame, 48 high from the toolbar row's top, with `TOOLBAR_TABS.tab_radius` and its rim inside, interactive as above: Finder's Settings tab to the pixel (measured 2026-11-27). On macOS before 26 the tab paints `selected_tab_background` |
| A toolbar `SegmentedControl`, `ToolbarSearch` field or `Button`, and a `Button` of `ButtonStyle::glass` or `glass_prominent` | One `NSGlassEffectView` of the default style at the control's frame, interactive as above: a toolbar item is a capsule `GLASS_CONTROL.height` (36) high, as SwiftUI's, and a prominent one (`bordered_prominent` in the toolbar, `glass_prominent`) has the accent as `tintColor` while its window is active, and none in an inactive window, as SwiftUI's. The kit draws only the ink over it (`GLASS_CONTROL`): full-strength labels (toolbar icons included), the segment thumbs with Finder's 1 px dividers between unchosen segments (opaque `selected_reduced_*` thumbs under Reduce Transparency) and SwiftUI's hover veil, and no fill or rim. At rest it matches SwiftUI to the level ([measurements](../research/macos-liquid-glass.md#17-controls-on-their-own-glass-measured-2026-11-23)). On macOS before 26 they paint their own fill |
| A unified or preference `Titlebar` with no sidebar and no `ScrollView` reaching its bottom (`Effect::Titlebar`) | AppKit's own title bar: the window's title bar stops being transparent, so AppKit draws its material and separator as under SwiftUI's toolbar, and the kit's bar row rides above it in an `NSTitlebarAccessoryViewController`. AppKit draws that band only over content that starts below the bar, so the hosting scroll view takes the bar's height as its top inset; with none, a key window's band reads as the window (measured 2026-11-27). The row's glass takes its press there, and every other pointer event goes to the kit's view. Over a `ScrollView` and in full screen the title bar stays transparent ([measurements](../research/macos-liquid-glass.md#17-controls-on-their-own-glass-measured-2026-11-23)) |
| `GlassContainer` | One `NSGlassEffectView` per item at the item's frame, all in one `NSGlassEffectContainerView` whose `spacing` is the container's: shapes nearer than it merge with the system's neck and lens. `GlassContainerStyle::clear` makes them `NSGlassEffectViewStyle.clear`. `tint` does not apply, and the shapes jump to a new frame |
| The chrome of a glass | A second `CAMetalLayer` view above the effect, which takes no event |
| A `Popover` | An `NSPopover` whose content view is the kit's `CAMetalLayer`, drawn clear: AppKit draws the glass body, the arrow and the shadow ([7](07-menus-and-popovers.md#popover)) |
| A held `Slider`, `LevelSlider` or `Switch` knob (`set_knobs` on Linux) | An `NSGlassEffectView` of the clear style over the content view, at the held knob's frame with a capsule radius, removed on release; the kit draws the track with no knob beneath it. AppKit's lens reads inward, so the track fills the lens, where SwiftUI's shows the track in place with a dark rim. On macOS before 26 the knob stays the opaque `knob` paint |

The effect views read what the content layer drew, with no frame of lag
([measurements](../research/macos-arm-port.md#blur-three-proposals)); Reduce
Transparency and Increase Contrast are AppKit's. The layers of a window with
chromes present inside one Core Animation transaction, so the content and what
lies over the glass move together. A `ToolGroup` over scrolling content is
[`recipes/glass_toolbar.rs`](../../crates/bk/examples/glass_toolbar.rs): its `Titlebar` needs a
clear background to let the glass show.

### Style

`MediaButton` and `RoundButton` take `.style(|s| ..)` with a
[`MediaButtonStyle`](../../crates/bk/src/styles/media_button.rs) and a
[`RoundButtonStyle`](../../crates/bk/src/styles/round_button.rs).

`Material`, `TopGlass` and `GlassContainer` take `.style(|s| ..)` with a
[`MaterialStyle`](../../crates/bk/src/styles/material.rs), a
[`TopGlassStyle`](../../crates/bk/src/styles/top_glass.rs) and a
[`GlassContainerStyle`](../../crates/bk/src/styles/glass_container.rs): tint
and, for the container, its solid color and `clear`; `MaterialStyle` has no blur: the compositor draws it, and `MaterialStyle::material` is the
`NSVisualEffectView.Material` a compositor draws behind `Material` (Tengen:
`HudWindow`).
`Scrim` has no style: its gradient follows the ground color.

## Glass that merges

`GlassContainer` draws several glass shapes as one, like SwiftUI's
`GlassEffectContainer`. Each item's `id` plays the role of `glassEffectID`.

```rust
GlassContainer::new(20.0)
    .gap(6.0)
    .item("add", 22.0, RoundButton::new(Symbol::Plus, tr!("add")))
    .item("remove", 22.0, RoundButton::new(Symbol::Minus, tr!("remove")))
```

| Item | What it is |
|---|---|
| `GlassContainer::new(spacing)` | Shapes closer than `spacing` merge |
| `.gap(gap)` | The layout gap between items; default `spacing` |
| `.item(id, radius, content)` | One shape around `content`, laid out in a row; `radius` is capped at half its height |
| `GlassContainerStyle::clear` | `false`; `true` asks a platform that draws the glass itself (macOS 26) for the clear glass. Where the kit draws a flat fill, it ignores it |

1. Each item measures its frame.
2. Where the system draws the glass (macOS 26 and later, or a compositor that
   serves it), the container declares one glass per item and the system merges
   the shapes nearer than `spacing`.
3. Elsewhere each item gets a flat rounded rectangle of `MEDIA.round_glass`, or
   the window's opaque glass color under Reduce Transparency. The kit blurs
   nothing and does not morph the shapes.

## Glass on any view

`view.glass_effect(Glass::REGULAR, Shape::Capsule)` puts glass behind one
view, as SwiftUI's `glassEffect(_:in:)` does.
It is a `GlassContainer` of one item, so it takes the native glass on macOS 26
and later and a flat fill elsewhere, as the container does.

```rust
Text::new("Capsule").padding(14.0).glass_effect(Glass::REGULAR, Shape::Capsule)
```

| Item | What it is |
|---|---|
| `Glass::REGULAR`, `Glass::CLEAR` | The variant; the flat fallback ignores `CLEAR` |
| `.glass_effect(glass, shape)` | `Capsule` rounds to half the height, `Circle` is centered and square; `RoundedRectangle` takes its radius; an uneven shape takes its largest corner |

- The view draws in the chrome above the glass, so a subtree (a stack with
  buttons) works. Hit testing is the view's.
- On macOS each glass is its own native view with its own radius and variant,
  so a glass inside another glass composes as in SwiftUI. The compositor
  request of Malaysia holds one radius and one variant per chrome. Sibling
  glasses are separate chromes, up to 8 per window on macOS, counting the
  sidebar's and the inspector's; later ones get no glass.
- `Shape::Circle` is the largest circle centered in the view. An uneven shape
  takes its largest corner. Under Reduce Transparency the system's glass draws
  its own solid; a glass the kit draws is the toolbar's plain fill ([comparison with SwiftUI](../research/glass-effect-comparison.md)).
- `tint`, `interactive`, `glassEffectUnion` and `glassEffectID` are not built;
  `GlassContainer` is the merge.

## Compositing groups

`CompositingGroup` draws its children into one layer and runs an effect over the
layer ([ADR 0103](../decisions.md)). Freya paints one node at a time, so the kit
paints the tree itself: its own pass replaces Freya's
`RenderPipeline::render` and paints every scene as before until a group
appears.

| Item | What it does |
|---|---|
| `CompositingGroup::new(effect).child(view)` | The group; its root is a plain container |
| `GroupEffect::Opacity(a)` | The layer at opacity `a`: children that overlap show no seam |
| `GroupEffect::Blur(radius)` | A Gaussian blur in points; the layer grows by three radii |
| `GroupEffect::ColorMatrix(m)` | A 4x5 row-major color matrix, as Skia reads it |
| `GroupEffect::ScrollEdge { depth, progress, dark }` | The pocket of a scroll view under a toolbar: the first `depth` points blurred (`SCROLL_POCKET_BLUR`) and toned to `scale * content + offset` (`SCROLL_POCKET_*`, measured per appearance), over the unblurred content, shown by `progress`. The edge is a hard step, as in macOS |
| `GroupEffect::Shader(ShaderEffect::new(sksl, uniforms))` | An SkSL image filter: `uniform shader content;` is the layer; uniforms bind by name ([P2](../research/shader-needs.md#prerequisites)); `time` is the seconds since the group appeared |

- A group paints at the place of its root; an overlay under it paints in the
  main pass, outside the layer.
- Groups nest: an inner group paints inside the outer one.
- A node with a shadow takes an unbounded layer: Freya keeps the reach of a
  shadow private.
- `progress` of a scroll edge is the app's: move it with `with_animation` and `use_animated` ([14](14-animations.md#implicit-animation)).
- Reduced motion does not stop a `time` uniform: the app decides what to do with
  it.

✗ `Opacity` on each child: the overlap shows both colors.
✓ `CompositingGroup::new(GroupEffect::Opacity(0.5))` around both.

## Mesh gradient

SwiftUI: `MeshGradient(width:height:points:colors:)`. The program is
[`recipes/mesh_gradient.rs`](../../crates/bk/examples/mesh_gradient.rs).

`MeshGradient::new(width, height, points, colors)` fills its parent with a grid
of `width` by `height` colors. `points` and `colors` run row by row; a point is
in unit space, (0, 0) the top leading corner and (1, 1) the bottom trailing one.
A mesh whose lists do not hold `width * height` items draws nothing.

1. Each cell blends its four colors in sRGB, eased with `smoothstep`, so a
   color holds around its point. `.smooths_colors(false)` blends in straight
   lines.
2. The edges between points are straight; SwiftUI's Bézier control points are
   not offered.
3. To animate it, pass other points or colors on each render, with
   `use_timeline` ([8](08-windows.md#timers)).

Against SwiftUI's mesh on macOS 27.2, 361 points of a 3 by 3 mesh differ by 12
levels of 255 on average and 24 at most; a straight blend differs by 22
([shader needs](../research/shader-needs.md)).

Next: [17. Languages](17-languages.md).
