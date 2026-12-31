// SPDX-License-Identifier: GPL-2.0-only

//! Transient strokes at the cursor: the result of the next click, and the entities it uses (#4308).

use super::entity_style::curve_role_line_style;
use super::types::{
    SketchLineStyle, SketchOverlayPalette, SketchPointStyle, SketchRenderBatch, SketchRenderItem,
    SketchRenderPlane, SketchRenderPrimitive,
};
use crate::kernel::planar_curve::sketch::{
    PlacementPreviewMember, SketchDisplayPrimitive, SketchSamplingOptionsV1,
    sample_sketch_preview_members,
};
use crate::sketch::{Sketch2D, SketchEntityId};
use oblikovati_api::types::Rgba;
use oblikovati_command_core::SketchOverlaySampler;
use std::sync::Arc;

const MAXIMUM_CURVE_POINTS: u32 = 4096;
/// The color of a copy that a pattern leaves out.
const SKIPPED: Rgba = Rgba {
    r: 1.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};
/// The color of the base points of the copies of a pattern.
const MARKER: Rgba = Rgba {
    r: 0.0,
    g: 1.0,
    b: 0.0,
    a: 1.0,
};
/// The color of the item below the pointer: a bright green, which is different from the selection
/// and from the usual color of each curve.
const HOVER_COLOR: Rgba = Rgba {
    r: 0.15,
    g: 0.9,
    b: 0.3,
    a: 1.0,
};
/// The color of the boundary of a pattern.
const FILL: Rgba = Rgba {
    r: 0.16,
    g: 0.27,
    b: 0.48,
    a: 1.0,
};

/// A copy of the geometry, so that a zoom change needs no document access.
#[derive(Debug)]
pub(crate) struct SketchClickStrokes {
    pub plane: SketchRenderPlane,
    /// The sketch after the click, and the entities that the click makes or changes.
    pub result: Option<(Sketch2D, Vec<SketchEntityId>)>,
    /// The copies that a pattern leaves out.
    pub skipped: Vec<(Sketch2D, Vec<SketchEntityId>)>,
    /// The lines that fill the boundary of a pattern.
    pub fill: Vec<[[f64; 2]; 2]>,
    /// The base points of the copies of a pattern.
    pub markers: Vec<[f64; 2]>,
    /// The sketch now, and the entities that the tool uses.
    pub used: (Sketch2D, Vec<SketchEntityId>),
    /// The entity below the pointer, when it is not selected or used already.
    pub hovered: Vec<SketchEntityId>,
    /// The axis of the ellipse below the pointer that a relation command takes.
    pub hovered_axis: Option<[[f64; 2]; 2]>,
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
        batch.items.extend(fill_strokes(self.plane, &self.fill));
        self.append_skipped(&mut batch, options)?;
        self.append_groups(&mut batch, options, palette)?;
        self.append_marks(&mut batch, palette);
        Ok(batch)
    }
}

impl SketchClickStrokes {
    /// No strokes in this plane.
    pub(super) fn empty(plane: SketchRenderPlane) -> Self {
        Self {
            plane,
            result: None,
            skipped: Vec::new(),
            fill: Vec::new(),
            markers: Vec::new(),
            used: Default::default(),
            hovered: Vec::new(),
            hovered_axis: None,
            selected: Vec::new(),
            lines: Vec::new(),
            handle_ends: Vec::new(),
        }
    }

    fn append_marks(&self, batch: &mut SketchRenderBatch, palette: &SketchOverlayPalette) {
        let markers = self.markers.iter().map(|at| self.base_marker(*at));
        batch.items.extend(markers);
        let marks = self.selected_marks();
        let marks = marks.map(|mark| self.mark(mark, &palette.selected));
        batch.items.extend(marks);
        let axis = self.hovered_axis.iter();
        let axis = axis.map(|line| SketchDisplayPrimitive::Curve(line.to_vec()));
        let axis = axis.map(|line| dashed(self.mark(line, &HOVER_COLOR)));
        batch.items.extend(axis);
    }

    fn base_marker(&self, at: [f64; 2]) -> SketchRenderItem {
        transient_item(build_member_point(self.plane, at, false, &MARKER))
    }

