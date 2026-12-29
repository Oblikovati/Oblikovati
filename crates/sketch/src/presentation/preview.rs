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
    /// The ellipse axes that the selected relations hold, and the selected parts of splines.
    pub lines: Vec<[[f64; 2]; 2]>,
    /// The markers at the ends of the selected spline handles.
    pub handle_ends: Vec<[f64; 2]>,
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
        self.append_groups(&mut batch, options, palette)?;
        let marks = self.selected_marks();
        batch
            .items
            .extend(marks.map(|mark| self.selected_mark(mark, palette)));
        Ok(batch)
    }
}

impl SketchClickStrokes {
    fn selected_marks(&self) -> impl Iterator<Item = SketchDisplayPrimitive> + '_ {
        let lines = self.lines.iter();
        let lines = lines.map(|line| SketchDisplayPrimitive::Curve(line.to_vec()));
        let ends = self.handle_ends.iter().copied();
        lines.chain(ends.map(SketchDisplayPrimitive::Point))
    }

    fn append_groups(
        &self,
        batch: &mut SketchRenderBatch,
        options: SketchSamplingOptionsV1,
        palette: &SketchOverlayPalette,
    ) -> Result<(), String> {
        let (geometry, used) = &self.used;
        let now = [
            (geometry, &self.selected, &palette.selected),
            (geometry, used, &palette.candidate),
        ];
        let result = self.result.iter().map(|(g, m)| (g, m, &palette.preview));
        for (geometry, members, color) in result.chain(now) {
            let sampled = sample_sketch_preview_members(geometry, members, options)?;
            batch
                .items
                .extend(sampled.iter().map(|m| self.item(m, color)));
        }
        Ok(())
    }

    fn selected_mark(
        &self,
        primitive: SketchDisplayPrimitive,
        palette: &SketchOverlayPalette,
    ) -> SketchRenderItem {
        let member = PlacementPreviewMember {
            member_index: 0,
            primitive,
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
    if let SketchDisplayPrimitive::Point(p) = &member.primitive {
        return build_member_point(plane, *p, member.center_point, color);
    }
    let paths = member_curve_paths(&member.primitive);
    let line_style = curve_role_line_style(member.construction, member.centerline);
    SketchRenderPrimitive::Paths2D {
        plane,
        paths,
        color: color.clone(),
        line_style,
        width: 1.0,
        transient: true,
    }
}

fn member_curve_paths(primitive: &SketchDisplayPrimitive) -> Vec<Vec<[f64; 2]>> {
    match primitive {
        SketchDisplayPrimitive::Curve(points) => vec![points.clone()],
        SketchDisplayPrimitive::GlyphEdges(edges) => edges.clone(),
        SketchDisplayPrimitive::Point(_) => Vec::new(),
    }
}

fn build_member_point(
    plane: SketchRenderPlane,
    position: [f64; 2],
    center_point: bool,
    color: &Rgba,
) -> SketchRenderPrimitive {
    let style = if center_point {
        SketchPointStyle::Cross
    } else {
        SketchPointStyle::Dot
    };
    SketchRenderPrimitive::Point2D {
        plane,
        position,
        style,
        color: color.clone(),
        transient: true,
    }
}
