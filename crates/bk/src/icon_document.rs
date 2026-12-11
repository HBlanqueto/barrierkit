use std::collections::BTreeMap;
use std::path::Path;

use ctdesign::Rgba;
use freya_core::elements::image::SamplingMode;
use freya_core::prelude::Bytes;
use freya_engine::prelude::{
    BlendMode, Canvas, Data, Paint, Rect as SkRect, SkImage, raster_n32_premul,
};
use serde::Deserialize;
use serde::de::IgnoredAny;

use crate::style::linear;
use crate::symbol::{is_svg, pixel_size, rasterize_svg};

// Icon Composer draws macOS icons on a canvas of 1024 points.
const CANVAS: f32 = 1024.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Appearance {
    Light,
    Dark,
    // Icon Composer's mono look, which clear and tinted icons share.
    Tinted,
}

impl Appearance {
    fn key(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::Tinted => "tinted",
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "kebab-case", default)]
struct Document {
    fill: Option<Fill>,
    fill_specializations: Vec<Specialized<Fill>>,
    groups: Vec<Group>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "kebab-case", default)]
struct Group {
    layers: Vec<Layer>,
    #[serde(flatten)]
    look: Look,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "kebab-case", default)]
struct Layer {
    image_name: Option<String>,
    image_name_specializations: Vec<Specialized<String>>,
    fill: Option<Fill>,
    fill_specializations: Vec<Specialized<Fill>>,
    #[serde(flatten)]
    look: Look,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "kebab-case", default)]
struct Look {
    hidden: Option<bool>,
    hidden_specializations: Vec<Specialized<bool>>,
    opacity: Option<f32>,
    opacity_specializations: Vec<Specialized<f32>>,
    position: Option<Position>,
    position_specializations: Vec<Specialized<Position>>,
}

#[derive(Deserialize)]
struct Specialized<T> {
    appearance: Option<String>,
    idiom: Option<String>,
    value: T,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Fill {
    Paint(FillPaint),
    // `automatic`, `none`, `system-light` and `system-dark`: the kit's plate, or the layer's own colors.
    Keyword(IgnoredAny),
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "kebab-case", default)]
struct FillPaint {
    solid: Option<String>,
    linear_gradient: Vec<String>,
    automatic_gradient: Option<String>,
    orientation: Option<Orientation>,
}

#[derive(Deserialize, Clone, Copy)]
struct Orientation {
    start: Point,
    stop: Point,
}

#[derive(Deserialize, Clone, Copy)]
struct Point {
    x: f32,
    y: f32,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "kebab-case", default)]
struct Position {
    scale: f32,
    translation_in_points: [f32; 2],
}

impl Default for Position {
    fn default() -> Self {
        Self {
            scale: 1.0,
            translation_in_points: [0.0, 0.0],
        }
    }
}

/// The value for `appearance`: its own specialization for the Mac, else the one without an appearance, else `base`.
fn resolve<'a, T>(
    base: &'a Option<T>,
    specializations: &'a [Specialized<T>],
    appearance: Appearance,
) -> Option<&'a T> {
    let mac = specializations.iter().filter(|specialization| {
        specialization
            .idiom
            .as_deref()
            .is_none_or(|idiom| matches!(idiom, "macOS" | "square"))
    });
    let named = mac
        .clone()
        .find(|s| s.appearance.as_deref() == Some(appearance.key()));
    named
        .or_else(|| mac.clone().find(|s| s.appearance.is_none()))
        .map(|s| &s.value)
        .or(base.as_ref())
}

/// An Icon Composer color such as `srgb:1,0.5,0,1`, `display-p3:…` or `gray:0.5,1`, in sRGB; none for another space.
fn color(text: &str) -> Option<Rgba> {
    let (space, values) = text.split_once(':')?;
    let values: Vec<f32> = values
        .split(',')
        .map(|value| value.trim().parse().ok())
        .collect::<Option<_>>()?;
    match (space, values.as_slice()) {
        ("srgb" | "extended-srgb", &[r, g, b, a]) => Some(Rgba { r, g, b, a }),
        ("gray" | "extended-gray", &[white, a]) => Some(Rgba {
            r: white,
            g: white,
            b: white,
            a,
        }),
        ("display-p3" | "extended-display-p3", &[r, g, b, a]) => {
            let p3 = Rgba { r, g, b, a }.to_linear();
            let row = |m: [f32; 3]| m[0] * p3.r + m[1] * p3.g + m[2] * p3.b;
            Some(Rgba::from_linear(Rgba {
                r: row([1.2249, -0.2247, 0.0]),
                g: row([-0.0420, 1.0419, 0.0]),
                b: row([-0.0197, -0.0786, 1.0979]),
                a,
            }))
        }
        _ => None,
    }
}

