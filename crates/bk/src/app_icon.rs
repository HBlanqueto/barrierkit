use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

use ctappearance::icon_plate::{Logo, Plate, logo_matrix, plate};
use ctappearance::icon_style::IconStyle;
use ctdesign::{ICON_PLATE, Rgba};
use freya_core::elements::image::{ImageHandle, SamplingMode};
use freya_core::prelude::{Bytes, Platform};
use freya_engine::prelude::{
    AlphaType, BlendMode, Canvas, ClipOp, Color, ColorType, Data, ImageInfo, Paint, PaintStyle,
    Path, PathBuilder, RRect, Rect as SkRect, RuntimeEffect, SkImage, color_filters,
    raster_from_data, raster_n32_premul,
};

use crate::icon_document::{Appearance, IconDocument};
use crate::style::linear;
use crate::theme::color;

// The Settings icon's body on the 1024 grid.
const GRID: f32 = 1024.0;
const BODY_FROM: f32 = 100.0;
const BODY_TO: f32 = 924.0;
const CORNER_TO: f32 = 300.0;
const TILE_PLATE_CAPACITY: usize = 64;
const OPAQUE: u8 = 128;
const VISIBLE: u8 = 25;

fn squircle(scale: f32) -> Path {
    let p = |x: f32, y: f32| (x * scale, y * scale);
    let mut body = PathBuilder::new();
    body.move_to(p(100.0, 724.0))
        .line_to(p(100.0, 300.0))
        .cubic_to(p(100.0, 185.0), p(170.0, 100.0), p(300.0, 100.0))
        .line_to(p(724.0, 100.0))
        .cubic_to(p(854.0, 100.0), p(924.0, 185.0), p(924.0, 300.0))
        .line_to(p(924.0, 724.0))
        .cubic_to(p(924.0, 839.0), p(854.0, 924.0), p(724.0, 924.0))
        .line_to(p(300.0, 924.0))
        .cubic_to(p(170.0, 924.0), p(100.0, 839.0), p(100.0, 724.0))
        .close();
    body.detach()
}

type Bounds = [usize; 4];

struct Pixels {
    bytes: Vec<u8>,
    width: usize,
    bounds: Bounds,
    opaque: Vec<Rgba>,
}

struct Frame {
    center: (f32, f32),
    extent: f32,
}

impl Pixels {
    fn frame(&self) -> Frame {
        let [left, top, right, bottom] = self.bounds.map(|edge| edge as f32);
        Frame {
            center: ((left + right) / 2.0, (top + bottom) / 2.0),
            extent: (right - left).max(bottom - top),
        }
    }
}

fn read(raster: &SkImage) -> Option<Pixels> {
    let (width, height) = (raster.width(), raster.height());
    let mut surface = raster_n32_premul((width, height))?;
    surface.canvas().draw_image(raster, (0, 0), None);
    let info = ImageInfo::new(
        (width, height),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    let mut bytes = vec![0; width as usize * height as usize * 4];
    surface
        .read_pixels(&info, &mut bytes, width as usize * 4, (0, 0))
        .then_some(())?;
    let width = width as usize;
    let bounds = visible_bounds(&bytes, width)?;
    let opaque: Vec<Rgba> = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| pixel[3] >= OPAQUE)
        .map(|pixel| Rgba::rgb8(pixel[0], pixel[1], pixel[2]))
        .collect();
    (!opaque.is_empty()).then_some(Pixels {
        bytes,
        width,
        bounds,
        opaque,
    })
}

/// Left, top, right and bottom of the pixels that show, on RGBA bytes `width` pixels wide.
fn visible_bounds(bytes: &[u8], width: usize) -> Option<Bounds> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .filter(|(_, pixel)| pixel[3] > VISIBLE)
        .map(|(index, _)| (index % width, index / width))
        .fold(None, |bounds, (x, y)| {
            Some(match bounds {
                None => [x, y, x + 1, y + 1],
                Some([left, top, right, bottom]) => {
                    [left.min(x), top.min(y), right.max(x + 1), bottom.max(y + 1)]
                }
            })
        })
}

/// An icon brings its own plate when its opaque pixels cover `own_plate_coverage` of the square around what it draws.
fn has_own_plate(bytes: &[u8], width: usize, [left, top, right, bottom]: Bounds) -> bool {
    let extent = (right - left).max(bottom - top);
    let opaque = (top..bottom)
        .flat_map(|y| (left..right).map(move |x| y * width + x))
        .filter(|&index| bytes[index * 4 + 3] >= OPAQUE)
        .count();
    opaque as f32 >= ICON_PLATE.own_plate_coverage * (extent * extent) as f32
}

