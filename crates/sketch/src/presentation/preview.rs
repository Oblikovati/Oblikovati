// SPDX-License-Identifier: GPL-2.0-only

//! Transient strokes at the cursor: the result of the next click, and the entities it uses (#4308).

use super::entity_style::curve_role_line_style;
use super::types::{
    SketchOverlayPalette, SketchPointStyle, SketchRenderBatch, SketchRenderItem, SketchRenderPlane,
    SketchRenderPrimitive,
};
use crate::kernel::planar_curve::sketch::{
    PlacementPreviewMember, SketchDisplayPrimitive, SketchSamplingOptionsV1,
    sample_sketch_preview_members,
};
use crate::sketch::{Sketch2D, SketchEntityId};
use oblikovati_api::types::Rgba;
use oblikovati_command_core::SketchOverlaySampler;

const MAXIMUM_CURVE_POINTS: u32 = 4096;

/// A copy of the geometry, so that a zoom change needs no document access.
#[derive(Debug)]
pub(crate) struct SketchClickStrokes {
    pub plane: SketchRenderPlane,
    /// The sketch after the click, and the entities that the click makes or changes.
    pub result: Option<(Sketch2D, Vec<SketchEntityId>)>,
    /// The sketch now, and the entities that the tool uses.
    pub used: (Sketch2D, Vec<SketchEntityId>),
    pub selected: Vec<SketchEntityId>,
    /// The ends of the ellipse axes that the selected relations hold.
    pub axes: Vec<[[f64; 2]; 2]>,
}

impl SketchOverlaySampler for SketchClickStrokes {
    fn sample(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String> {
        let options = SketchSamplingOptionsV1 {
            working_scale: 1.,
            deflection,
            maximum_curve_points: MAXIMUM_CURVE_POINTS,
        };
        let mut batch = SketchRenderBatch::default();
        let (geometry, used) = &self.used;
        let now = [
            (geometry, &self.selected, &palette.selected),
            (geometry, used, &palette.candidate),
        ];
        let result = self.result.iter();
        let result = result.map(|(geometry, made)| (geometry, made, &palette.preview));
        for (geometry, members, color) in result.chain(now) {
            let sampled = sample_sketch_preview_members(geometry, members, options)?;
            let items = sampled.iter().map(|member| self.item(member, color));
            batch.items.extend(items);
        }
        let axes = self.axes.iter().map(|axis| self.axis(axis, palette));
        batch.items.extend(axes);
        Ok(batch)
    }
}

impl SketchClickStrokes {
    fn axis(&self, ends: &[[f64; 2]; 2], palette: &SketchOverlayPalette) -> SketchRenderItem {
        let member = PlacementPreviewMember {
            member_index: 0,
            primitive: SketchDisplayPrimitive::Curve(ends.to_vec()),
            construction: false,
            centerline: false,
            center_point: false,
        };
        self.item(&member, &palette.selected)
    }

    fn item(&self, member: &PlacementPreviewMember, color: &Rgba) -> SketchRenderItem {
        SketchRenderItem {
            entity_key: None,
            is_text: false,
            primitive: build_member(self.plane, member, color),
        }
    }
}

fn build_member(
    plane: SketchRenderPlane,
    member: &PlacementPreviewMember,
    color: &Rgba,
) -> SketchRenderPrimitive {
    let paths = match &member.primitive {
        SketchDisplayPrimitive::Point(point) => {
            return SketchRenderPrimitive::Point2D {
                plane,
                position: *point,
                style: if member.center_point {
                    SketchPointStyle::Cross
                } else {
                    SketchPointStyle::Dot
                },
                color: color.clone(),
                transient: true,
            };
        }
        SketchDisplayPrimitive::Curve(points) => vec![points.clone()],
        SketchDisplayPrimitive::GlyphEdges(edges) => edges.clone(),
    };
    SketchRenderPrimitive::Paths2D {
        plane,
        paths,
        color: color.clone(),
        line_style: curve_role_line_style(member.construction, member.centerline),
        width: 1.0,
        transient: true,
    }
}
