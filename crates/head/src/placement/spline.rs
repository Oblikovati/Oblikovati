// SPDX-License-Identifier: GPL-2.0-only
//! Transient state for interactive 2D interpolation-spline placement.
use oblikovati_model::sketch::{SketchEntityId, SketchPointInput};

pub(crate) type SplineDragPress = ([i32; 2], Option<(SketchEntityId, [f64; 2])>);

#[derive(Clone, Debug, Default)]
pub(crate) struct SplinePlacementData {
    pub points: Vec<SketchPointInput>,
    pub positions: Vec<[f64; 2]>,
    pub error_message: Option<String>,
    pub drag_press: Option<SplineDragPress>,
    pub last_click_pixel: Option<[i32; 2]>,
}

impl SplinePlacementData {
    pub(crate) fn clear(&mut self) {
        self.points.clear();
        self.positions.clear();
        self.error_message = None;
        self.drag_press = None;
        self.last_click_pixel = None;
    }

    pub(crate) fn push_point(&mut self, input: SketchPointInput, position: [f64; 2]) {
        self.points.push(input);
        self.positions.push(position);
    }

    pub(crate) fn can_accept(&self) -> bool {
        self.positions.len() >= 2
    }
}
