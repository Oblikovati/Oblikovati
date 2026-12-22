// SPDX-License-Identifier: GPL-2.0-only
//! Pure transient sketch preview tessellation (#4308).

use super::entity_style::{api_color, curve_role_line_style, sketch_text_color};
use super::types::{
    SketchPointStyle, SketchRenderPlane, SketchRenderPrimitive, ViewportSketchPreview,
};
use crate::kernel::planar_curve::sketch::{
    PlacementPreviewMember, SketchDisplayPrimitive, SketchSamplingOptionsV1,
    sample_placement_preview_with_policy, sample_sketch_preview_members, sample_sketch_text,
};
use crate::sketch::SketchPlane;
use oblikovati_api::types::{Rgba, SketchTextStyle};

/// Sample a transient authoring preview into pure 2D viewport primitives.
///
/// Example: `let strokes = sample_preview_primitives(&preview, 0.01, &palette.preview)?;`
pub fn sample_preview_primitives(
    source: &ViewportSketchPreview,
    deflection: f64,
    color: &Rgba,
) -> Result<Vec<SketchRenderPrimitive>, String> {
    let options = SketchSamplingOptionsV1 {
        working_scale: 1.,
        deflection,
        maximum_curve_points: 4096,
    };
    let sampled = match source {
        ViewportSketchPreview::Recipe {
            recipe,
            solve_options,
            ..
        } => sample_placement_preview_with_policy(recipe, options, *solve_options)?,
        ViewportSketchPreview::Resolved {
            geometry, members, ..
        } => sample_sketch_preview_members(geometry, members, options)?,
        ViewportSketchPreview::Text {
            plane,
            anchor,
            style,
            working_scale,
            ..
        } => {
            return text_preview(
                *plane,
                *anchor,
                style,
                SketchSamplingOptionsV1 {
                    working_scale: *working_scale,
                    ..options
                },
                color,
            );
        }
    };
    Ok(sampled
        .iter()
        .map(|member| build_member(source.plane().into(), member, color))
        .collect())
}

fn build_member(
    plane: SketchRenderPlane,
    member: &PlacementPreviewMember,
    color: &Rgba,
) -> SketchRenderPrimitive {
    let line_style = curve_role_line_style(member.construction, member.centerline);
    match &member.primitive {
        SketchDisplayPrimitive::Point(point) => SketchRenderPrimitive::Point2D {
            plane,
            position: *point,
            style: if member.center_point {
                SketchPointStyle::Cross
            } else {
                SketchPointStyle::Dot
            },
            color: color.clone(),
            transient: true,
        },
        SketchDisplayPrimitive::Curve(points) => SketchRenderPrimitive::Paths2D {
            plane,
            paths: vec![points.clone()],
            color: color.clone(),
            line_style,
            width: 1.0,
            transient: true,
        },
        SketchDisplayPrimitive::GlyphEdges(edges) => SketchRenderPrimitive::Paths2D {
            plane,
            paths: edges.clone(),
            color: color.clone(),
            line_style,
            width: 1.0,
            transient: true,
        },
    }
}

fn text_preview(
    plane: SketchPlane,
    anchor: [f64; 2],
    style: &SketchTextStyle,
    options: SketchSamplingOptionsV1,
    color: &Rgba,
) -> Result<Vec<SketchRenderPrimitive>, String> {
    let edges = sample_sketch_text(style, anchor, options)?;
    if edges.is_empty() {
        return Ok(Vec::new());
    }
    let line_style = curve_role_line_style(false, false);
    let override_color = sketch_text_color(style)?.map(api_color);
    Ok(vec![SketchRenderPrimitive::Paths2D {
        plane: plane.into(),
        paths: edges,
        color: override_color.unwrap_or_else(|| color.clone()),
        line_style,
        width: 1.0,
        transient: true,
    }])
}