impl FillPaint {
    fn colors(&self) -> Option<(Rgba, Rgba)> {
        let solid = self.solid.as_deref().or(self.automatic_gradient.as_deref());
        if let Some(solid) = solid.and_then(color) {
            return Some((solid, solid));
        }
        let first = color(self.linear_gradient.first()?)?;
        Some((first, color(self.linear_gradient.last()?)?))
    }
}

/// An Icon Composer `.icon` document: a folder with `icon.json` and its layers' pictures in `Assets`.
pub(crate) struct IconDocument {
    pub(crate) key: Bytes,
    document: Document,
    assets: BTreeMap<String, Bytes>,
}

impl PartialEq for IconDocument {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl IconDocument {
    /// None when `path` holds no `icon.json` or it does not parse.
    pub(crate) fn open(path: &Path) -> Option<Self> {
        let json = std::fs::read(path.join("icon.json")).ok()?;
        let document: Document = serde_json::from_slice(&json)
            .inspect_err(|error| {
                tracing::warn!(%error, path = %path.display(), "BarrierKit: the .icon document did not parse");
            })
            .ok()?;
        let assets: BTreeMap<String, Bytes> = document
            .groups
            .iter()
            .flat_map(|group| &group.layers)
            .flat_map(|layer| {
                let named = layer.image_name_specializations.iter().map(|s| &s.value);
                layer.image_name.iter().chain(named)
            })
            // A name is a file in `Assets`, never a path out of the document.
            .filter(|name| Path::new(name).file_name() == Some(name.as_ref()))
            .filter_map(|name| {
                let bytes = std::fs::read(path.join("Assets").join(name)).ok()?;
                Some((name.clone(), Bytes::from(bytes)))
            })
            .collect();
        let key = assets.values().fold(json, |mut key, bytes| {
            key.extend_from_slice(bytes);
            key
        });
        Some(Self {
            key: Bytes::from(key),
            document,
            assets,
        })
    }

    /// The background's colors at its top and bottom; none for `automatic`, `none` and the system fills.
    pub(crate) fn fill(&self, appearance: Appearance) -> Option<(Rgba, Rgba)> {
        let document = &self.document;
        match resolve(&document.fill, &document.fill_specializations, appearance)? {
            Fill::Paint(paint) => paint.colors(),
            Fill::Keyword(_) => None,
        }
    }

