// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space shaded display triangles for shaded drawing view styles.
use crate::{
    model::DrawingBaseViewDefinition,
    tolerances::SHADE_FACING_EPS,
    view_frame::{SheetPlacement, ViewFrame, cross, dot, normalize, sub},
};
use oblikovati_assembly::EvaluatedAssembly;
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;

/// One projected shaded triangle in sheet millimetres with a normalized lambert shade.
#[derive(Clone, Debug, PartialEq)]
pub struct ShadedDrawingTriangle {
    pub points: [[f64; 2]; 3],
    pub shade: f32,
}

/// Project display triangles of an immutable [`EvaluatedPart`] into sheet millimetres.
pub fn sample_shaded_triangles(
    view: &DrawingBaseViewDefinition,
    part: &EvaluatedPart,
) -> Result<Vec<ShadedDrawingTriangle>, DomainError> {
    let raw = collect_evaluated_part_triangles(part)?;
    sample_shaded_triangles_from_meshes(view, &raw).map_err(shaded_err)
}

/// Project display triangles of an immutable [`EvaluatedAssembly`] into sheet millimetres.
pub fn sample_shaded_triangles_assembly(
    view: &DrawingBaseViewDefinition,
    assembly: &EvaluatedAssembly,
) -> Result<Vec<ShadedDrawingTriangle>, DomainError> {
    let raw = assembly.world_display_triangles(crate::DISPLAY_MESH)?;
    sample_shaded_triangles_from_meshes(view, &raw).map_err(shaded_err)
}

/// Pure 3D-to-sheet shaded triangle projection from pre-tessellated triangles.
pub fn sample_shaded_triangles_from_meshes(
    view: &DrawingBaseViewDefinition,
    raw_triangles: &[[[f64; 3]; 3]],
) -> Result<Vec<ShadedDrawingTriangle>, String> {
    if raw_triangles.is_empty() {
        return Ok(Vec::new());
    }
    let origin = bounds_center(raw_triangles);
    let frame = ViewFrame::of_view(view)?;
    let sheet = SheetPlacement::of_view(view);
    Ok(place_facets(raw_triangles, origin, &frame, &sheet))
}

/// The facets that the viewer sees, the farthest first. `origin` is the model point at the centre
/// of the view.
pub(crate) fn place_facets(
    triangles: &[[[f64; 3]; 3]],
    origin: [f64; 3],
    frame: &ViewFrame,
    sheet: &SheetPlacement,
) -> Vec<ShadedDrawingTriangle> {
    let place = |facet: &[[f64; 3]; 3]| project_shaded_triangle(*facet, origin, frame, sheet);
    let mut facets: Vec<_> = triangles.iter().filter_map(place).collect();
    facets.sort_by(|a, b| a.0.total_cmp(&b.0));
    facets.into_iter().map(|(_, facet)| facet).collect()
}

pub(crate) fn collect_evaluated_part_triangles(
    part: &EvaluatedPart,
) -> Result<Vec<[[f64; 3]; 3]>, DomainError> {
    let mut tris = Vec::new();
    for body in part.live_body_slots() {
        for face in part.tessellate_body(body, crate::DISPLAY_MESH)? {
            tris.extend(face.triangles);
        }
    }
    Ok(tris)
}

fn bounds_center(raw_triangles: &[[[f64; 3]; 3]]) -> [f64; 3] {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for p in raw_triangles.iter().flatten() {
        for axis in 0..3 {
            min[axis] = min[axis].min(p[axis]);
            max[axis] = max[axis].max(p[axis]);
        }
    }
    std::array::from_fn(|axis| 0.5 * (min[axis] + max[axis]))
}

fn project_shaded_triangle(
    tri: [[f64; 3]; 3],
    origin: [f64; 3],
    frame: &ViewFrame,
    sheet: &SheetPlacement,
) -> Option<(f64, ShadedDrawingTriangle)> {
    let normal = normalize(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0])));
    if dot(normal, frame.toward_viewer) < -SHADE_FACING_EPS {
        return None;
    }
    let seen = tri.map(|vertex| frame.coordinates(sub(vertex, origin)));
    let depth = seen.iter().map(|[_, _, height]| height).sum::<f64>() / 3.0;
    let points = seen.map(|[x, y, _]| sheet.place([x, y]));
    let shade = shade_of(normal, frame);
    Some((depth, ShadedDrawingTriangle { points, shade }))
}

/// The light comes from the upper left, in front of the sheet.
fn shade_of(normal: [f64; 3], frame: &ViewFrame) -> f32 {
    let (right, up, toward) = (frame.right, frame.up, frame.toward_viewer);
    let light = std::array::from_fn(|k| 0.8 * toward[k] - 0.3 * right[k] + 0.4 * up[k]);
    (0.45 + 0.45 * dot(normal, normalize(light)).abs()) as f32
}

fn shaded_err(detail: String) -> DomainError {
    DomainError::Validation {
        subject: "drawing.shaded".into(),
        expected: detail,
    }
}