/// An own plate's colors in its top and bottom halves: the mean of each half's most common opaque color.
fn plate_colors(
    bytes: &[u8],
    width: usize,
    [left, top, right, bottom]: Bounds,
) -> Option<(Rgba, Rgba)> {
    let dominant = |rows: Range<usize>| {
        let pixels = || {
            rows.clone()
                .flat_map(|y| (left..right).map(move |x| (y * width + x) * 4))
                .filter(|&at| bytes[at + 3] >= OPAQUE)
        };
        let bin = |at: usize| [bytes[at] >> 5, bytes[at + 1] >> 5, bytes[at + 2] >> 5];
        let counts = pixels().fold(HashMap::new(), |mut counts, at| {
            *counts.entry(bin(at)).or_insert(0_usize) += 1;
            counts
        });
        let (mode, count) = counts.into_iter().max_by_key(|&(_, count)| count)?;
        let sum = pixels()
            .filter(|&at| bin(at) == mode)
            .fold([0.0_f32; 3], |sum, at| {
                std::array::from_fn(|channel| sum[channel] + f32::from(bytes[at + channel]))
            });
        let [r, g, b] = sum.map(|total| total / count as f32 / 255.0);
        Some(Rgba { r, g, b, a: 1.0 })
    };
    let middle = (top + bottom) / 2;
    Some((dominant(top..middle)?, dominant(middle..bottom)?))
}

/// The pixels in the plate's color, which runs from `top` to `bottom` down `bounds`, made transparent: only what is drawn on the plate stays.
fn without_plate(
    bytes: &[u8],
    width: usize,
    bounds: Bounds,
    (top, bottom): (Rgba, Rgba),
) -> Vec<u8> {
    let span = (bounds[3] - bounds[1]).max(1) as f32;
    let key = ICON_PLATE.plate_key_to - ICON_PLATE.plate_key_from;
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .flat_map(|(index, &[r, g, b, a])| {
            let plate = top.mix(bottom, ((index / width) as f32 - bounds[1] as f32) / span);
            let distance = [(r, plate.r), (g, plate.g), (b, plate.b)]
                .iter()
                .map(|&(channel, plate)| (f32::from(channel) / 255.0 - plate).abs())
                .fold(0.0, f32::max);
            let kept = ((distance - ICON_PLATE.plate_key_from) / key).clamp(0.0, 1.0);
            let kept = kept * kept * (3.0 - 2.0 * kept);
            [r, g, b, (f32::from(a) * kept).round() as u8]
        })
        .collect()
}

