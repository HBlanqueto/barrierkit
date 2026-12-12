# Reduce Transparency on macOS 26 and 27

**Goal:** know what each macOS surface draws when Accessibility ▸ Display ▸ Reduce Transparency is on, and what BarrierKit and Malaysia must change to match.
**Scope:** macOS 27.2.1 (Darwin 27.2.0), 2560 x 1440 at scale 1, wallpaper tinting off. It starts at the system switch and ends at the gap list. Increase Contrast is out of scope; its solids are in [`macos-materials.md`](macos-materials.md#104-states-and-accessibility).
**Reader:** whoever changes a material, a glass, a popup, the menu bar or the Dock in BarrierKit (`crates/bk`, `crates/ctappearance`, `crates/ctdesign`) or Malaysia (`malaysia-compositor`, `malaysia-shell`).
**Input:** Apple's documentation and WWDC talks below; the screen captures of `fushi-lab/compare-2026-12-10/captures` (`rt-*` with the switch on, `blur-*` with it off) and their audits in `../audit`; one capture of the screen on 2026-12-10, `fushi-lab/rt-research/screen-dark-rt.png`; Malaysia's `ROADMAP.md` (steps 50 to 75).
**Output:** per element, what is opaque and what still shows what lies behind it, with its colours, rim and shadow; then the gap list with the file to change.

## Steps

1. Read the switch, never set it: `defaults read com.apple.universalaccess reduceTransparency` (1 on 2026-12-10, appearance Dark).
2. Capture without interaction: `screencapture -x <file>` for the screen, `screencapture -x -o -l <wid>` for a window.
3. Read raw pixels: `ffmpeg -i <png> -f rawvideo -pix_fmt rgb24 <raw>`, then index `(y * width + x) * 3` in Python.
4. For each surface compare a pixel just inside the edge with one just outside, and the same inner point over grounds of different colour. A surface is opaque when its inner pixel does not move with the ground.
5. Measure the width of what shows through across a sharp edge of the ground (10 to 90 % of the change). A blur of sigma `s` gives `2.563 s`.

## What Apple documents

- `accessibilityDisplayShouldReduceTransparency`: "don't use semitransparent backgrounds in the user interface. For example, use only opaque windows." ([NSWorkspace](https://developer.apple.com/documentation/appkit/nsworkspace/accessibilitydisplayshouldreducetransparency))
- SwiftUI: with the value true, "UI (mainly window) backgrounds should not be semi-transparent; they should be opaque." ([EnvironmentValues](https://developer.apple.com/documentation/swiftui/environmentvalues/accessibilityreducetransparency))
- Mac User Guide: the switch replaces "the transparent effect used on some backgrounds in macOS with a solid background". ([Apple Support](https://support.apple.com/guide/mac-help/change-display-settings-for-accessibility-unac089/mac))
- Liquid Glass: Reduce Transparency "makes Liquid Glass frostier and obscures more of the content behind it"; Increase Contrast makes elements "predominantly black or white" with a contrasting border; both apply to every Liquid Glass element. ([Meet Liquid Glass, WWDC25 219](https://developer.apple.com/videos/play/wwdc2025/219/))
- HIG Materials: the regular and clear variants "can differ in response to" settings that reduce transparency or increase contrast. Pick a material by use, never by the colour it shows. ([HIG Materials](https://developer.apple.com/design/human-interface-guidelines/materials), [NSVisualEffectView](https://developer.apple.com/documentation/appkit/nsvisualeffectview))

"Frostier" is the key word: Apple does not promise a flat colour for glass. The measurements below show that the menu bar is flat, while the menus and the dark Dock still carry the colour of what is behind them.

Press reports on macOS 26 agree on the menu bar and disagree on the rest. The menu bar turns opaque and the wallpaper stops showing through widgets, Control Center and the Dock ([TidBITS](https://tidbits.com/?p=71909)). On 26.1 the switch is reported to act only on the menu bar and Control Center, with glass left in some title bars, sidebars and search fields ([OSXDaily](https://osxdaily.com/2025/11/04/reduce-transparency-does-not-work-in-macos-tahoe-26-1/)). In light it restores "the traditional menu bar and Dock" ([Eclectic Light](https://eclecticlight.co/2025/11/05/appearance-revisited-get-tahoe-26-1-looking-in-better-shape/)). These are hints. The values below come from 27.2.1.

## Per element

Levels are 0 to 255 per channel, encoded sRGB as captured. "Measured" names the capture or the record.

| Element | Opaque or not | Dark | Light | Rim, line, shadow | Source |
|---|---|---|---|---|---|
| Menu bar | Opaque. Over the blue wallpaper (79, 87, 187) the bar reads (32, 32, 32) one pixel from the edge: nothing comes through, not even chroma | `#202020` | `#dadada` | No line and no shadow under it; row 30 is already the window below. Text and glyphs `#ffffff` in dark; vibrancy plays no part | Dark: `rt-research/screen-dark-rt.png`, rows 0 to 29. Light: Malaysia ROADMAP step 72, over black, gray, white, red and blue |
| Menu bar over a full screen Space | Opaque | `#000000`, white text | `#000000`, white text | No line; 30 px tall | ROADMAP step 74 |
| Pull-down menus and context menus | Luma is fixed; chroma still shows, blurred. Over the dark window the fill is 25. Over a white page it stays (25, 25, 27). Over a blue folder it is (21, 26, 32), over Sonoma's green (23, 28, 8). Across Sonoma's edge the blue channel takes 68 px to go from 10 to 90 %, a blur of sigma about 27 px. That is the blur of the window materials. About 15 to 20 % of the ground's chroma comes through. This is the "little blur" the owner sees | `#191919` base | Not measured | 1 px outline `#070707`; a 1 to 2 px highlight at the top edge only (60 to 29), no side rim; a wide, faint shadow (27 to 29 over a ground of 30, over 12 to 17 px) | `rt-dark-6context-finder.png`; audit `menus-info.md` items 4, 5 |
| The same menus with the switch off | For comparison: glass | 45 over the dark window, 76 over a white page | Not captured | | `blur-dark-6context-finder.png` |
| Selected menu row | Not measured | | | | |
| Dock | Dark: near black, but it keeps a ground's chroma. Light: a strong white wash that keeps the ground's hue. The ground is blurred under both: over 20 px black and white stripes the dark fill is flat and the light one ripples ±8 | Over a ground blurred in sRGB: `out_c = 0.462 c² − 0.5424 luma(c²) + 0.0408`, with the Rec. 709 luma of the squared ground (see [Dock fit](#dock-fit)). `#0a`, `#05`, `#02` over black, gray, white; `#4d0000` over `#dc2828`, `#3a0000` over `#bf1a1a`, `#000b00` over `#5a873c` | `out_c = 0.772 c − 0.343 luma + 0.478`: `#757575`, `#b1b1b1`, `#ededed` over black, gray, white; `#fc7d73` over `#bf1a1a`, `#97b97e` over `#5a873c` | A 1 pt outline over the wallpaper along the top and sides (black at 98 % dark, 42 % light); inside it the top row is lighter by 72 (dark) or 98 (light) sRGB levels, the bottom row by 70 or 52, and the next rows in by about 16 or 12, fading over 4 pt. The 1 pt separator is the fill +63 (dark) or −58 (light). All rim values are additive: a colour over the fill misses them by up to 33 | ROADMAP step 72; `fushi-lab/scratch/reduce-transparency/` of 2026-12-11, read colour-managed (`sips -m` to sRGB). Its `px.swift` reads skewed (`#2b2b2b` for the `#202020` bar, `#ae4f31` for the `#bf1a1a` wallpaper) |
| Control Center, notifications, widgets | Reported opaque: no wallpaper shows through | Not measured | Not measured | Not measured | [TidBITS](https://tidbits.com/?p=71909), [OSXDaily](https://osxdaily.com/2025/11/04/reduce-transparency-does-not-work-in-macos-tahoe-26-1/) |
| Spotlight | Not documented, not measured | | | | |
| Window background, content | Opaque, unchanged by the switch | `#1e1e1e` | `#ffffff` | | `icons-list.md` |
| Title bar and toolbar band | Opaque | 30 (`#1e1e1e`, the window colour) | `#ffffff` | Icons view: a 1 px hairline at the band's bottom, `#2e2e2e` dark and `#e5e5e5` light, from the sidebar's edge; none with the switch off. List view: no hairline, band `#1e1e1e` | `icons-list.md` items 2, 3; `appearance-matrix.md` (dark title bar 30) |
| Scroll edge, pocket | Replaced: the band is the window colour plus the hairline above. Nothing blurs under the bar | as above | as above | SwiftUI draws the same hairline (12.5 % of the edge differs when it is missing) | `appearance-matrix.md`, tasks twin |
| Toolbar glass controls (Finder) | The capsules keep their shape and turn opaque | Fill `#191919`, darker than the band; rim `#121212` outside and `#282828` inside | Fill `#ffffff`, rim `#dadada`, a soft 6 to 8 px shadow below | Rim and shadow as listed | `icons-list.md` item 1, `columns-gallery.md` item 3 |
| Toolbar glass group (SwiftUI) | Opaque | `#333333` | `#ffffff` | Not measured | `appearance-matrix.md` |
| Segmented control in a toolbar | Opaque capsule with a grey selection pill | Pill `#2d2d2d` (35 x 24) | Pill `#ebebeb` | | `icons-list.md` item 1 |
| Toolbar search field | The round glass button stays, opaque | Fill `#191919` with the capsule rim | Not measured | | `columns-gallery.md` item 3 |
| Sidebar | Opaque. No blur, and the content under it no longer shows | `#141414` | `#f7f7f7` | | Finder and SwiftUI, `icons-list.md`, `appearance-matrix.md` |
| Popover (`NSPopover`, glass) | Not measured. AppKit follows the switch itself | | | | `appearance-matrix.md` |
| Sheet | Opaque | 30 | 255 | Veil on the parent as with the switch off | `appearance-matrix.md`, `macos-materials.md` 10.4 |
| Alert | Not measured with the switch on. With it off Finder's rename alerts read a flat (45, 45, 46) in dark | | | | `04-appearance-and-tokens.md`, `MATERIAL_ALERT_TINT_DARK` |
| Tooltip | Opaque `toolTip` material (a real tooltip draws exactly this material) | 56 | 246 | Not measured | `macos-materials.md` 10.4 and 13 |
| Get Info and other plain windows | Opaque, as with the switch off | bg 30, title bar 30 | | | `menus-info.md` |
| `NSVisualEffectView` materials in an app's window | Every blurred material is a flat solid. Menu 236/50, popover 234/44, sidebar 246/56, HUD 228/38 (light/dark). These are not what a real menu, popover or sidebar draws | | | | `macos-materials.md` 10.4 |
| List and icon selection | Unchanged: same fill with the switch on and off | `#4659c8` | `#4d63d8` | Inactive pill `#464646` | `icons-list.md`; the `selection` material is the same under the switch, `macos-materials.md` 10.5 |
| Sidebar glyph tint | System blue, a little darker with the switch | `#0c86ff` (off: `#1791ff`) | `#006ef2` (off: `#006bef`) | | `icons-list.md` item 4 |
| Tab bars | Not measured | | | | |

### What still shows through

- **Menus.** The luma is pinned at 25 in dark. A blurred chroma of the ground stays, so a menu over a green picture turns olive and one over a blue folder turns slate.
- **Dark Dock.** Near black over grays. Over a saturated ground it keeps a strong share of the ground's own colour (`#4d0000` over red).
- **Light Dock.** A white wash over the blurred ground, which keeps its hue.
- **Everything else measured is flat:** the menu bar, title bars, sidebars, sheets, tooltips, the toolbar capsules.

## Dock fit

The dark Dock keeps more of a ground's chroma the higher that channel is: `#bf1a1a` gives 58 in red, `#dc2828` gives 77. No affine mix of `c` and its luma in sRGB fits both with the grays (best: 9 on `#bf1a1a`, or 7 everywhere), nor does one in linear sRGB, Display P3 or BT.2020 (6 at best). Mixing the squared ground fits; the result is not re-encoded. Light keeps power 1: squared, it misses white by 18.

`out_c = clamp(m0 · c^m3 + m1 · luma(c^m3) + m2)`, `c` in 0 to 1, sRGB encoded, after the blur. Error is the largest channel difference in levels; a measured 0 is clipped, so a model at or below 0 matches it.

| Ground | macOS 27.2.1 | Old `[0.466, −0.516, 0.038]` | Error | New `[0.462, −0.5424, 0.0408, 2]` | Error |
|---|---|---|---|---|---|
| red `#bf1a1a` | `#3a0000` | `#430000` | 9 | `#3b0000` | 1 |
| green `#5a873c` | `#000b00` | `#000b00` | 0 | `#000b00` | 0 |
| stripes, 50 % gray | `#060606` | `#030303` | 3 | `#050505` | 1 |
| gradient `#266526` | `#000d00` | `#000e00` | 1 | `#000c00` | 1 |
| gradient `#2f7b31` | `#000d00` | `#000f00` | 2 | `#000d00` | 0 |
| gradient `#46a042` | `#000d00` | `#000f00` | 2 | `#000f00` | 2 |
| black (12-10) | `#0a0a0a` | `#0a0a0a` | 0 | `#0a0a0a` | 0 |
| white (12-10) | `#020202` | `#000000` | 2 | `#000000` | 2 |
| red `#dc2828` (12-10) | `#4d0000` | `#480000` | 5 | `#4a0000` | 3 |
| blue `#2846dc` (12-10) | `#00054f` | `#00044a` | 5 | `#000452` | 3 |

Malaysia's `finish.frag` needs `uniform vec4 channel_mix;` and, before the mix, `vec3 ground = pow(color, vec3(channel_mix.w));`, mixing `ground` and `dot(ground, weights709)` in place of `color`. `material.rs` takes `mix: [f32; 4]` with `UNMIXED` `[1.0, 0.0, 0.0, 1.0]`, and `mod.rs` declares `channel_mix` as `UniformType::_4f`.

## Gap list

State of the code: BarrierKit `c742f5a` plus the working tree of 2026-12-10, which another session is still editing (`glass.rs`, `theme.rs`, `popups.rs` and the styles show uncommitted changes). Malaysia `68dfc45` on `the-culling-branch`. Before each fix, check whether that session committed it.

| Element | BarrierKit today | Malaysia today | Fix |
|---|---|---|---|
| Menu bar | `ShellPalette` `_OPAQUE` takes `shell-bar-reduced` `#202020` / `#dadada` (`ctdesign/tengen/tokens.json:169,361`; `ctdesign/build.rs:688-700`) | The shell paints `palette.bar` (`malaysia-shell/src/menubar/mod.rs:74-104`); `full_screen_bar` black | None. It matches |
| Pull-down and context menus, macOS | The working tree paints the opaque `MENU_*_OPAQUE` (bg `bg-raised`: `#191919` dark, `#ffffff` light) under the switch (`bk/src/theme.rs:44`, `over_glass`). The panel is still an `NSVisualEffectView` `.menu`, with the dark `TITLEBAR_SYSTEM_VEIL` added in every mode (`bk/src/platform/macos/popups.rs:319-358`). The audit measured a fill of 50 and a 70/54 rim before this change | — | Done 2026-12-10 for a dark menu with no arrow: no veil, the effect view's layer takes a 1 px `GLASS_MENU_REDUCED_OUTLINE_DARK` border and a 1 px `GLASS_MENU_REDUCED_HIGHLIGHT_DARK` line along the top, over the kit's `#191919`; the material stays under the fill and the chroma is not kept. Light and arrowed menus are unchanged. The original plan: 1. Keep `#191919`. 2. In `popups.rs`, when `reduce_transparency` is on, skip the veil and give the panel a plain layer: background `#191919`, `borderWidth` 1 in `#070707`, and a 1 px top highlight about `#3c3c3c`. This removes the material's light 70/54 rim. 3. Optional: keep a 15 to 20 % blurred chroma, for example a `.menu` effect under a 85 % `#191919`, then check it against `rt-dark-6context-finder.png`. 4. Measure the light menu before trusting `#ffffff` |
| Pull-down and context menus, Malaysia | Linux keeps asking for the material under the switch (`COMPOSITOR_DRAWS_REDUCED = true`, `bk/src/platform/linux/mod.rs:48`) | Draws `MATERIAL_MENU_REDUCED_*`, 236/50, the `NSVisualEffectView` material (`malaysia-compositor/src/effects/blur/material.rs:141-142`). A real menu is 25 in dark, so the menu is twice as light | Done 2026-12-10: the menu kind's dark reduced fill is `MENU_DARK_OPAQUE.bg` (`bg-raised`, 25); its rim (`MENU_LINING_DARK`) is unchanged; light keeps 236; the chroma is not kept. The original plan: `blur/material.rs`: give the menu kind the real menu's reduced fill, 25 in dark, through a new `ctdesign` token (`MENU_REDUCED_DARK`) rather than the material's. For the chroma, keep the backdrop for this kind under the switch (`effects/mod.rs:319` drops every backdrop now) and add the luma-free chroma at about 0.18 after the 27 px blur. Light: measure first |
| Dock, dark | `DOCK_REDUCED_MIX_DARK`, the squared form above; its fourth value is the power, 2 (1 in `DOCK_REDUCED_MIX_LIGHT`) | `finish.frag` mixes the ground itself with the first three values of a `vec3` | Take the mix as a `vec4` and raise the ground to its `w` first ([Dock fit](#dock-fit)) |
| Dock, light | `shell-dock-reduced` clear (`#00000000`) and `DOCK_REDUCED_MIX_LIGHT` | The shell paints the old 53 % veil over a sharp wallpaper; the compositor draws no light backdrop | Draw the light Dock like the dark one, with `DOCK_REDUCED_MIX_LIGHT` |
| Dock rim and separator | `DOCK_REDUCED_OUTLINE_*`, `DOCK_REDUCED_RIM_*`, `DOCK_REDUCED_RIM_GLOW_DEPTH`, `DOCK_REDUCED_SEPARATOR_*` | None; the separator is `tile` (`bg-control`) | Add the rim and separator offsets in the compositor, keep the wash off the outline row, and draw the outline over the wallpaper. The shadow is not measured |
| Title bar and toolbar band, macOS | Beside a sidebar the bar takes no veil under the switch, and `bar_fill` paints `TopGlass`'s tint, the window colour outside a `Backdrop` (`bk/src/modifiers.rs` `bar_fill`). Over a scroll view that reaches under it the kit draws the 1 px `TOOLBAR_LINE_*` (`bk/src/titlebar.rs` `pocket_line`) | — | Done 2026-12-10: Fushi reads `#1e1e1e` in all four views, with the line in icons and columns (`#2f2f2f` against Finder's `#2e2e2e`: `#ffffff13` over 30 gives 47) and none in list and gallery (`after-rt-dark-*-fushi.png`). Light not recaptured: expected `#ffffff` with `#e5e5e5`. Finder's line also crosses its sidebar (`#242424` / `#dedede`); since 2026-12-10 a `Sidebar` with the lights draws the same `TOOLBAR_LINE_*` under the bar in every view (`bk/src/sidebar.rs` `bar_line`), about 38 over `#141414` in dark and `#dedede` in light, not captured |
| Scroll edge, Malaysia | Kit asks for `hard_edge` once content has scrolled; under the switch it draws the pocket line itself, as on macOS (`bk/src/titlebar.rs` `pocket_line`) | The strip is the window colour with no line of its own (`malaysia-compositor/src/effects/mod.rs` `push_regions`) | Done 2026-12-10 in the kit, for both platforms; not captured under Malaysia |
| Toolbar glass capsules, macOS | The working tree keeps `native_glass()` true under the switch (`bk/src/glass.rs:33-41`), so `NSGlassEffectView` draws AppKit's opaque capsule, as Finder | — | Recapture `rt-dark-1icons` and `rt-light-1icons` to confirm `#191919` with rim `#121212`/`#282828`, and the light shadow |
| Toolbar glass capsules, Malaysia | Kit asks for the glass | `reduced_fill` gives regular glass 255/51 and clear 64/21 (`blur/glass.rs:142-157`). A `toolbar_group` falls back to the generic look under the switch (`glass.rs:184`). Finder's capsule is 25 (`#191919`) with a dark outer and light inner rim; SwiftUI's group is 51 | Done 2026-12-10 with `GLASS_TOOLGROUP_REDUCED_*` and `GlassRim::toolbar_group_reduced_dark`; the light shadow is not drawn (the rim table cannot tell the bottom from the top). The original plan: `blur/glass.rs` `look`: for `Place::ToolbarGroup` under the switch in dark use 25, with a 1 px rim of 18 outside and 40 inside. Keep 51 for the generic glass. In light add the soft shadow below |
| Segmented control | `GLASS_CONTROL.selected_reduced_*` 235/45 under the switch (`bk/src/styles/segmented_control.rs:118-122`, `ctdesign/src/lib.rs:1931-1932`) | Draws what the kit sends | None. It matches `#ebebeb` / `#2d2d2d` |
| Search field | On glass it follows the toolbar capsule | As capsules | Covered by the capsule fixes |
| Sidebar | `sidebar-bg-reduced` `#141414` / `#f7f7f7`; no inactive tint under the switch (`bk/src/styles/sidebar.rs:33-37`) | `MATERIAL_SIDEBAR_REDUCED_*` 20/247 (`blur/material.rs:49,65`) | None. It matches |
| Popover | macOS: a real `NSPopover`, AppKit follows the switch | `MATERIAL_POPOVER_REDUCED_*` 234/44, the window material's value, while the real popover is glass (`blur/material.rs:169-170`) | Measure an `NSPopover` with the switch on, then put its value in `ctdesign` and use it in `material.rs` |
| Sheet | `NSWindow` sheet, 30/255 | `MATERIAL_SHEET_REDUCED_*` 30/255 | None |
| Alert | Takes the alert tint | `MATERIAL_ALERT_TINT_DARK` (45) also under the switch (`blur/material.rs:207`) | Measure a Finder alert with the switch on |
| Tooltip | macOS panel `.toolTip` material: AppKit's solid, 246/56 | `MATERIAL_TOOL_TIP_REDUCED_*` 246/56 | None |
| Selection | Unchanged by the switch | Unchanged | None |
| Sidebar glyph tint | `#5c79f5` derived accent in every mode (`ctappearance/src/accent.rs:28`) | Same | Outside this switch: use system blue, `#0c86ff` dark and `#006ef2` light with the switch on (`icons-list.md` item 4) |
| Control Center, notifications, Spotlight | — | Not measured on macOS | Measure first |

## Not measured

- Light menus, the selected menu row, and pull-down menus (as opposed to context menus) with the switch on.
- The Dock's shadow with the switch on.
- `NSPopover`, alerts, Control Center, notifications, Spotlight and tab bars with the switch on.
- Whether the menus' chroma uses the same matrix in light.