    /// The groups and their layers, back to front, `side` pixels square, without the background.
    pub(crate) fn layers(&self, side: u32, appearance: Appearance) -> Option<SkImage> {
        let mut surface = raster_n32_premul((side as i32, side as i32))?;
        let canvas = surface.canvas();
        let scale = side as f32 / CANVAS;
        canvas.scale((scale, scale));
        // icon.json lists groups and layers front to back.
        for group in self.document.groups.iter().rev() {
            if !group.look.shown(canvas, appearance) {
                continue;
            }
            for layer in group.layers.iter().rev() {
                let name = resolve(
                    &layer.image_name,
                    &layer.image_name_specializations,
                    appearance,
                );
                let Some(bytes) = name.and_then(|name| self.assets.get(name)) else {
                    continue;
                };
                if !layer.look.shown(canvas, appearance) {
                    continue;
                }
                draw_asset(canvas, bytes, scale);
                let fill = resolve(&layer.fill, &layer.fill_specializations, appearance);
                if let Some(Fill::Paint(paint)) = fill
                    && let Some(mut paint) = fill_paint(paint)
                {
                    paint.set_blend_mode(BlendMode::SrcIn);
                    canvas.draw_paint(&paint);
                }
                canvas.restore();
            }
            canvas.restore();
        }
        Some(surface.image_snapshot())
    }
}

impl Look {
    /// Opens a layer with the look's opacity and position and says true, or says false when it is hidden; a true needs a `restore`.
    fn shown(&self, canvas: &Canvas, appearance: Appearance) -> bool {
        if resolve(&self.hidden, &self.hidden_specializations, appearance) == Some(&true) {
            return false;
        }
        let opacity = resolve(&self.opacity, &self.opacity_specializations, appearance);
        canvas.save_layer_alpha_f(None, opacity.copied().unwrap_or(1.0));
        if let Some(position) = resolve(&self.position, &self.position_specializations, appearance)
        {
            let [x, y] = position.translation_in_points;
            let center = CANVAS / 2.0;
            canvas.translate((center + x, center + y));
            canvas.scale((position.scale, position.scale));
            canvas.translate((-center, -center));
        }
        true
    }
}

fn fill_paint(fill: &FillPaint) -> Option<Paint> {
    let (top, bottom) = fill.colors()?;
    let orientation = fill.orientation.unwrap_or(Orientation {
        start: Point { x: 0.5, y: 0.0 },
        stop: Point { x: 0.5, y: 1.0 },
    });
    let point = |p: Point| (p.x * CANVAS, p.y * CANVAS);
    let mut paint = Paint::default();
    paint.set_shader(linear(
        point(orientation.start),
        point(orientation.stop),
        &[(0.0, top), (1.0, bottom)],
    ));
    Some(paint)
}

// shortcut: a picture sits centered at its own size in points, as Icon Composer imports it; layers moved in the editor carry a position.
fn draw_asset(canvas: &Canvas, bytes: &[u8], scale: f32) {
    let Some((width, height)) = pixel_size(bytes) else {
        return;
    };
    let (width, height) = (width as f32, height as f32);
    // `rasterize_svg` draws into a square, centered.
    let (image, size) = if is_svg(bytes) {
        let side = width.max(height);
        (
            rasterize_svg(bytes, (side * scale).round() as u32),
            (side, side),
        )
    } else {
        (
            SkImage::from_encoded(Data::new_copy(bytes)),
            (width, height),
        )
    };
    let Some(image) = image else {
        return;
    };
    let rect = SkRect::from_xywh(
        (CANVAS - size.0) / 2.0,
        (CANVAS - size.1) / 2.0,
        size.0,
        size.1,
    );
    canvas.draw_image_rect_with_sampling_options(
        &image,
        None,
        rect,
        SamplingMode::Mitchell.sampling_options(),
        &Paint::default(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const FACE: &str = r#"{
        "fill": {"linear-gradient": ["srgb:1,0,0,1", "srgb:0,0,1,1"]},
        "fill-specializations": [{"appearance": "dark", "value": "system-dark"}],
        "groups": [{"layers": [{
            "image-name": "face.svg",
            "fill-specializations": [
                {"appearance": "dark", "value": {"solid": "gray:0.25,1"}},
                {"appearance": "tinted", "value": {"solid": "srgb:1,1,1,1"}},
                {"appearance": "tinted", "idiom": "watchOS", "value": {"solid": "srgb:0,1,0,1"}}
            ]
        }]}]
    }"#;

    fn solid(fill: Option<&Fill>) -> Option<Rgba> {
        match fill? {
            Fill::Paint(paint) => paint.colors().map(|(top, _)| top),
            Fill::Keyword(_) => None,
        }
    }

    #[test]
    fn a_specialization_wins_for_its_appearance_on_the_mac_and_the_base_stays_for_the_others() {
        let document: Document = serde_json::from_str(FACE).unwrap();
        let layer = &document.groups[0].layers[0];
        let fill = |appearance| {
            solid(resolve(
                &layer.fill,
                &layer.fill_specializations,
                appearance,
            ))
        };
        assert_eq!(fill(Appearance::Light), None);
        assert_eq!(fill(Appearance::Dark).map(|c| c.r), Some(0.25));
        assert_eq!(fill(Appearance::Tinted).map(|c| c.g), Some(1.0));
        assert_eq!(fill(Appearance::Tinted).map(|c| c.r), Some(1.0));
    }

    #[test]
    fn the_background_is_its_gradient_and_a_system_fill_leaves_the_plate_to_the_kit() {
        let document: Document = serde_json::from_str(FACE).unwrap();
        let fill = |appearance| match resolve(
            &document.fill,
            &document.fill_specializations,
            appearance,
        ) {
            Some(Fill::Paint(paint)) => paint.colors(),
            _ => None,
        };
        let (top, bottom) = fill(Appearance::Light).unwrap();
        assert_eq!((top.r, bottom.b), (1.0, 1.0));
        assert!(fill(Appearance::Dark).is_none());
    }

    #[test]
    fn colors_read_srgb_gray_and_display_p3_and_refuse_other_spaces() {
        assert_eq!(
            color("srgb:0.5,0.25,1,1"),
            Some(Rgba {
                r: 0.5,
                g: 0.25,
                b: 1.0,
                a: 1.0
            })
        );
        assert_eq!(
            color("extended-gray:0.5,0.5").map(|c| (c.g, c.a)),
            Some((0.5, 0.5))
        );
        let white = color("display-p3:1,1,1,1").unwrap();
        assert!(
            [white.r, white.g, white.b]
                .iter()
                .all(|c| (c - 1.0).abs() < 0.002)
        );
        let red = color("display-p3:0.9553,0.383,0.2394,1").unwrap();
        assert!(red.r > 0.99 && red.g < 0.383 && red.b < 0.2394);
        assert_eq!(color("lab:50,0,0,1"), None);
    }
}
