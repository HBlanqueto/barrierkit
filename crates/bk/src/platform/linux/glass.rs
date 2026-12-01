use sctk::reexports::client::Proxy;

use crate::platform::GlassOutbox;
use crate::platform::linux::{
    effects::{BlendingMode, Material},
    window_style::{LimitlessWindowStyleV1, wire},
};
use crate::platform::runtime::Runtime;
use crate::platform::surface::SurfaceWindow;

impl GlassOutbox {
    // A tab shown again sends its panels again: its window still holds the last tab's.
    pub(crate) fn resend(&self) {
        self.0.borrow_mut().1 = true;
    }
}

/// The protocol's rect array: each `(x, y, width, height)` as four native-endian `i32`s.
pub fn packed(rects: &[(i32, i32, i32, i32)]) -> Vec<u8> {
    rects
        .iter()
        .flat_map(|&(x, y, width, height)| [x, y, width, height])
        .flat_map(i32::to_ne_bytes)
        .collect()
}

const KNOB_VERSION: u32 = 9;
const POPUP_FRAMES_VERSION: u32 = 2;

impl Runtime {
    pub(crate) fn knobs_style(&self) -> Option<LimitlessWindowStyleV1> {
        self.window_style
            .clone()
            .filter(|style| style.version() >= KNOB_VERSION)
    }

    pub(crate) fn glass_supported(&self) -> bool {
        self.effects.is_some()
    }

    pub(crate) fn backdrop_supported(&self) -> bool {
        self.subcompositor.is_some() && self.effects.is_some()
    }

    // Malaysia frames the popups of clients of window_style version 2 (set_popover) and later; the local rewrite,
    // at version 1, draws none.
    pub(crate) fn popup_frames_supported(&self) -> bool {
        self.window_style
            .as_ref()
            .is_some_and(|style| style.version() >= POPUP_FRAMES_VERSION)
    }

    pub(crate) fn knobs_supported(&self) -> bool {
        self.knobs_style().is_some()
    }
}

impl SurfaceWindow {
    // The panels go out before the buffer they describe, so both land in one commit.
    pub(crate) fn flush_glass(&mut self) {
        let (Some(panels), Some(effects)) = (self.app.glass.take(), &self.effects) else {
            return;
        };
        let sidebar = self.behind_window.get_or_insert_with(|| {
            let sidebar = effects.visual(&self.surface);
            sidebar.set_material(if panels.sheet {
                Material::Sheet
            } else {
                Material::Sidebar
            });
            sidebar.set_blending_mode(BlendingMode::BehindWindow);
            sidebar
        });
        let rects: Vec<_> = panels.rects.into_iter().chain(panels.inspector).collect();
        sidebar.set_shape(panels.radius, packed(&rects));
        self.glass_holes = rects;
    }

    pub(crate) fn flush_knobs(&mut self) {
        let (Some(knobs), Some(style)) = (self.app.knobs.take(), &self.knobs_style) else {
            return;
        };
        style.set_knobs(
            &self.surface,
            wire(knobs.kind as u32),
            knobs.tint,
            packed(&knobs.rects),
        );
    }
}