fn image(bytes: &[u8], width: usize) -> Option<SkImage> {
    let height = bytes.len() / 4 / width;
    let info = ImageInfo::new(
        (width as i32, height as i32),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    raster_from_data(&info, Data::new_copy(bytes), width * 4)
}

/// `raster` is an app icon; the result is the same icon on a plate, on the 1024 grid, in the user's icon style. An icon
/// with its own plate fills the plate's body: its own colors by default and dark, what it draws on its plate in clear
/// and tinted. With `glass_plate` the compositor draws the plate, so only the logo is drawn.
pub(crate) fn plated(
    raster: &SkImage,
    side: u32,
    style: IconStyle,
    dark: bool,
    tint: Rgba,
    glass_plate: bool,
) -> Option<ImageHandle> {
    let pixels = read(raster)?;
    let plate = plate(style, dark, tint, &Logo::from_colors(&pixels.opaque));
    let matrix = logo_matrix(style, dark, tint);
    let (bytes, width, bounds) = (&pixels.bytes, pixels.width, pixels.bounds);
    let own = has_own_plate(bytes, width, bounds)
        .then(|| plate_colors(bytes, width, bounds))
        .flatten();
    match own {
        None => on_plate(
            raster,
            pixels.frame(),
            false,
            &plate,
            side,
            matrix,
            glass_plate,
        ),
        Some(colors) if matches!(style, IconStyle::Clear | IconStyle::Tinted) => {
            let drawn = image(&without_plate(bytes, width, bounds, colors), width)?;
            on_plate(
                &drawn,
                pixels.frame(),
                true,
                &plate,
                side,
                matrix,
                glass_plate,
            )
        }
        Some((top, bottom)) => {
            let plate = Plate {
                top,
                bottom,
                ..plate
            };
            on_plate(
                raster,
                pixels.frame(),
                true,
                &plate,
                side,
                matrix,
                glass_plate,
            )
        }
    }
}

/// An Icon Composer document as an app icon, drawn as `plated` draws an icon with its own plate: its fill is the
/// plate and its layers the art; clear and tinted draw the layers' tinted look on their own plate.
pub(crate) fn icon_plated(
    document: &IconDocument,
    side: u32,
    style: IconStyle,
    dark: bool,
    tint: Rgba,
    glass_plate: bool,
) -> Option<ImageHandle> {
    let appearance = match style {
        IconStyle::Clear | IconStyle::Tinted => Appearance::Tinted,
        _ if dark => Appearance::Dark,
        _ => Appearance::Light,
    };
    let layers = document.layers(side, appearance)?;
    let plate = plate(
        style,
        dark,
        tint,
        &Logo::from_colors(&read(&layers)?.opaque),
    );
    let plate = match document.fill(appearance) {
        Some((top, bottom)) if appearance != Appearance::Tinted => Plate {
            top,
            bottom,
            ..plate
        },
        _ => plate,
    };
    let frame = Frame {
        center: (side as f32 / 2.0, side as f32 / 2.0),
        extent: side as f32,
    };
    let matrix = logo_matrix(style, dark, tint);
    on_plate(&layers, frame, true, &plate, side, matrix, glass_plate)
}

/// `art` centered on `frame`'s center over the plate: `logo_scale` of the body, or the whole body clipped to it with
/// `fills_body`.
fn on_plate(
    art: &SkImage,
    frame: Frame,
    fills_body: bool,
    plate: &Plate,
    side: u32,
    matrix: Option<[f32; 20]>,
    glass_plate: bool,
) -> Option<ImageHandle> {
    let side = side as f32;
    let scale = side / GRID;
    let body = squircle(scale);
    let mut surface = raster_n32_premul((side as i32, side as i32))?;
    let canvas = surface.canvas();
    let glass = if plate.glass {
        ICON_PLATE.glass_shadow_factor
    } else {
        1.0
    };
    let lit = || {
        edge(
            canvas,
            &body,
            (BODY_FROM * scale, BODY_FROM * scale),
            (BODY_TO - BODY_FROM) * scale,
            (CORNER_TO - BODY_FROM) * scale,
            plate,
        )
    };
    if !glass_plate {
        let mut shadow = Paint::default();
        shadow.set_anti_alias(true);
        for (offset, opacity) in [
            (ICON_PLATE.shadow_far_offset, ICON_PLATE.shadow_far_opacity),
            (
                ICON_PLATE.shadow_near_offset,
                ICON_PLATE.shadow_near_opacity,
            ),
        ] {
            shadow.set_color(color(Rgba {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: opacity * glass,
            }));
            canvas.save();
            canvas.translate((0.0, offset * side));
            canvas.draw_path(&body, &shadow);
            canvas.restore();
        }
        let mut fill = Paint::default();
        fill.set_anti_alias(true);
        fill.set_shader(linear(
            (0.0, BODY_FROM * scale),
            (0.0, BODY_TO * scale),
            &[(0.0, plate.top), (1.0, plate.bottom)],
        ));
        canvas.draw_path(&body, &fill);
        if !fills_body {
            lit();
        }
    }

    let share = if fills_body {
        1.0
    } else {
        ICON_PLATE.logo_scale
    };
    let fit = share * ICON_PLATE.body * side / frame.extent;
    let sampling = SamplingMode::Mitchell.sampling_options();
    let draw = |paint: &Paint, drop: f32| {
        canvas.save();
        canvas.translate((
            side / 2.0 - frame.center.0 * fit,
            side / 2.0 - frame.center.1 * fit + drop,
        ));
        canvas.scale((fit, fit));
        canvas.draw_image_with_sampling_options(art, (0, 0), sampling, Some(paint));
        canvas.restore();
    };
    if fills_body {
        canvas.save();
        canvas.clip_path(&body, ClipOp::Intersect, true);
    }
    let mut cast = Paint::default();
    cast.set_anti_alias(true);
    cast.set_color_filter(color_filters::blend(Color::BLACK, BlendMode::SrcIn));
    cast.set_alpha_f(ICON_PLATE.logo_shadow_opacity * glass);
    draw(&cast, ICON_PLATE.logo_shadow_offset * side);
    let mut logo = Paint::default();
    logo.set_anti_alias(true);
    if let Some(matrix) = matrix {
        logo.set_color_filter(color_filters::matrix_row_major(
            &matrix,
            color_filters::Clamp::Yes,
        ));
    }
    draw(&logo, 0.0);
    if fills_body {
        canvas.restore();
        if !glass_plate {
            lit();
        }
    }
    Some(ImageHandle::new(surface.image_snapshot(), Bytes::new()))
}

// shape = (light reach, sharpness, outline on the top and bottom, 1 for the outline); ramp = the
// angles over which the outline grows to whole; side_reach = degrees per px past a corner.
const EDGE: &str = "
uniform float4 frame;
uniform float4 shape;
uniform half4 top;
uniform half4 bottom;
uniform float2 ramp;
uniform float corner;
uniform float side_reach;

half4 main(float2 p) {
    float2 local = p - frame.xy;
    float2 near = min(local, frame.zw - local);
    float angle = near.x >= corner ? 0.0
        : near.y >= corner ? 90.0 + (near.y - corner) * side_reach
        : degrees(atan(corner - near.x, corner - near.y));
    float strength = shape.w < 0.5
        ? exp(-pow(angle / shape.x, shape.y))
        : shape.z + (1.0 - shape.z) * clamp((min(angle, 90.0) - ramp.x) / (ramp.y - ramp.x), 0.0, 1.0);
    return (local.y < frame.w * 0.5 ? top : bottom) * half(strength);
}
";

thread_local! {
    static EDGE_EFFECT: Option<RuntimeEffect> = RuntimeEffect::make_for_shader(EDGE, None)
        .inspect_err(|error| tracing::warn!(%error, "BarrierKit: the plate edge shader did not compile"))
        .ok();
}

fn edge_paint(
    frame: [f32; 4],
    corner: f32,
    outline: bool,
    (top, bottom): (Rgba, Rgba),
    width: f32,
) -> Option<Paint> {
    let premultiplied = |c: Rgba| [c.r * c.a, c.g * c.a, c.b * c.a, c.a];
    let mut values = frame.to_vec();
    values.extend([
        ICON_PLATE.light_reach,
        ICON_PLATE.light_sharpness,
        ICON_PLATE.outline_ends,
        f32::from(u8::from(outline)),
    ]);
    values.extend(premultiplied(top));
    values.extend(premultiplied(bottom));
    values.extend([
        ICON_PLATE.outline_from,
        ICON_PLATE.outline_to,
        corner,
        ICON_PLATE.light_side / frame[3],
    ]);
    let bytes: Vec<u8> = values
        .iter()
        .flat_map(|value| value.to_ne_bytes())
        .collect();
    let shader = EDGE_EFFECT.with(|effect| {
        effect
            .as_ref()?
            .make_shader(Data::new_copy(&bytes), &[], None)
    })?;
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(width);
    paint.set_shader(shader);
    Some(paint)
}

/// A plate's light along its top and bottom edges, which turns each corner and ends in a point
/// down the side, and the closed outline of clear and tinted plates; both inside `body`, whose
/// square frame starts at `origin`, measures `side` and turns its corners on radius `corner`.
pub(crate) fn edge(
    canvas: &Canvas,
    body: &Path,
    origin: (f32, f32),
    side: f32,
    corner: f32,
    plate: &Plate,
) {
    let frame = [origin.0, origin.1, side, side];
    let width = ICON_PLATE.edge_width * side;
    let outlined = plate.outline.a > 0.0;
    canvas.save();
    canvas.clip_path(body, ClipOp::Intersect, true);
    // The light sits just inside the outline, so with one it is drawn twice as deep.
    let light = if outlined { 4.0 } else { 2.0 } * width;
    if let Some(paint) = edge_paint(frame, corner, false, plate.light, light) {
        canvas.draw_path(body, &paint);
    }
    if outlined
        && let Some(paint) = edge_paint(
            frame,
            corner,
            true,
            (plate.outline, plate.outline),
            2.0 * width,
        )
    {
        canvas.draw_path(body, &paint);
    }
    canvas.restore();
}

type TilePlateKey = (u32, u32, [[u32; 4]; 5]);

thread_local! {
    static TILE_PLATES: RefCell<HashMap<TilePlateKey, Option<ImageHandle>>> =
        RefCell::new(HashMap::new());
}

/// A symbol tile's plate, `size` points square with corners of `radius`, rasterized once per look.
pub(crate) fn tile_plate(plate: &Plate, size: f32, radius: f32) -> Option<ImageHandle> {
    let scale = *Platform::get().current_window().scale_factor.read() as f32;
    let side = (size * scale).round().max(1.0);
    let radius = radius * scale;
    let bits = |c: Rgba| [c.r, c.g, c.b, c.a].map(f32::to_bits);
    let colors = [
        plate.top,
        plate.bottom,
        plate.light.0,
        plate.light.1,
        plate.outline,
    ];
    let key = (side.to_bits(), radius.to_bits(), colors.map(bits));
    TILE_PLATES.with_borrow_mut(|cache| {
        if let Some(handle) = cache.get(&key) {
            return handle.clone();
        }
        let handle = draw_tile_plate(plate, side, radius);
        if cache.len() >= TILE_PLATE_CAPACITY {
            cache.clear();
        }
        cache.insert(key, handle.clone());
        handle
    })
}

fn draw_tile_plate(plate: &Plate, side: f32, radius: f32) -> Option<ImageHandle> {
    let mut surface = raster_n32_premul((side as i32, side as i32))?;
    let canvas = surface.canvas();
    let body = Path::rrect(
        RRect::new_rect_xy(SkRect::from_wh(side, side), radius, radius),
        None,
    );
    let mut fill = Paint::default();
    fill.set_anti_alias(true);
    fill.set_shader(linear(
        (0.0, 0.0),
        (0.0, side),
        &[(0.0, plate.top), (1.0, plate.bottom)],
    ));
    canvas.draw_path(&body, &fill);
    edge(canvas, &body, (0.0, 0.0), side, radius, plate);
    Some(ImageHandle::new(surface.image_snapshot(), Bytes::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIDE: usize = 20;

    fn bitmap(pixel: impl Fn(usize, usize) -> [u8; 4]) -> Vec<u8> {
        (0..SIDE * SIDE)
            .flat_map(|index| pixel(index % SIDE, index / SIDE))
            .collect()
    }

    fn red_plate_with_white_card(x: usize, y: usize) -> [u8; 4] {
        let inner = 2..SIDE - 2;
        let corner = !inner.contains(&x) && !inner.contains(&y);
        match (corner, (8..14).contains(&x) && (6..16).contains(&y)) {
            (true, _) => [0, 0, 0, 0],
            (false, true) => [255, 255, 255, 255],
            (false, false) => [255, 84, 43, 255],
        }
    }

    fn disc(x: usize, y: usize) -> [u8; 4] {
        let (dx, dy) = (x as f32 - 9.5, y as f32 - 9.5);
        let alpha = if dx.hypot(dy) <= 10.0 { 255 } else { 0 };
        [40, 120, 220, alpha]
    }

    #[test]
    fn a_rounded_square_brings_its_own_plate_and_a_round_logo_does_not() {
        let plate = bitmap(red_plate_with_white_card);
        let bounds = visible_bounds(&plate, SIDE).unwrap();
        assert_eq!(bounds, [0, 0, SIDE, SIDE]);
        assert!(has_own_plate(&plate, SIDE, bounds));
        let logo = bitmap(disc);
        assert!(!has_own_plate(
            &logo,
            SIDE,
            visible_bounds(&logo, SIDE).unwrap()
        ));
    }

    #[test]
    fn a_wide_bar_does_not_count_as_a_plate() {
        let bar = bitmap(|_, y| [0, 0, 0, if (5..15).contains(&y) { 255 } else { 0 }]);
        assert!(!has_own_plate(
            &bar,
            SIDE,
            visible_bounds(&bar, SIDE).unwrap()
        ));
    }

    #[test]
    fn the_plate_color_is_the_most_common_one_and_only_what_is_drawn_on_it_stays() {
        let plate = bitmap(red_plate_with_white_card);
        let bounds = [0, 0, SIDE, SIDE];
        let colors = plate_colors(&plate, SIDE, bounds).unwrap();
        assert_eq!(colors.0.to_rgba8(), [255, 84, 43, 255]);
        assert_eq!(colors.1.to_rgba8(), [255, 84, 43, 255]);
        let drawn = without_plate(&plate, SIDE, bounds, colors);
        let alpha = |x: usize, y: usize| drawn[(y * SIDE + x) * 4 + 3];
        assert_eq!(alpha(10, 10), 255);
        assert_eq!(alpha(3, 10), 0);
    }
}