    fn selected_marks(&self) -> impl Iterator<Item = SketchDisplayPrimitive> + '_ {
        let lines = self.lines.iter();
        let lines = lines.map(|line| SketchDisplayPrimitive::Curve(line.to_vec()));
        let ends = self.handle_ends.iter().copied();
        lines.chain(ends.map(SketchDisplayPrimitive::Point))
    }

    /// The user must see each copy that is not there, to restore it.
    fn append_skipped(
        &self,
        batch: &mut SketchRenderBatch,
        options: SketchSamplingOptionsV1,
    ) -> Result<(), String> {
        for (geometry, members) in &self.skipped {
            let sampled = sample_sketch_preview_members(geometry, members, options)?;
            let marks = sampled.iter().map(|member| self.item(member, &SKIPPED));
            batch.items.extend(marks.map(dashed));
        }
        Ok(())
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
            (geometry, &self.hovered, &HOVER_COLOR),
        ];
        let result = self.result.iter().map(|(g, m)| (g, m, &palette.preview));
        for (geometry, members, color) in result.chain(now) {
            let sampled = sample_sketch_preview_members(geometry, members, options)?;
            let items = sampled.iter().map(|member| self.item(member, color));
            batch.items.extend(items);
        }
        Ok(())
    }

    fn mark(&self, primitive: SketchDisplayPrimitive, color: &Rgba) -> SketchRenderItem {
        let member = PlacementPreviewMember {
            member_index: 0,
            primitive,
            construction: false,
            centerline: false,
            center_point: false,
        };
        self.item(&member, color)
    }

    fn item(&self, member: &PlacementPreviewMember, color: &Rgba) -> SketchRenderItem {
        transient_item(build_member(self.plane, member, color))
    }
}

/// Parallel lines in the color of a fill; `None` without lines.
pub(crate) fn fill_strokes(
    plane: SketchRenderPlane,
    lines: &[[[f64; 2]; 2]],
) -> Option<SketchRenderItem> {
    let fill = SketchRenderPrimitive::Paths2D {
        plane,
        paths: lines.iter().map(|line| line.to_vec()).collect(),
        color: FILL,
        line_style: SketchLineStyle::Solid,
        width: 1.0,
        transient: true,
    };
    (!lines.is_empty()).then_some(transient_item(fill))
}

/// Strokes with a fill below them.
#[derive(Debug)]
struct FilledStrokes {
    fill: SketchRenderItem,
    strokes: Arc<dyn SketchOverlaySampler>,
}

impl SketchOverlaySampler for FilledStrokes {
    fn sample(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String> {
        let mut batch = self.strokes.sample(deflection, palette)?;
        batch.items.insert(0, self.fill.clone());
        Ok(batch)
    }
}

pub(crate) fn with_fill(
    fill: SketchRenderItem,
    strokes: Arc<dyn SketchOverlaySampler>,
) -> Arc<dyn SketchOverlaySampler> {
    Arc::new(FilledStrokes { fill, strokes })
}

/// Strokes with other strokes above them.
#[derive(Debug)]
struct StackedStrokes {
    under: Arc<dyn SketchOverlaySampler>,
    above: SketchClickStrokes,
}

impl SketchOverlaySampler for StackedStrokes {
    fn sample(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String> {
        let mut batch = self.under.sample(deflection, palette)?;
        let above = self.above.sample(deflection, palette)?;
        batch.items.extend(above.items);
        Ok(batch)
    }
}

pub(crate) fn with_above(
    under: Arc<dyn SketchOverlaySampler>,
    above: SketchClickStrokes,
) -> Arc<dyn SketchOverlaySampler> {
    Arc::new(StackedStrokes { under, above })
}

fn transient_item(primitive: SketchRenderPrimitive) -> SketchRenderItem {
    SketchRenderItem {
        entity_key: None,
        is_text: false,
        primitive,
    }
}

fn dashed(mut item: SketchRenderItem) -> SketchRenderItem {
    if let SketchRenderPrimitive::Paths2D { line_style, .. } = &mut item.primitive {
        *line_style = SketchLineStyle::Dash;
    }
    item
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
