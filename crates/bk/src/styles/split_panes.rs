use ctdesign::SPLIT_PANES;

use crate::styles::{ControlStyle, Role, ShapeStyle, StateValue};

#[derive(Clone, Debug)]
pub struct SplitPanesStyle {
    /// Tengen: `divider_width`: `SPLIT_PANES.divider`.
    pub divider_width: f32,
    /// Tengen: `divider` `Role(Separator)`, the accent while the pointer is over it or drags it.
    pub divider: StateValue<ShapeStyle>,
}

impl ControlStyle for SplitPanesStyle {
    fn tengen() -> Self {
        Self {
            divider_width: SPLIT_PANES.divider,
            divider: StateValue::new(ShapeStyle::Role(Role::Separator))
                .hovered(ShapeStyle::Accent)
                .pressed(ShapeStyle::Accent),
        }
    }
}
