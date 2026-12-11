# Hidden and transparent title bars

**Goal:** give a window one of macOS's hidden or transparent title bar designs
with the kit's client-side `Titlebar`, so it looks and behaves as on macOS.
**Scope:** from the AppKit or SwiftUI style an app copies to the kit code that
opens it, on macOS and on Linux under Malaysia. It ends where
[9. Titlebars](09-titlebars.md) starts: the bar's layout, items, full screen
and traffic lights are there, the window styles in
[8. Windows](08-windows.md#window-style).
**Reader:** anyone who ports a Mac window design to the kit.
**Input:** the SwiftUI or AppKit code of the design.
**Output:** a window opened with `WindowStyle` and a `Titlebar`, one example
per design in `crates/bk/examples/`, and the gaps the kit still has.

## Steps

1. Find the design in [Styles and the kit](#styles-and-the-kit). Read its
   SwiftUI and AppKit column to make sure it is the one you copy.
2. Open the window with the `WindowStyle` of its row. Every design but the
   system title bar and the plain window is `WindowStyle::HiddenTitleBar`.
3. Put the `Titlebar` of its row at the top of the root view, or over the
   content for full-size content ([Full-size content](#a-full-size-content)).
4. Run the example of the row on macOS and on Linux and compare it with the
   macOS result column.
5. Check the row's gaps in [Gaps](#gaps) before you promise a pixel match.

## How macOS builds these bars

- `NSWindow.StyleMask.fullSizeContentView` lets the content view fill the whole
  window under the title bar. It works only on a titled window
  ([Apple](https://developer.apple.com/documentation/appkit/nswindow/stylemask-swift.struct/fullsizecontentview)).
- `titlebarAppearsTransparent` stops the title bar drawing its background
  ([Apple](https://developer.apple.com/documentation/appkit/nswindow/titlebarappearstransparent));
  `titleVisibility = .hidden` hides the title
  ([Apple](https://developer.apple.com/documentation/appkit/nswindow/titlevisibility-swift.property)).
- `.unifiedTitleAndToolbar` has no effect: every window with a toolbar is
  unified
  ([Apple](https://developer.apple.com/documentation/appkit/nswindow/stylemask-swift.struct/unifiedtitleandtoolbar)).
- `NSWindow.ToolbarStyle` places the toolbar: `.unified` next to the title,
  `.unifiedCompact` the same with reduced margins, `.expanded` below the title,
  `.preference` below the title with centred items, `.automatic` lets the
  system choose
  ([Apple](https://developer.apple.com/documentation/appkit/nswindow/toolbarstyle-swift.enum)).
- `titlebarSeparatorStyle` picks the line between bar and content
  ([Apple](https://developer.apple.com/documentation/appkit/nswindow/titlebarseparatorstyle)).
- `NSTitlebarAccessoryViewController` adds a view to the title bar–toolbar
  area
  ([Apple](https://developer.apple.com/documentation/appkit/nstitlebaraccessoryviewcontroller)).
- SwiftUI wraps these. `.windowStyle(.hiddenTitleBar)` hides the title and the
  bar's backing
  ([Apple](https://developer.apple.com/documentation/swiftui/windowstyle/hiddentitlebar));
  `.titleBar` is the default
  ([Apple](https://developer.apple.com/documentation/swiftui/windowstyle/titlebar));
  `.plain` (macOS 15) has no bar
  ([Apple](https://developer.apple.com/documentation/swiftui/windowstyle/plain)).
  `.windowToolbarStyle(_:)` takes `.unified(showsTitle:)`, `.unifiedCompact`
  and `.expanded`
  ([Apple](https://developer.apple.com/documentation/swiftui/scene/windowtoolbarstyle(_:))).
- macOS 15 adds `.toolbarBackgroundVisibility(_:for:)`
  ([Apple](https://developer.apple.com/documentation/swiftui/view/toolbarbackgroundvisibility(_:for:))),
  `.containerBackground(_:for: .window)`
  ([Apple](https://developer.apple.com/documentation/swiftui/containerbackgroundplacement/window)),
  `.windowBackgroundDragBehavior(_:)`
  ([Apple](https://developer.apple.com/documentation/swiftui/scene/windowbackgrounddragbehavior(_:)))
  and `.windowToolbarFullScreenVisibility(_:)`
  ([Apple](https://developer.apple.com/documentation/swiftui/view/windowtoolbarfullscreenvisibility(_:))).
- macOS 26 puts Liquid Glass on the bars. Scrolling content fades under them
  with a scroll edge effect, `.soft` or `.hard`
  ([Apple](https://developer.apple.com/documentation/swiftui/scrolledgeeffectstyle)).
  Apple asks apps to drop custom bar backgrounds and to declare safe areas, so
  the system places the window controls
  ([Adopting Liquid Glass](https://developer.apple.com/documentation/technologyoverviews/adopting-liquid-glass)).
- Panels are `NSPanel`s; `.utilityWindow` and `.hudWindow` give the short
  utility bar and the dark HUD
  ([Apple](https://developer.apple.com/documentation/appkit/nswindow/stylemask-swift.struct/hudwindow),
  [HIG Panels](https://developer.apple.com/design/human-interface-guidelines/panels)).

The kit's `HiddenTitleBar` is the first three together: titled,
`fullSizeContentView`, a transparent bar with the title hidden and no
separator (`crates/bk/src/platform/macos/frame.rs` and `mod.rs`). Once a
`Titlebar` draws, it adds an empty `NSToolbar` in the matching style, so the
native lights move to where the kit's row expects them
([8](08-windows.md#window-style)).

## Styles and the kit

Heights and light positions come from chapters 8 and 9 and from a headless run
of `Titlebar` in a 600 px window (`freya_testing`, 2026-12-10): the bar is 52
unified, 40 compact, 68 expanded (28 + 40), 32 titled (no items) and 32
close-only; the lights start 12 in on a 40 bar and 9 on a 32 bar. A compact
bar centres an 80 px `Principal` item at x 260. The Linux column was checked on screen
under Malaysia, nested in sway, on 2026-12-10. The macOS column is not: it
comes from chapters 8 and 9 and the code.

| Design | SwiftUI / AppKit | Kit | macOS | Linux / Malaysia | Example |
|---|---|---|---|---|---|
| System title bar | `.windowStyle(.titleBar)`; `.titled` | `WindowStyle::TitleBar`, no `Titlebar` | AppKit's 32 px bar, title after the lights at x 85; content below it | The kit's 32 px titled bar, title at x 85; `Bar::Titlebar` | `window_designs -- title-bar` |
| Hidden, no bar | `.hiddenTitleBar`; `.fullSizeContentView`, transparent, title hidden | `HiddenTitleBar`, no `Titlebar` | Native lights at (8, 8); content 32 below the top | In an `Application`, the kit's lights at (9, 9) on a 32 px strip that drags the window | `window_designs -- hidden-title-bar` |
| (a) Hidden, full-size content | `.hiddenTitleBar` + `.ignoresSafeArea()`; `.fullSizeContentView`, transparent, title hidden | `HiddenTitleBar`, a `Titlebar` with `.shows_title(false)` and `.toolbar_background_visibility(Hidden)` laid over the content | Native lights over the content at (9, 9) | The kit's lights over the content at (9, 9); the 32 px bar drags the window | `hidden_title_bar` |
| (b) Unified with title | `.toolbar { }`, `.unified`; `.unified` | `HiddenTitleBar`, `Titlebar` with items or `.toolbar_style(Unified)` | 52 px; native lights at (18, 18); AppKit's bar under the row over still content | 52 px drawn by the kit; `Bar::Unified` | `window_designs` |
| (c) Unified compact | `.unifiedCompact`; `.unifiedCompact` | `.toolbar_style(UnifiedCompact)` | 40 px; lights at (11, 12) | 40 px; `Bar::UnifiedCompact` | `window_designs -- compact` |
| (d) Expanded | `.expanded`; `.expanded` | `.toolbar_style(Expanded)` | AppKit draws the 28 px title row, the kit the 40 px toolbar row | The kit draws both rows; `Bar::Titlebar` | `window_designs -- expanded` |
| (e) Sidebar and toolbar | `NavigationSplitView` + `.toolbar` | `SplitView`, `Sidebar::traffic_lights(true)`, `Titlebar::with_sidebar(true)` | Lights in the sidebar; 52 px bar over the detail | Same layout, the kit's lights | `notes_sidebar` |
| (f) HUD or utility panel | `UtilityWindow`; `NSPanel` with `.utilityWindow` or `.hudWindow` | `UtilityWindow`, or `WindowOptions::hud(true)`; `Titlebar` turns close-only | Utility: AppKit's panel. HUD: an `NSPanel` with `.hudWindow` | 32 px close-only bar (22 for a panel), dark content on `HUD_BACKGROUND`, blurred | `hud_panel` |
| (g) Document, transparent bar with its title | `.titled`, `titlebarAppearsTransparent`, title visible, content under the bar | `HiddenTitleBar`, `Titlebar::new().toolbar_background_visibility(Hidden)`, no items | 32 px clear bar, title after the lights at x 85, native lights at (9, 9) | Same, drawn by the kit | `document_window` |
| Plain | `.windowStyle(.plain)` | `WindowStyle::Borderless` | No bar, no lights, never key | No frame; the content only | — |
| Toolbar on hover | `.windowToolbarFullScreenVisibility(.onHover)` | `WindowOptions::window_toolbar_full_screen_visibility(OnHover)` | No bar at rest in full screen | Ignored; focus mode slides the bar in | `window_designs -- on-hover` |

Run any of them with `cargo run -p bk --example <name>`.

## Each design

### (a) Full-size content

The content fills the window and the bar floats over it with no fill, as a
media or landing window. Lay the `Titlebar` over the content with an absolute
position, not above it:

```rust
rect()
    .expanded()
    .child(artwork)
    .child(
        rect()
            .position(Position::new_absolute().top(0.0).left(0.0))
            .width(Size::fill())
            .child(
                Titlebar::new()
                    .shows_title(false)
                    .toolbar_background_visibility(Visibility::Hidden),
            ),
    )
```

`Visibility` is `bk::views::table::Visibility`; `Position` is torin's. A
`Backdrop` under the content plays the role of `.containerBackground(for:
.window)` ([15](15-backdrops-and-media.md#backdrop)). Open the window with
`run_window`: an `Application` window with `HiddenTitleBar` keeps 32 px free
above a view until a `Titlebar` reports its height
([8](08-windows.md#window-options)).

Without a `Titlebar` macOS keeps its lights at (8, 8), as SwiftUI's
`.hiddenTitleBar`; on Linux an `Application` draws the kit's at (9, 9) on a
32 px strip that drags the window. A `run_window` window has neither: lay the
`Titlebar` over the content to give both systems lights and a drag area.

### (b), (c), (d) Unified, compact and expanded

Pick the bar with `.toolbar_style(..)`; drop the title with
`.shows_title(false)`. The code of each is in
[9, Each design and its code](09-titlebars.md#each-design-and-its-code).

### (e) Sidebar and toolbar

The sidebar holds the lights and the bar sits over the detail
([9, Sidebar](09-titlebars.md#sidebar), [10](10-sidebar.md)).

### (f) HUD and utility panels

`WindowOptions::hud(true)` gives the window the dark scheme and the HUD
background, and its `Titlebar` turns close-only. `UtilityWindow` opens a panel
with AppKit's 22 px utility bar
([8, Utility windows](08-windows.md#utility-windows)):

```rust
WindowOptions::new("Adjust", "com.example.adjust")
    .size((280, 160))
    .hud(true)
```

### (g) Document window

A titled window with a transparent bar keeps its title where a titled bar has
it: after the lights, as macOS 26 draws it. A `Titlebar` with no items is that
32 px bar:

```rust
Titlebar::new().toolbar_background_visibility(Visibility::Hidden)
```

To centre the title, as before macOS 26, set
`TitlebarStyle::title_alignment` to `Some(Alignment::Center)`.

Put a `ScrollView` with `.edge_effect(true)` under it, so the page fades under
the bar as under macOS 26's soft scroll edge effect
([5](05-controls.md#scrolling)).

## On Linux and Malaysia

The kit draws every bar and its lights. The `Titlebar` declares its kind with
`limitless_window_style_v1.set_bar`, and Malaysia rounds the window with that
bar's radius ([9, Linux and Malaysia](09-titlebars.md#linux-and-malaysia)).
Under another compositor the kit draws the frame lines itself
([8](08-windows.md#window-style)).

## Gaps

Found while writing this document; those fixed on 2026-12-10 are gone from the
list (compact `Principal`, `title_alignment`, the transparent titled bar, the
Linux system bar, the bare hidden bar's lights, `hud(true)` on macOS, the
expanded title under Malaysia).

1. **No `ignoresSafeArea`.** An `Application` window with `HiddenTitleBar` and
   no `Titlebar` keeps 32 px free above its view. Full-size content needs
   `run_window` or an overlaid `Titlebar`.
2. **The bare hidden bar's lights sit at (9, 9) on Linux**, a point from
   SwiftUI's (8, 8): the kit uses the titled bar's place. A `run_window`
   window with no `Titlebar` still has no lights on Linux.
3. **The HUD panel is not checked on screen on macOS.** The kit paints the
   dark window background over AppKit's HUD material.
4. **No `windowBackgroundDragBehavior`.** Only the bar moves the window; an app
   adds `titlebar::use_window_drag(fixed)` to its own areas.
5. **`NSTitlebarAccessoryViewController` is internal.** The kit uses it for the
   full-screen row; an app cannot add its own accessory.
6. **`titlebarSeparatorStyle`:** `.hairline(true)` is `.line` and a hidden
   background is `.none`; `.shadow` and `.automatic` have no form.
7. **`.toolbarBackgroundVisibility(.visible)`** has no effect: only `Hidden`
   changes the bar.
