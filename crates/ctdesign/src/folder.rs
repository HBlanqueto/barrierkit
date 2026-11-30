use crate::Rgba;

/// The colors of the Malaysia icon theme's folder template (`folder-palette.json`): `light` as the files write
/// them, `tinted` as an HSL lightness and a share of the tint's saturation.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
pub struct FolderPalette {
    pub light: FolderColors<String>,
    pub tinted: FolderColors<[f32; 2]>,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
pub struct FolderColors<T> {
    pub back: [T; 2],
    pub front: [T; 2],
    pub glyph: T,
    pub hi: f64,
}

impl FolderPalette {
    /// Each light string of the template and what replaces it for `tint`, with the tint's hue.
    pub fn replacements(&self, tint: Rgba) -> Vec<(String, String)> {
        let (hue, saturation, _) = tint.to_hsl();
        let shade = |[lightness, share]: [f32; 2]| {
            let [r, g, b, _] =
                Rgba::from_hsl(hue, (saturation * share).min(1.0), lightness, 1.0).to_rgba8();
            format!("#{r:02x}{g:02x}{b:02x}")
        };
        let (light, tinted) = (&self.light, &self.tinted);
        let colors = light.back.iter().chain(&light.front).chain([&light.glyph]);
        let shades = tinted
            .back
            .iter()
            .chain(&tinted.front)
            .chain([&tinted.glyph]);
        colors
            .cloned()
            .zip(shades.map(|spec| shade(*spec)))
            .chain([(
                format!("stroke-opacity=\"{}\"", light.hi),
                format!("stroke-opacity=\"{}\"", tinted.hi),
            )])
            .collect()
    }

    /// A light folder SVG of the theme in `tint`.
    pub fn tint(&self, svg: &str, tint: Rgba) -> String {
        self.replacements(tint)
            .into_iter()
            .fold(svg.to_owned(), |svg, (from, to)| svg.replace(&from, &to))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> FolderPalette {
        FolderPalette {
            light: FolderColors {
                back: ["#7ebee8".into(), "#6cb5e1".into()],
                front: ["#87ccf2".into(), "#66b1de".into()],
                glyph: "#5596bc".into(),
                hi: 0.65,
            },
            tinted: FolderColors {
                back: [[0.46, 0.75], [0.34, 0.75]],
                front: [[0.66, 0.85], [0.52, 0.85]],
                glyph: [0.22, 0.8],
                hi: 0.35,
            },
        }
    }

    #[test]
    fn a_tint_gives_the_colors_the_theme_build_gives() {
        let tinted: Vec<String> = palette()
            .replacements(Rgba::rgb8(0xe8, 0xa3, 0x3d))
            .into_iter()
            .map(|(_, to)| to)
            .collect();
        assert_eq!(
            tinted,
            [
                "#bb8330",
                "#8a6123",
                "#e2b46e",
                "#d79433",
                "#5b3f15",
                "stroke-opacity=\"0.35\""
            ]
        );
    }

    #[test]
    fn tint_replaces_every_light_color_and_the_highlight() {
        let svg = r##"<stop stop-color="#87ccf2"/><path fill="#5596bc" stroke-opacity="0.65"/>"##;
        assert_eq!(
            palette().tint(svg, Rgba::rgb8(0xe8, 0xa3, 0x3d)),
            r##"<stop stop-color="#e2b46e"/><path fill="#5b3f15" stroke-opacity="0.35"/>"##
        );
    }
}
