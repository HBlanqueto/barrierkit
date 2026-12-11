# Liquid Glass in Finder: an inventory

## Goal and scope

This document lists every place where one Finder browser window on macOS 27.2.1 draws Liquid Glass, or a material that sits where glass would. For each place it gives the glass, its shape, rim, lens, shadow, what it merges with and every animation, so the Malaysia compositor and BK can reproduce it.

It starts at the window's toolbar and ends at the scroll-edge effect under its bars. It covers fourteen places, one section each. It does not cover the desktop shell (Dock, menu bar, Control Center): those are in [macos-blur.md](macos-blur.md). It does not repeat the glass model; it links to it.

## Reader

The engineers of the Malaysia compositor, who draw the glass on Linux, and of BK's Linux backend, who declare it.

## Inputs and outputs

- **Inputs:** the research files of BK and Fushi listed in [Sources](#sources), and the tokens in `crates/ctdesign/tengen/tokens.json`, `components.json`, `crates/ctdesign/build.rs` and `crates/ctdesign/src/lib.rs`. No new capture was made for this file.
- **Outputs:** this file, and a list of the figures that have no token yet (kept outside the repository by the session that wrote it).

## How to read it

1. Each place has a table: property, value, status, source.
2. **measured** means a cited capture or a read of the layer tree gave the number. **inferred** means it was derived; the cell says from what. **missing** means nobody has measured it.
3. Sources are short names with a section: `FM §1` is section 1 of Fushi's `micro-animations.md`. The list is in [Sources](#sources).
4. A spring is written `Spring(duration, bounce)` as in BK: duration = 2π / ω0, bounce = 1 − ζ ([14-animations.md](../barrierkit/14-animations.md#spring)).
5. Times count from the trigger (an Accessibility call in Fushi's lab, a call or an event in BK's probes). Luma values are 0 to 255, Dark appearance unless the row says otherwise.
6. The line **Token:** names the ctdesign constant that holds each figure, or says none. Figures that had no token now live in `components.glass.<place>` (constants `GLASS_<PLACE>_*`) and `shadow.<place>-light|dark` (`GLASS_<PLACE>_<SCHEME>_SHADOW`); a Token line names them after "Added for the compositor". The inputs of the glass filter itself (`glassBackground`) are not in ctdesign: they moved to Malaysia's `ctshell::liquid_glass` on 2026-11-24 ([glossary](../barrierkit/20-glossary.md)).

## Sources

| Short name | File |
|---|---|
| LG | [macos-liquid-glass.md](macos-liquid-glass.md) |
| MAT | [macos-materials.md](macos-materials.md) |
| GEC | [glass-effect-comparison.md](glass-effect-comparison.md) |
| MC | [macos-motion-controls.md](macos-motion-controls.md) |
| MCO | [macos-motion-containers.md](macos-motion-containers.md) |
| MP | [macos-motion-presentation.md](macos-motion-presentation.md) |
| ANI | [macos-animations.md](macos-animations.md) |
| CM | [macos-control-metrics.md](macos-control-metrics.md) |
| COR | [macos-corners.md](macos-corners.md) |
| BLUR | [macos-blur.md](macos-blur.md) |
| SN | [shader-needs.md](shader-needs.md) |
| M26 | [macos-measurements-2026-11-26.md](macos-measurements-2026-11-26.md) |
| FM | `fushi/docs/finder-behavior/micro-animations.md` |
| FA | `fushi/docs/finder-behavior/animations.md` |
| FW | `fushi/docs/finder-window.md` |
| FP | `fushi/docs/finder-behavior/preview-pane.md` |
| FC | `fushi/docs/finder-behavior/content-under-pane.md` |
| B09, B14 | BK chapters [09-titlebars.md](../barrierkit/09-titlebars.md), [14-animations.md](../barrierkit/14-animations.md) |

## Shared model

Every Liquid Glass place below is the same filter: a half-resolution backdrop, a lens along the inward normal, a Gaussian blur by depth, a luma-scaled tone, a rim and shadow table, and a smooth union of a container's shapes (LG §1, §6). Eleven inputs follow the shorter side `m` of the shape (LG §5); below `m` = 64 the regular glass has no blur. The tables give only what differs per place. The compositor's shader is LG §9; the protocol objects are in [limitless-effects.md](limitless-effects.md).

---

## 1. Toolbar groups and single toolbar buttons

Finder's toolbar items are glass capsules on the 52 pt unified bar: View, Group, the shared Share/Edit Tags/Action capsule, Keka (third party), Search. Back/Forward, the view switcher, Search and «»» have their own sections.

| Property | Value | Status | Source |
|---|---|---|---|
| Glass | Regular glass: an `NSGlassEffectView` capsule inside an `NSToolbarPlatterView` | measured | CM "What fixes each size" 1; LG §7 "Window chrome" |
| Variant number | 0 (default style) for a SwiftUI control on its own glass; the platter's own variant was not read | measured / missing | LG §17 |
| Height and shape | 36 pt capsule, radius 18 (unified bar); 24 and 12 compact; 28 and 14 expanded | measured | CM "What fixes each size" 1; FW "Toolbar" (y 8–43) |
| Width | 36 for one button; 36 N + 1 for N ≥ 2; Finder's shared capsule 113 | measured | CM "What fixes each size" 2; FW "Toolbar" |
| Gap between capsules | 6 pt in Finder; 8 in BK's AppKit probe | measured | FW "Toolbar"; CM "What fixes each size" 1 |
| Blur | None: `m` = 36 < 64 | measured | LG §7 "Window chrome"; LG §5 |
| Tone cap (`max-luma`) | 0.6 | measured | LG §7 "Window chrome" |
| Fill seen | Capsule luma 45 over a band of 35–41 (Dark, inactive window) | measured | FM "How it was measured" 5 |
| Lens | Inner refraction −18 px over a 9 px zone | inferred: LG §5 size rule at `m` = 36 | LG §5 |
| Outer refraction | 16 px over 16 px; no displacement seen outside any edge | inferred: LG §5 rule; LG §6.2 saw none | LG §5, §6.2 |
| Rim | A 1 px key and fill line, key light above (angle π/2), lobe spread 1.309 (dark), 1.6755 (light) | measured | LG §4 "highlight" |
| Rim profile | 140 × 34 capsule over gray 128: outline 1 px (128 → 64); top edge 108 (ring), 191 (specular), 185 … 177 over about 8 px; bottom edge a 1 px highlight of 227 over a ring of 107 | measured | GEC §1 |
| Ring shadow | Opacity 0.06, offset 8, stroke 4, blur 5 (read at 200 × 160; not size-ruled) | measured | LG §4 "ring shadow" |
| Drop shadow | Opacity 0.04, radius 4, offset (0, 8) | inferred: LG §5 rule at `m` = 36; offset read at 200 × 160 | LG §4, §5 |
| Merges with | Adjacent bordered buttons share one platter; a flexible space or an unbordered item ends it | measured | CM "What fixes each size" 2 |
| Dividers | Momentary group: 1 × 20 at 22.4 %, 8 from the platter top; select-one group: none | measured | CM "Groups and dividers" |
| Union of shapes | Smoothness = container spacing; smooth minimum with blend 0.8 × spacing | measured | LG §1 item 10, §6 step 7 |
| Finder's container spacing | About 9 pt, between 8.75 and 10. When the overflow capsule splits off Search, the neck on the line between their centres is still joined at 175 ms, with the edges about 3.5 pt apart, and gone at 197 ms; at rest the two sit 4 pt apart with band between their outlines. With the union above, that neck breaks at a gap of 0.4 × spacing. Other neighbouring capsules rest 8 pt apart, glass to glass | inferred (from the measured frames and gaps) | FM §5 strip; 1x bar capture 2026-11-30 |
| Lens on the content above the glass | `glassForeground`: refraction −16 over 16, aberration −5 over 6.6, on views with `_contentLensing` 2; whether Finder's toolbar sets it | measured / missing | LG §3 |

Animations:

| Property | Value | Status | Source |
|---|---|---|---|
| Press under `AXPress` | Fill +20 levels (gain 1, offset +0.078), glyph white (252–255), a capsule of 33–35 × 28 (radius ≈ 14) 4 pt inside the 36 pt one; on and off in one frame; no scale, no lift, no squash | measured | FM §2 "Pressed look" |
| Press with a real pointer: duration, release fade, swell, highlight following the pointer | — | missing | FM "Needs a real pointer" 2; LG §12 |
| Release of a generic glass button | t10 8–35, t50 68–74, t90 146–147, settle 369–370 ms; no single-curve fit | measured (not Finder) | MC §2 |
| Interaction map (forced `_interactionState`) | Hovered: dark gain 0.9276, offset +0.0962; light 0.9328, −0.0262. Pressed: dark 0.9676, +0.0466; light 0.9678, −0.0124 | measured | LG §7 "Interactive" |
| Which map Finder's press equals | The hovered map (within 1.3 levels); the pressed map is 10 levels too dark | measured | FM §2 "Compared with BarrierKit" |
| SwiftUI hover | Adds +20 (dark) or −10 (light) to every channel | measured | LG §17 item 2 |
| Hover in Finder: fill, fade in and out | — | missing | FM "Needs a real pointer" 1 |
| Button's menu-open look | Fill 45 → 64–66 over the whole capsule (Group) or a 30 × 28 disc (Action); one frame | measured | FM §4 |
| Enable and disable | Ink in one frame, 10–22 ms after the selection changes | measured | FM §2 "Disabled to enabled" |
| A group gains or loses a member | Only the glass edge moves: spring ω0 29–33 rad/s, ζ 0.77–0.88 = `Spring(188–214 ms, bounce 0.12–0.23)`; t50 77–95, settle 175–193 ms | measured | FM §5 "Other glass edges" |
| One spring for that family | `Spring(205 ms, bounce 0.15)` | inferred: FM's proposal from the five fits | FM §5 "Compared with BarrierKit" |
| Items leaving or returning, and their neighbours | One frame | measured | FM §5 |
| Items leaving for an opening search field | Each capsule merges into the growing search glass like a drop; its glyph shrinks away (Keka 24 ms, the shared capsule 40–68, Group ≈ 95, View ≈ 151) | measured | FM §1 "Narrow window" |
| Items returning when the field closes | Empty glass capsules first; glyphs fade and grow in over about 100–130 ms; the shared capsule grows 38 → 113 pt from 90 to 290 ms | measured; curve missing | FM §1 "Narrow window" |
| Materialise and dissolve | Not used by Finder's toolbar: items appear in one frame. SwiftUI's generic glass grows from an 8.8 px circle on `.smooth` (90 % at 0.32 s, settled 0.6 s); `materialize` starts at 1.13 × 1.2 of the frame | measured | FM §5; LG §7 "Morphing" |
| Window active ↔ inactive | One frame; enabled glyphs luma 96–116 → 255 | measured | FM §8 |
| Reduce Motion | Glass press and release stop (settle 6–17 ms) | measured (not Finder) | MC §2 |

Token: `GLASS_CONTROL.height` (36), `GLASS_CONTROL.inset` (4); `TOOLGROUP` (`size.toolgroup-h` 38, the item's slot: its glass sits a `HAIRLINE` inside, so the capsule measures 36 from rim to rim, as Finder's does in 1x captures of both bars (2026-11-30); `item-width` 34.5, `separator-w` 1, `separator-h` 20); `TOOLGROUP_PALETTE` (`toolgroup-separator` `#…39` = 22.4 %, `toolgroup-rim`); `TOOLGROUP_BG_*` (`toolbar-glass-bg`); `TOOLBAR_ITEM_HIGHLIGHT` (32 pt hover circle and veils); `GLASS_CONTROL.hover_*`; `SETTINGS.toolbar_item_gap` (6); `BUTTON.pressed_scale` (1); `ICON_BUTTON.toolbar_icon` (21). None for the press offset, the interaction map, the glass release, the group-edge spring and the returning-glyph fade. Added for the compositor: `GLASS_TOOLGROUP_*` (morph spring, pressed offset, returning glyph, container spacing) and `GLASS_INTERACTION_*` (hover and press maps, release).

### A 36 pt capsule over content (measured 2026-11-30)

The Back/Forward capsule of a lab Finder window at 1x, Dark, with uniform gray pictures scrolled under the bar at nine levels (0 to 255), in a key window and in one that is not key (captures `fushi-lab/qa/glass/tone-<level>-{active,inactive}.png`). The glass does not see the content: it sees the bar's hard scroll-edge band (section 14), which turns black content into luma 35 and white into 76, and the window's own background into 40. The band `b` below is read in the same rows a few points beside the capsule. Values are the captures' stored levels, 0 to 255, which for a gray are sRGB levels (the files are tagged BT.2020 with the sRGB curve); a colour-managed read into device RGB gives other numbers, as the first version of this table did. The band and the glass carry the same +3 to +4 blue as the window.

| Property | Value | Status |
|---|---|---|
| Interior, key window | 31.9 + 0.462 `b`: 47.6 over 35, 50.4 over 40, 52.9 over 45, 55.4 over 51, 57.9 over 56, 60.3 over 61, 62.4 over 66, 64.8 over 71.4, 66.6 over 76; it equals the band at 59.2. Flat across the middle rows, brighter toward the bottom rim over a bright band | measured |
| Tone delta, key window | Interior minus band: +12.6, +10.4, +7.9, +4.4, +1.9, −0.7, −3.6, −6.6, −9.4 at the nine bands above (31.9 − 0.538 `b`) | measured |
| Rim, key window | At the top and bottom (normal at 90°) the outer row inside is 71.3 + 0.39 `b` at the top and 54.7 + 0.78 `b` at the bottom (+34 to +47 over the interior); one pixel in it is +6 to +15, two pixels in +3 to +11. At 45° about +3; at the ends (0°) none | measured |
| Outline, key window | On the first pixel outside: none at the top and bottom; at the ends 0.364 `c` + 0.6, `c` what lies outside (13 over 34, 29 over 78) | measured |
| Shadow | None beyond the outline pixel, key or not: the rows 2 to 7 pixels above and below stay within ±2 of the band | measured |
| Window not key | 27.9 + 0.442 `b`, flat to the edge (43 over 35, 61 over 76; equal to the band at 50.1); no bright rim and no edge brightening. The outline pixel is 0.545 `c` + 4.5 at the top and bottom (23 over 34, 47 over 78) and 0.386 `c` + 4.9 at the ends (18 over 34, 35 over 78) | measured |
| Lens | Not seen: a uniform band shows no displacement | missing |

Token: `GLASS_TOOLGROUP_TONE_DARK` and `GLASS_TOOLGROUP_INACTIVE_DARK`, `[gain, offset]` on 0 to 1 per channel on what the glass captures (key and not key), in place of the generic face, with no saturation and no luma cap; they fit the band's own +3 to +4 blue within 2 levels, and a coloured backdrop was not measured. `GLASS_TOOLGROUP_RIM_DARK`, the share of 255 added on the first three rows inside at the top and bottom of a key window (+39, +10 and +6 levels, the middle of the readings), weighted by sin(angle)^`GLASS_TOOLGROUP_RIM_ANGLE_POWER` from the side (0.09 at 45°), in place of the generic table. `GLASS_TOOLGROUP_OUTLINE_DARK` and `GLASS_TOOLGROUP_INACTIVE_OUTLINE_DARK`, `[gain, offset]` on what lies on the first point outside, at the top and bottom then at the ends, interpolated by the edge's angle, in place of the table's outside part. A window that is not key has no lens and no rim inside. The compositor learns a glass is a toolbar group from `limitless_glass_effect_v1.set_place` (version 2).

## 2. Back/Forward pair

| Property | Value | Status | Source |
|---|---|---|---|
| Glass | Regular glass capsule of its own: `isNavigational` items sit at the leading edge in their own platter | measured | CM "What fixes each size" 3 |
| Size | 73 × 36 (AppKit unified); Finder draws 75 wide (x 236–311), AX inner group 75 × 38 | measured | CM "What fixes each size" 2; FW "Toolbar" |
| Shape | Capsule, radius 18 | measured | CM "What fixes each size" 1 |
| Seam | Finder's pair has a divider: 1 pt wide and 20 pt tall, centred, 8 pt below the top rim, white at about 25 % over the glass (25 to 28 % in a key window over bands of 35 to 76, 25 % in one that is not key). AppKit's own pair has none (a row at mid-height reads the same on both sides) | measured | 1x Finder captures `fushi-lab/qa/glass/tone-*.png`, 2026-11-30; CM "Groups and dividers" |
| Glyphs | Chevron ink 8.75 × 14.75; centres 36.9 apart (18.1 and 55.0 of 73) | measured | CM "What fixes each size" 2, 4 |
| Blur, lens, rim, shadow | As section 1 (`m` = 36) | inferred: same size and glass | LG §5 |
| Merges with | Nothing: its own platter | measured | CM "What fixes each size" 3 |

Animations:

| Property | Value | Status | Source |
|---|---|---|---|
| Press under `AXPress` | No pressed look in 26 navigating presses; content, title, both inks and the path bar swap in one frame, Back at 45–53 ms, Forward at 34–49 ms | measured | FM §3 |
| A press that does not navigate | A filled circle behind the chevron for 100–106 ms in 2 of 10 presses; not seen again in 34 | measured | FA "Back, Forward and opening a folder"; FM §3 |
| Disabled segment pressed | No pixel changes; the call returns in 0.1 ms | measured | FM §3 |
| Enable and disable | One frame, in the content-swap frame | measured | FM §2 "Disabled to enabled" |
| History menu (long press, secondary click) | A menu below the segment, its left edge on the segment's | measured | `fushi/docs/finder-behavior/toolbar-buttons.md` §1 |
| Real click press and release | — | missing | FM "Needs a real pointer" 2 |

Token: `TOOLGROUP` (BK's `NavigationButtons` is 73 × 36 with a 1 pt invisible seam, CM "What the kit does"), `GLASS_CONTROL.height`, `ICON_BUTTON.toolbar_icon`. None for the Finder width 75.

## 3. View switcher: segmented control and its collapsed pop-up

| Property | Value | Status | Source |
|---|---|---|---|
| Glass | Its own regular glass, `NSGlassEffectView` variant 0, radius 18, 36 high, interactive (SwiftUI toolbar `Picker`) | measured | LG §17 |
| Segmented width | 162 pt (x 656–817 in a 1100 pt window) | measured | FM §1 "Geometry" |
| Pop-up width | 47 pt (AX 47 × 38) | measured | FM §1 "Geometry"; FW "Toolbar" |
| Selected segment | A capsule inset 4 from the glass, 28 high; fill 65 (inactive), 67–70 (active) | measured | CM "Groups and dividers"; FM §2 "Pressed look" |
| Segment minimum | 34 wide with 3 on each end | measured | CM "What fixes each size" 2 |
| Dividers | None (select-one) | measured | CM "Groups and dividers" |
| Blur, lens, rim, shadow | As section 1 (`m` = 36) | inferred: same glass and height | LG §5 |
| Merges with | Nothing: one glass of its own | measured | LG §17 |
| When it collapses | By width: Finder's segments become the pop-up at 1004 pt (sidebar shown) | measured | B09 "Toolbar items" (from FA) |

Animations:

| Property | Value | Status | Source |
|---|---|---|---|
| Selecting a segment | The pill jumps in one frame (no slide) with the content, 34–112 ms; it shows the pressed fill (+20) until the AX call returns (9–72 ms), then the normal fill in one frame | measured | FM §2 "View segments" |
| Segmented ↔ pop-up | One frame; mid-morph at 59 ms (search opening) and ≈ 103 ms (closing) | measured | FM §1 "Opening", "Closing" |
| Pop-up menu | Opens over the button: the checked row's centre 6 pt above the button's centre, left edge 11 pt left of it; one frame | measured | FM §4 "Where the menu opens" |
| Real press on a held segment | SwiftUI draws a clear lens over the held segment, larger than the capsule; size and timing | measured / missing | LG §17 item 3 |
| Hover | — | missing | FM "Needs a real pointer" 1 |

Token: `GLASS_CONTROL` (`height` 36, `inset` 4, `gap` 2, `segment_padding_x` 11, `selected_*`), `CORNER_CONTROLS.segmented` (xl 18), `SEGMENTED` (`xl.radius` 18), `TITLEBAR_TITLE_MIN_WIDTH` (160) and `TITLEBAR_TITLE_RESERVE` (92) for when it collapses. None for the 162 and 47 pt widths (BK lays them out from content).

## 4. Toolbar search field and its morph

| Property | Value | Status | Source |
|---|---|---|---|
| Glass | Its own regular glass, variant 0, radius 18, 36 high, interactive (SwiftUI `.searchable`) | measured | LG §17 |
| Circle | Drawn 38 pt wide (x 1055–1092); AX button 38 × 38 | measured | FM §1 "Geometry" |
| Field | 242 pt in a 1100 pt window; 327 pt at 1400 pt | measured | FM §1 "Geometry"; FA "Search" |
| Growth side | The trailing edge stays; the field grows to the left | measured | FM §1 "Geometry" |
| Width rule | The field takes 75 % of each extra point up to 327 pt; it opens by width alone at ≥ 1170 pt (sidebar shown) | measured | FA "Rules the bands follow" 6, "Search" |
| Blur, lens, rim, shadow | As section 1 at `m` = 38: inner refraction −19 over 9.5 px | inferred: LG §5 rule at `m` = 38 | LG §5 |
| Merges with | Leaving toolbar items merge into it while it opens (section 1) | measured | FM §1 "Narrow window" |

Animations:

| Property | Value | Status | Source |
|---|---|---|---|
| Circle → field, width | Spring ω0 23.4, ζ 0.81 from 9 ms = `Spring(268 ms, bounce 0.19)`, rms 3.4 pt; t10 28, t50 82, t90 135, settle 170 ms; cubic-bezier (0.63, 0.86, 0.47, 0.90) over 173 ms | measured | FM §1 "Curves" |
| Field → circle, width | Spring ω0 24.7, ζ 0.85 from 10.5 ms = `Spring(255 ms, bounce 0.15)`, rms 2.7 pt; t10 33, t50 75, t90 139, settle 179 ms; cubic-bezier (0.56, 0.43, 0.24, 0.88) over 188 ms | measured | FM §1 "Curves" |
| Overshoot | None visible at whole points (the spring predicts about 2 pt) | measured | FM §1 "Curves" |
| Visible edge holds | 59–131 ms opening and 34–103 ms closing, while the field fills the room the pop-up freed (224 pt) | measured | FM §1 "Curves" |
| Placeholder and leading magnifier | Appear and vanish in one frame at the swap (ink luma 150): no fade | measured | FM §1 "Opening" |
| Trailing magnifier, opening | Half size, fades out from 59 ms: t50 111, gone ≈ 220 ms; `Spring(204 ms, bounce 0.07)` or cubic-bezier (0.24, 0.17, 0.25, 0.85) over 160 ms | measured | FM §1 "Curves" |
| Trailing magnifier, closing | Full size, fades in (opacity, not scale): t50 150–152, settle 256–258 ms; cubic-bezier (0.23, 0, 0.25, 0.94) over 191 ms from 88 ms; spring ω0 27.5–28.2, ζ 0.90–0.91 | measured | FM §1 "Curves" |
| The closing fade as a BK spring | `Spring(≈ 226 ms, bounce ≈ 0.09)` | inferred: 2π / 27.85 and 1 − 0.905 from the measured fit | FM §1 "Curves" |
| Focus ring (active window) | Fades in from 207–212 ms, ease-out cubic-bezier (0, 0, 0.58, 1) over 193 ms; drawn 3 pt outside the field; drops in one frame on blur | measured | FM §1 "Focus ring" |
| SwiftUI's ring | A soft accent glow outside the capsule; its size | measured / missing | LG §17 item 5 |
| Text, cancel button | One frame, 15–21 ms | measured | FM §1 "Typing" |
| Suggestions menu | One frame at 278 ms, 240 × 118 under the field | measured | FM §1 "Typing" |
| Morph starts at mouse-down or mouse-up | — | missing | FM "Needs a real pointer" 2 |
| Escape in the field | — | missing | FM "Needs a real pointer" 3 |

Token: `TOOLBAR_SEARCH_EXPAND_MS` (268) and `_EXPAND_BOUNCE` (0.19), `TOOLBAR_SEARCH_COLLAPSE_MS` (255) and `_COLLAPSE_BOUNCE` (0.15), `TOOLBAR_SEARCH_GLYPH_MS` (204) and `_GLYPH_BOUNCE` (0.07), `TOOLBAR_SEARCH_RING_MS` (193), `TOOLBAR_SEARCH_INK_WIDTH` (100), `TOOLBAR_SEARCH_OPEN_WIDTH` (242), `TOOLBAR_SEARCH_WIDTH` (327), `TOOLBAR_SEARCH_MIN_WIDTH` (162), `TOOLBAR_SEARCH_SHARE` (0.75), `FOCUS_RING.width` (3), `GLASS_CONTROL.search_padding_x` and `search_gap`. None for the closing fade-in of the magnifier (BK reuses the opening spring). Added for the compositor: `GLASS_SEARCH_GLYPH_IN_MS` and `_BOUNCE` (the closing fade-in).

## 5. Overflow «»» button

| Property | Value | Status | Source |
|---|---|---|---|
| Glass | A glass circle the size of the Search circle | measured | FA "Overflow button" |
| Size | AX 38 × 38 at y = 7, 2–6 pt left of Search | measured | FA "Overflow button" |
| Glyph | "»", 16 × 14 pt at rest | measured | FM §5 |
| Blur, lens, rim, shadow | As Search (`m` = 38) | inferred: same size and glass | LG §5 |
| Merges with | Splits off the Search capsule: the two fuse into one blob, a neck forms and pinches | measured | FM §5 |
| Union shape | The smooth minimum of LG §6 step 7 | inferred: FM's blob and neck match a smooth union | LG §6 |

Animations:

| Property | Value | Status | Source |
|---|---|---|---|
| Appears | 41–59 ms: the capsule is there at its final left edge, reaching under the Search circle, no glyph | measured | FM §5 |
| Fuses, then splits | ≈ 97–108 ms one blob; neck 108–142 ms; the top rows separate at 142 ms | measured | FM §5 |
| Right edge | Spring ω0 30.1, ζ 0.81 = `Spring(209 ms, bounce 0.19)`, rms 0.19 pt; t10 63, t50 95, t90 145, settle 193 ms | measured | FM §5 |
| Glyph slide | Centre slides 23 pt left: cubic-bezier (0.40, 0, 0.58, 1.01) over 250 ms from 39 ms (other runs (0.37, 0, 0.54, 1) over 230 ms) | measured | FM §5 |
| Glyph scale | From a 1–3 px dot to 16 × 14 pt: cubic-bezier (0.48, 0.13, 0.54, 0.89) over 244 ms; t50 156–161, t90 228–236 ms; peak luma 80–96 all along (a scale, not a fade) | measured | FM §5 |
| Settled | 263–286 ms (274 ms on a second window) | measured | FM §5 |
| Leaves (window grows) | One frame, 53–75 ms; no morph | measured | FM §5 "Growing back" |
| Fast resizes | The morph runs once, when the first item leaves | measured | FM §5 "Growing back" |
| Open look | Fill 45 → 64–66 over the whole circle; one frame | measured | FM §4 |
| Its menu | Opens over the button: left edge 29 pt right of the button's left edge, top 6 pt below its top; rows 24 pt | measured | FM §4 "Where the menu opens"; FA "Overflow button" |
| 795–798 pt band | Finder oscillates every frame (a layout loop): do not copy | measured | FM §5 "Growing back" |

Token: `GLASS_CONTROL.height`; the glyph slide is `DURATION_BASE` (250) with Core Animation's ease-in-out (FM §5 "Compared with BarrierKit"). None for the edge spring (`spring.expansion-omega` 25 with damping 1 is critically damped), the glyph scale curve and the menu offset. Added for the compositor: `GLASS_OVERFLOW_*` (edge spring, glyph scale, menu offset).

## 6. Sidebar (and the inspector beside the content)

The research does not show a floating sidebar panel on macOS 27.2.1. The sidebar is flat and full height, with no inset, rim or shadow of its own (CM "Sidebar and window (macOS 27)"). Finder's sidebar matches it (FW "Window").

| Property | Value | Status | Source |
|---|---|---|---|
| Glass | `NSGlassEffectView`, `cornerRadius` 0, from x = 0 to its width, top to bottom (AppKit `NSSplitViewItem` sidebar) | measured | CM "Sidebar and window (macOS 27)" |
| Variant | 18 for a `NavigationSplitView` sidebar: blur radius 10, share 1, white 0.5, black 0.1, saturation 0.6, no tone cap | measured | LG §4.2, §7 "Window chrome" |
| Finder's variant | 18 | inferred: the same AppKit sidebar glass ("window sidebar chrome") | LG §4.2 |
| Width | 222 pt (micro-animation window); 229 pt with the splitter at 228 (reference window); BK probe 200 (AppKit) and 220 (SwiftUI) | measured | FM "System"; FW "Window"; CM "Sidebar and window" |
| Shape | Rectangle; only the window's outer corners round it (16, silhouette 16.8) | measured | CM "Sidebar and window"; COR §3 |
| Rim, shadow | None | measured | CM "Sidebar and window" |
| What shows | Dark: rgb(38, 38, 38) (FW), #252629 (FM §6); an AppKit sidebar column reads 37–41 over backdrops 0–192, nearly flat | measured | FW "Window"; FM §6; MAT §13 |
| Behind the window | Shows through, blurred, in the key window | inferred: FP says the preview pane is glass "like the sidebar" | FP "Colours (Dark)" |
| Wallpaper tint | Dark, main window: k = (0.049, 0.032, 0.078), neutral (38.4, 38.2, 37.4); not main: (0.041, 0.032, 0.068), (36.6, 36.1, 35.6); aqua under 0.01 | measured | M26 §4 |
| Merges with | The toolbar band over it: same colour rgb(38, 38, 38); it runs under the traffic lights (y 0–52) | measured | FW "Window" |
| Slider (`NSGlassTintAmount`) | Its own rule: blur fill 0.25 / 0.5 / 1 at 0 / 0.5 / 1, read scale 0.5 then 0.25 from 0.75, fill fixed | measured | LG §13.4 |
| Lens | — | missing | — |

Animations:

| Property | Value | Status | Source |
|---|---|---|---|
| Hide and show | Width 220 ↔ 0 on ease-in-out over 248 ms (t50 128–133, settle 235–241 ms); the glass shrinks in place | measured (AppKit and SwiftUI, not Finder) | MCO §2 "Split views" |
| Finder's hide and show | The same curve | inferred: Finder's sidebar is an AppKit split item | MCO §2 |
| Live divider drag | 1:1 with the pointer, no smoothing | measured (AppKit) | MCO §2 |
| Section expand and collapse (rows, not glass) | Ease-out (0, 0, 0.58, 1) over 200 ms both ways | measured | FM §6 |
| Selection (not glass) | One frame | measured | FM §6 |

The inspector (Finder's preview pane) is the same family of glass over the content:

| Property | Value | Status | Source |
|---|---|---|---|
| Blur of content under it | Gaussian, 9 pt (`MATERIAL_INSPECTOR_BLUR`); FC §2's σ 17–20 was counted in a 2x capture's pixels | measured | FC §2; BK b0cf7351 |
| Mix | About 36 % of the blurred content; the rest a gray of about 42 | measured | FC §2 |
| Saturation | About 1.4 times a plain mix | measured | FC §2 |
| Over empty content | 38–39 active, 37 inactive (content 30) | measured | FC §2 |
| Inactive window | Opaque: (37, 38, 42) in Dark; in Light the sidebar's 242 (`MATERIAL_INSPECTOR_INACTIVE_LIGHT`), since the Dark one equals the sidebar's 37 | measured (Dark); Light not measured | FP "Colours (Dark)"; sidebar-probe INFORME §6 |
| Reduce Transparency | A constant solid, the sidebar's: 247 in Light, 20 in Dark (`MATERIAL_INSPECTOR_REDUCED_*`) | inferred: the pane is of the sidebar's family and the sidebar's solid was measured with `-reduceTransparency YES` | sidebar-probe INFORME §6 |
| Light appearance | — | missing | FC §5 "Proposal" 5 |

Token: `SIDEBAR` (`size.sidebar-w` 220, `rim-width` 1), `SIDEBAR_DARK` (`sidebar-bg` #262626 = 38), `WALLPAPER_TINTING_SIDEBAR` (1.8) and `_LIFT` (0.5, BK's own tint model), `MATERIAL_SIDEBAR_*` (the `NSVisualEffectView` sidebar material, σ 27.6: not what Finder draws, MAT §13), `GLASS` (`components.window.sidebar.glass`, BK's Skia model), `DURATION_BASE` (250) with `ease_in_ease_out` for hide and show, `DURATION_OUTLINE_EXPAND_MS` (200). None for variant 18 in ctdesign, the measured wallpaper k and neutral, and the inspector material. Added for the compositor: `GLASS_SIDEBAR_TINT_K_DARK` and `_TINT_NEUTRAL_DARK`, and the inspector's inactive fill as `GLASS_INSPECTOR_INACTIVE_DARK`; its blur, saturation and tint are `MATERIAL_INSPECTOR_*`.

## 7. Tab bar

| Property | Value | Status | Source |
|---|---|---|---|
| Glass | A glass capsule track under the toolbar, and a glass «+» circle (AppKit's `AXTabGroup`) | measured | FM §11 |
| Track | 28 pt tall, from 8–9 pt past the sidebar's edge (x 230) to x 880 in a 920 pt window | measured | FM §11 |
| Track shape | Capsule, radius 14 | inferred: a 28 pt capsule | FM §11 |
| Tabs | 24 pt tall, split the track evenly; unselected 75, selected a darker capsule 62–65; hairlines between unselected tabs | measured | FM §11 |
| «+» | 30 pt glass circle (x 884–913), inside 66–72, rim 104–108 | measured | FM §11 |
| Rim | 91 above and below the track | measured | FM §11 |
| Close button | 18 pt at the tab's leading edge + 4 | measured | FM §11 |
| Content shift | The content moves down 36 pt; the toolbar's hard pocket grows to the bar's bottom (y 80) | measured | FM §11 |
| Tab control pill (SwiftUI) | Regular glass; under the slider only its face fill moves | measured | LG §7 "Window chrome", §13.4 |
| Blur, lens, shadow | Track at `m` = 28: no blur, inner refraction −14 over 7 px | inferred: LG §5 rule | LG §5 |
| Merges with | Track and «+» are separate glass shapes | measured | FM §11 |

Animations:

| Property | Value | Status | Source |
|---|---|---|---|
| New tab | Appended last; grows in from the trailing end while the others shrink: spring ω0 19.0, ζ 0.93 = `Spring(330 ms, bounce 0.07)`, rms 0.87 pt; cubic-bezier (0.33, 0.57, 0.20, 1.00) over 358 ms; t50 86, settled 273 ms | measured | FM §11 |
| Close the selected tab | It goes in one frame; the others widen: spring ω0 20.7, ζ 1.03 = `Spring(303 ms)`; t50 75, settled 300 ms | measured | FM §11 |
| Select a tab | One frame | measured | FM §11 |
| Hover, press | The hovered tab lightens 75 → 85 and shows its ×; the pressed «+» darkens; one frame | measured | FM §11 |
| Bar appears or leaves | — | missing | — |
| Drag | A horizontal drag tears the tab off into a window | measured (steps only) | FM §11 |

Token: `TAB_BAR` (`band` 36, `height` 28, `tab_height` 24, `plus` 30, `close` 18, `close_inset` 4, `spring_ms` 330, `spring_bounce` 0.07, the measured open spring); `TAB_BAR.hover_*`, `selected_*`, `track_*` (fallback colours). None for the close spring. Added for the compositor: `GLASS_TAB_BAR_CLOSE_MS`.

## 8. Menus and pop-up menus

Finder's View pop-up, Group, Action, overflow and context menus are `NSMenu` windows.

| Property | Value | Status | Source |
|---|---|---|---|
| Glass | Regular glass, variant 1: `NSPopupMenuWindow` with `_NSGlassEffectWindow` (`glassBackground`) | measured | MAT §13; LG §1 item 11, §4.2 |
| Tone (gray ramp 0, 64, 128, 192) | Pop-up, dark: 32, 89, 134, 166; light: 103, 142, 180, 217. Application menu, dark: 32 over 0, 122 over 128, 146 over 255 | measured | MAT §13; LG §11 |
| Corner | 12.5 light, 13.3 dark (`NSMenu.popUp`); 12.3–12.6 for the application menu | measured | COR §4, §5 |
| Outline | A 1 px dark outline | measured | FM §4 |
| Shadow | Application menu: alpha 0.134 · exp(−d / 12.3); 0.114 at 1 px, 0.063 at 10, 0 at 40; it reaches 3 px above the top edge | measured | BLUR §14.6; FM §4 |
| Shadow of a pop-up menu | The same as the application menu | inferred: same window class and shape | COR §5 |
| Rim pixels (application menu over white) | 143, 143, 145, then 66 | measured | BLUR §14.6 |
| Blur, lens | Size-ruled (LG §5) by the menu's shorter side; the menu's kernel under the slider at 1 was not captured | measured / missing | LG §5, §13.6 |
| Rows | 24 pt, first row 5 pt below the top, separator 11 pt, highlight inset 5 with corner 8, accent opaque | measured | FM §4; CM "Menus, scrollers and inactive selection" |
| Placement, pull-down | Top 4 pt under the capsule's bottom rim, left edge 5 pt left of the item | measured | FM §4 "Where the menu opens" |
| Placement, pop-up | The checked row over the button | measured | FM §4 "Where the menu opens" |
| Merges with | Nothing: its own window | measured | MAT §13 |
| Slider (`NSGlassTintAmount`) | Follows it: 122 → 76 over gray 128, cap 146 → 86 | measured | LG §13.6 |

Animations:

| Property | Value | Status | Source |
|---|---|---|---|
| Open | Whole menu in one frame, full size and opacity; Finder's toolbar menus 31–88 ms after the call | measured | FM §4; MP §2; ANI §1 |
| Highlight move | Jumps in one frame, 20 ms after the pointer | measured | MP §2 |
| Submenu open | One frame, 212–233 ms after the pointer rests | measured | MP §2 |
| Submenu close | One frame, 13–20 ms | measured | MP §2 |
| Close after a choice | The row blinks (off 47 ms after mouse up, off for 77 ms, on again), then the menu fades: cubic-bezier (0.25, 0.2, 0.3, 0.9) over 205 ms (t50 63, settle 195) | measured | MP §2 |
| Close by Escape or a click outside | Fade cubic-bezier (0.25, 0.3, 0.3, 0.9) over 200 ms (t50 57, t90 134), 74 ms after the key | measured | MP §2 |
| Close by `AXCancel` (Finder) | One frame in 11 of 12 runs; one fade ease-out (0, 0, 0.45, 1) over 183 ms | measured | FM §4 |
| Scale or slide | None | measured | MP §2 |

Token: `MENU_*` palettes (`shell.menu.item.height` 24, `panel.padding` 5, `separator.margin-y` 5, `panel.shadow` → `shadow-float`), `CORNER_MENU` (`radius` 12, `fitted` 12.5), `POPUP` (window style), `MENU_SUBMENU_INTENT_MS` (210), `MENU_SCROLL_TICK_MS`. None for the close fades, the choice blink, the measured shadow profile and the pull-down offset. Added for the compositor: `GLASS_MENU_*` (pull-down offset, close and choice fades, blink, shadow).

Finder's context and toolbar menus, raw levels at 1x, Dark (malaysia-glass's pairs, `fushi-lab/scratch/malaysia/pairs/NOTES.md`): a shadow of 0.173, 0.157, 0.133, 0.110, 0.090, 0.051 and 0.008 at 1, 4, 8, 12, 16, 24 and 40 pt below, 0.110 to 0.016 beside and 0.090 to 0.016 above, which a box shadow of sigma 17, offset 9 and opacity 0.25 fits within 0.007 (`GLASS_MENU_DARK_SHADOW`); the menu bar's application menu keeps `GLASS_MENU_SHADOW_ALPHA` and `_DECAY`. Its rim inside at the top and bottom is +43, 9, 6, 4, 3 (toolbar menu) and +35, 7, 5, 3, 2 (context menu) over the fill; `GLASS_MENU_RIM_DARK` holds their middle as shares of 255, row by row. The outline is a dark pixel at the sides only, black at about 0.89; top and bottom measure `[1, 0]`, no outline. `GLASS_MENU_OUTLINE_DARK` (`[gain, offset]` on what lies outside, top and bottom then the sides) keeps the sides and sets top and bottom to `[0.555, 0]`, half the sides' darkening: the owner's choice of 2026-12-07, so the light rim stays legible over a bright backdrop (`fushi-lab/qa/shots/malaysia-menubar-top-contour-c-*-3x.png`). The rim at the sides reads +3 to +22 and has no token.

## 9. Popovers (NSPopover)

Finder's Edit Tags popover is the one measured in Finder.

| Property | Value | Status | Source |
|---|---|---|---|
| Glass | `_NSPopoverWindow` with an `NSVisualEffectView` of material 0 and `glassBackground` layers | measured | MAT §13 |
| Variant | 1, as the menu | inferred: same glass as menus (LG §1 item 11) | LG §14.1 |
| Tone (gray ramp 0, 64, 128, 192) | Dark 34, 82, 122, 143; light 104, 146, 188, 226 | measured | MAT §13 |
| Corner | 19.7 on a 240 × 160 card (20.2 on the arrow's side); 13.4–14.2 on a 112 × 60 card | measured | COR §4 |
| Arrow | Apex 12.41 above the body, 26.17 wide, tip radius 4.46, fillet 4.83 | measured | COR §4 |
| Window margin | 13 pt on every side for the arrow and the shadow | measured | CM "Popovers" |
| Finder's card | 252 × 238 under a 13 pt arrow | measured | `fushi/docs/finder-behavior/toolbar-buttons.md` §5 |
| Shadow | σ 7.0, dy about 4, A 0.188 (aqua), 0.226 (dark) | measured | M26 §1 |
| Merges with | Nothing: its own window | measured | MAT §13 |
| Slider | Follows it | inferred: variant 1 as the menu | LG §14.1 |

Animations:

| Property | Value | Status | Source |
|---|---|---|---|
| Appear (Finder, Edit Tags) | Uniform scale about the arrow tip, opacity = scale (1 from s ≈ 0.97); spring ω0 20.1, ζ 0.81 = `Spring(312 ms, bounce 0.19)`; starts 72–80 ms, s 0.57 at 152, 1 at 263–275, overshoot 1.013 at 296–356, settles 452–458 ms | measured | FM §2 "Edit Tags popover" |
| Appear (AppKit probe) | From a 2 pt window at the tip: spring ω0 21.3, ζ 0.85 = `Spring(295 ms, bounce 0.15)`; t50 74; overshoot +1.5 % | measured | MP §2 |
| Dismiss (AppKit `close`) | Scale to the tip, alpha follows: spring ω0 20, ζ 0.90; 240 ms | measured | MP §2 |
| Dismiss as a BK spring | `Spring(314 ms, bounce 0.10)` | inferred: 2π / 20 and 1 − 0.90 | MP §2 |
| Dismiss (Finder, `AXCancel`) | One frame, 25–31 ms | measured | FM §2 |
| Dismiss by Escape or a click outside (Finder) | — | missing | FM "Needs a real pointer" 3 |
| Content resize | Window height in 44 ms, fast ease-out | measured | MP §2 |
| Anchor moved | One frame | measured | MP §2 |
| Interrupted | A `close` at 65 % jumps to full size, then dismisses | measured | MP §2 |

Token: `POPOVER` (`radius` 20, `arrow-width` 26.17, `arrow-height` 12.41, `arrow-tip-radius` 4.46, `arrow-fillet` 4.83, the measured arrow). None for the appear and dismiss springs and the shadow. Added for the compositor: `GLASS_POPOVER_*` (appear and dismiss springs), `GLASS_POPOVER_LIGHT_SHADOW` and `_DARK_SHADOW`.

Finder's Edit Tags popover, raw levels (same pairs): a 1 px outline of luma 4 all around, the arrow included (`GLASS_POPOVER_OUTLINE_DARK`, `[gain, offset]`), and a rim inside of +15 to +17 then +3 (`GLASS_POPOVER_RIM_DARK`). Its shadow, 0.19 to 0.03 from 1 to 12 pt below within ±0.03, agrees with `GLASS_POPOVER_DARK_SHADOW`. A sheet's and an alert's own shadows are `GLASS_SHEET_DARK_SHADOW` (0.32 at 1 pt, 0 at 24) and `GLASS_ALERT_DARK_SHADOW` (0.16 at 1 pt, 0.04 at 24), not a window's (0.59 at 1 pt).

## 10. Sheets

A sheet is not Liquid Glass: it holds an `NSVisualEffectView` of material `sheet`.

| Property | Value | Status | Source |
|---|---|---|---|
| Material | `sheet` (11), `behindWindow`, active | measured | MAT §13 |
| Material stack | Light: veil 255 at 1.00 (opaque). Dark: veil 30 at 0.90, chameleon 100 % | measured | MAT §10.3 |
| What shows | 255 light, 30 dark over an opaque parent; fill `ffffff` and `1e1e1e` | measured | MAT §13; CM "Sheets" |
| Increase Contrast with Reduce Transparency | `e6e6e6` light, `2d2d2d` dark | measured | CM "Sheets" |
| Corner | API 16, silhouette 16.8 (continuous, smoothing 0.745) | measured | COR §3.1, §3.2 |
| Shadow | σ 7.5, dy 7, A 0.210 (aqua), 0.401 (dark) | measured | M26 §1 |
| Parent veil | Gray at about 60 %: `aaaaaa` light, `141414` dark | measured | CM "Sheets"; MP §2 |
| Merges with | Its parent window (centred in its frame) | measured | CM "Sheets" |
| Lens, rim | None (not a glass) | measured | MAT §10.2 |

Animations:

| Property | Value | Status | Source |
|---|---|---|---|
| Present | Alpha 0 → 1 over 116 ms, nearly linear; y −32 pt → 0, cubic-bezier (0.35, 0.2, 0.6, 0.8) over 215 ms; whole 265–285 ms; first change +13 ms | measured | MP §2 |
| Dismiss | Alpha cubic-bezier (0, 0, 0.95, 1) over 259 ms; y 0 → −32 pt, cubic-bezier (0.5, 0.2, 0.55, 0.8) over 235 ms | measured | MP §2 |
| Parent dim | 270 ms, with the sheet's y | measured | MP §2 |
| Content resize (animated) | Height grows about its middle: cubic-bezier (0.4, 0.1, 0.6, 0.9) over 177 ms | measured | MP §2 |
| Reduce Motion | — | missing | MP §4 |

Token: `CORNER_SHEET` (16, fitted 16.8), `CORNER_SMOOTHING`, `DIALOG_SHEET_WIDTH` and `_HEIGHT`, `DIALOG_SOLID_*`, the `scrim` palette entry (`#aaaaaa99`, `#14141499`), `WINDOW_SHADOW_*` (`inactive`: σ 7.75, dy 7, 0.210 / 0.431 — near, not equal, to the sheet's). None for the present, dismiss and resize motion (`SPRING_SHEET_MS` is a Mac Catalyst card). Added for the compositor: `GLASS_SHEET_*` (fades, slides, dim, resize), `GLASS_SHEET_LIGHT_SHADOW` and `_DARK_SHADOW`.

## 11. Alerts

| Property | Value | Status | Source |
|---|---|---|---|
| Glass | Frame view `NSGlassContentFrameView`; the glass is invisible to a window capture | measured | COR §3.1 |
| Variant, tone | — | missing | COR §8 |
| Corner | API 26 | measured | COR §3.1 |
| Rendered silhouette | The frame's: radius 26.0 at 1x (circle fit, rms 0.43 px) in three Finder rename alerts, 304 pt wide; the glass itself is not in a window capture | measured | Fushi `item-flows-alert-{exists,dot,extension}.png` (item-flows.md) |
| Edge in a window capture | Top and bottom: the outer row 39 levels above the interior, then 9, 5, 3 and 1 in the next rows; sides: a dark outline pixel 20 levels below what lies outside (8 over 28); the same pattern as a toolbar capsule's (section 1) | measured | idem |
| Width | 260 pt; Finder's rename alerts, app-modal, 304 pt | measured | CM "Alerts"; Fushi item-flows.md |
| Shadow | σ 16.5, dy 10; A modal / sheet 0.205 / 0.176 (aqua), 0.224 / 0.205 (dark); σ biased low by the small size | measured | M26 §1 |
| Merges with | Nothing (modal) or its parent (sheet style) | measured | MP §2 |
| Slider | — | missing | LG §14.1 |

Animations:

| Property | Value | Status | Source |
|---|---|---|---|
| Present, sheet style | Alpha over about 115 ms (cubic-bezier (0, 0.1, 0.05, 0.2) over 118); scale 0.900 at +21, 0.951 at +118, 0.998 at +150, 1.017 at +161 (peak), 1.000 at +244 ms; a spring fits poorly | measured | MP §2 |
| Dismiss, sheet style | Scale 1 → 0.90; alpha cubic-bezier (0.3, 0.3, 0.95, 1) over 250 ms; 241–269 ms | measured | MP §2 |
| Present, `runModal` | About the screen centre: scale 0.03 → 1.19 (+268 ms) → 1.005 (+410); alpha linear over 420 ms; 430 ms | measured | MP §2 |
| Dismiss, `runModal` | One frame | measured | MP §2 |

Token: `CORNER_ALERT` (`components.dialog.radius` 26), `DIALOG_ALERT_WIDTH` (260) and the other `DIALOG_ALERT_*` metrics. None for the motion (`SPRING_ALERT_MS` is not in ctdesign) and the shadow. Added for the compositor: `GLASS_ALERT_*` (scales, present, fade, dismiss), `GLASS_ALERT_*_SHADOW` (modal and sheet). The scale runs from `START_SCALE` at `SCALE_START_MS` (21) to `PEAK_SCALE` at `PEAK_MS` (161) on `SCALE_IN_CURVE` (0.35, 0, 0.6, 0.15), fitted to the three samples between them within 0.002, then settles to 1 by `PRESENT_MS`. The sheet's parent dim has no curve of its own: it moves with the sheet's y, on `GLASS_SHEET_SLIDE_IN_CURVE` and `_SLIDE_OUT_CURVE`.

## 12. Tooltips

A tooltip is not Liquid Glass: it holds the `toolTip` material.

| Property | Value | Status | Source |
|---|---|---|---|
| Material | `toolTip`: light blur r30, saturation 2.2, veil 246 at 0.84, cap 233.3; dark blur r30, saturation 2.4, veil 40 at 0.80, floor 35.7; chameleon 5 % | measured | MAT §10.3, §13 |
| Blur | Gaussian σ 27.6 px | measured | MAT §10.2 |
| Composite | Light `e6e6e6` at 90 % (233 over white, 207 over black); dark `2e2e2e` at 82 % (84 and 37) | measured | CM "Tooltips" |
| Reduce Transparency with Increase Contrast | Opaque `fafafa` and `282828` | measured | CM "Tooltips" |
| Corner | 5.2 (circle or smoothed alike); 5.25 for a circle in an earlier fit | measured | COR §4; CM "Tooltips" |
| Size | Text plus 6 on each side and 3 above and below; one line up to about 330 | measured | CM "Tooltips" |
| Edge and shadow | — | missing | CM "Tooltips" |
| Slider | — | missing | LG §14.1 |

Animations:

| Property | Value | Status | Source |
|---|---|---|---|
| Show (AppKit) | One frame, alpha 1, 1.52 s after the pointer enters, 19 pt below the pointer | measured | MP §2; CM "Tooltips" |
| Show (SwiftUI `.help`) | One frame, 1.77–1.80 s | measured | MP §2 |
| Hide (AppKit) | One frame, 7–13 ms after the pointer leaves | measured | MP §2 |
| Hide (SwiftUI `.help`) | One run faded 0.9 → 0.1 in 10 steps over 450 ms from 160 ms; the other did not hide for 3.5 s | measured, unclear | MP §2 |

Token: `TOOLTIP` (`delay` 1500, `pointer-gap` 19, `padding-x` 6, `padding-y` 3, `radius` 5.25, `wrap-after` 330, `wrap-width` 250, `bg-*`, `ink-*`), `CORNER_TOOLTIP` (fitted 5.2).

## 13. Path bar and status bar strip

Neither bar is Liquid Glass. They lie over the bottom of the scroll view.

| Property | Value | Status | Source |
|---|---|---|---|
| Path bar | 30 pt over the content column only; background rgb(30, 30, 30); segments 28 pt | measured | FW "Path bar" |
| What shows behind the path bar | The scroll view, blurred | measured | FM §9 "Path bar" |
| Its blur and tone | The bottom scroll-edge pocket (section 14) | inferred: content shows blurred under a bar that the scroll view runs under | FM §9 |
| Blur radius behind the path bar | — | missing | — |
| Status bar | 28 pt; top row a black line, then 27 pt of content colour; the path bar's top line is two rows, (49, 51, 48) over (58, 61, 56) | measured | FW "Status bar" |
| Width | Both stop at the preview pane's divider | measured | FW "Status bar"; FC §2 |
| Merges with | The content column, not the sidebar | measured | FW "Path bar" |

Animations:

| Property | Value | Status | Source |
|---|---|---|---|
| Path segments change | One frame; nothing slides, fades or interpolates | measured | FM §9 "Path bar" |
| Path bar show and hide | One frame; the window keeps its size | measured | FM §9 "Path bar" |
| Status bar show and hide | The window height moves ±28 pt, top edge fixed: ease-out cubic-bezier (0, 0, 0.44, 1) over 182 ms (rms 1.0 pt), t50 46, t90 129 ms; or `Spring(272 ms, bounce 0.14)` | measured | FM §9 "Status bar" |
| Status bar contents | No fade or slide: uncovered by the moving edge on show; on hide the text and slider vanish one frame (25–27 ms) before the edge moves | measured | FM §9 "Status bar" |

Token: `PATH_CONTROL` (`height` 22, `hover-ms` 200), `DURATION_OUTLINE_EXPAND_MS` (200) with `ease_out_appkit` stays within 1.5 pt of the status bar motion (FM §9 "Compared with BarrierKit"). None for the bar heights and the 182 ms curve. Added for the compositor: `GLASS_STATUS_BAR_*` (height, resize) and `GLASS_PATH_BAR_HEIGHT`.

## 14. Scroll-edge effect under the bars

| Property | Value | Status | Source |
|---|---|---|---|
| What AppKit builds | A `CABackdropLayer` with `variableBlur` (radius 2; 2.4737 with an accessory), `colorMatrix`, `sdrNormalize`; a `gaussianBlur` radius 6 backdrop and one at opacity 0.82; a layer blur radius 20; portals with `destIn` and a gradient | measured | MAT §16 |
| Soft and hard | Soft adds a `variableBlur` (radius 2, 1 × 128 gradient mask, scale 0.5); hard a `gaussianBlur` radius 6 at scale 0.25 | measured | LG §7 "Window chrome" |
| `automatic`, `soft`, `hard` in the probe | The same tree and the same pixels | measured | MAT §16; SN "Not verified" |
| Finder's style under the toolbar | Hard | measured | FM §11 |
| Height | 52 pt (the bar); 88 pt with an accessory; 80 with the tab bar | measured | MAT §16; FM §11 |
| Tone | Light 0.5 m + 136.4; dark 0.4 m + 24.9 (m the content mean) | measured | SN "Not verified" |
| Blur | Gaussian σ 3.3–4.0 | measured | SN "Not verified" |
| Bottom edge | A hard step (14 → 114 levels in one row) | measured | SN "Not verified" |
| Dark band | 38 below a line of 60 at the top edge, over content 30 | measured | MAT §13 |
| Band behind Finder's tab bar | 43 (Fushi draws 53) | measured | FM §11 |
| Merges with | The toolbar glass sits on it | measured | LG §7 "Window chrome" |
| Slider | Does not follow it | measured | LG §14.1 |

Animations:

| Property | Value | Status | Source |
|---|---|---|---|
| Fade in as content scrolls under | — | missing | SN "Not verified" |
| Bar shown or hidden (`toggleToolbarShown`) | Title bar height 52 ↔ 32 in one frame | measured | MCO §2 "Tabs, navigation" |

Token: `SCROLL_POCKET_BLUR` (3.4), `SCROLL_POCKET_SCALE_LIGHT` (0.5), `SCROLL_POCKET_OFFSET_LIGHT` (0.5349), `SCROLL_POCKET_SCALE_DARK` (0.4), `SCROLL_POCKET_OFFSET_DARK` (0.0976), `SCROLL_EDGE` (`fade-stops`, `pocket-ramp` 30, `pocket-veil` 0.85, `backdrop-scale` 0.5: their source is [04-appearance-and-tokens.md](../barrierkit/04-appearance-and-tokens.md)).

## Missing figures

Nobody has measured these yet.

1. **Real pointer on the toolbar glass:** the hover fill and its fade in and out; whether the press lasts the whole click; the release fade; any swell, squash or scale; the highlight that follows the pointer (`_NSFlexiglassInteractionDriver`); whether the search morph starts on mouse-down or mouse-up (FM "Needs a real pointer"; LG §12).
2. **The toolbar platter's variant number**, and Finder's container spacing measured directly rather than bracketed from one split (section 1).
3. **Whether Finder's toolbar sets `_contentLensing`** on the content above its glass (section 1).
4. **The shadow of glass shapes under 160 px** in pixels, except the 36 pt capsule, which has none beyond its one-pixel outline ([section 1](#a-36-pt-capsule-over-content-measured-2026-11-30)); its lens over a patterned backdrop.
5. **SwiftUI's held-segment lens and search focus glow** sizes and timings (sections 3, 4).
6. **Escape, a click outside or a chosen row** for Finder's menus, search field and tags popover (sections 4, 8, 9).
7. **The sidebar's lens**, and Finder's own sidebar hide and show (only AppKit and SwiftUI probes were measured) (section 6).
8. **The inspector material in light** (section 6).
9. **The tab bar appearing and leaving** (section 7).
10. **The menu's kernel under the slider at 1** (section 8).
11. **The alert's glass:** variant, tone and slider; its frame's silhouette is measured (section 11).
12. **The tooltip's edge and shadow**, and whether tooltips, alerts and sheets follow the slider (sections 10–12).
13. **The blur behind the path bar** (section 13).
14. **How the scroll pocket fades in** as content scrolls under it (section 14).
15. **Reduce Motion** for sheets, alerts, popovers, menus and every Finder motion; **Light appearance** for every Finder colour; **scale 2** for every glass figure (MP §4; FM "What could not be measured"; LG §2).
