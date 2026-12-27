// SPDX-License-Identifier: GPL-2.0-only
//! The border of one certified profile region as display segments (#4308).
use super::{Entity, Kind, Phase, regions::resolved_region_list};
use crate::{
    history::ResolvedDocumentSketch,
    kernel::{EvaluationFailure, PrismResolutionPolicy, prism::named::edge_segments},
    sketch::SketchPlane,
};
use martensite_tkbrep::{topexp, topods::Shape, toptools::IndexedMapOfShape};
use martensite_tkg3d::top_abs::ShapeEnum;

/// Sample the outer and the inner borders of the profile that has `index` in the order of the
/// certified extrusion selection. Intersecting curves give only the part that is on the border.
pub(crate) fn sketch_region_outline(
    mut sketch: ResolvedDocumentSketch<'_>,
    policy: PrismResolutionPolicy,
    index: usize,
    deflection: f64,
) -> Result<Vec<[[f64; 3]; 2]>, EvaluationFailure> {
    let plane = sketch.plane;
    sketch.plane = SketchPlane::xy();
    let list = resolved_region_list(sketch, policy)?;
    let regions = list.as_ref().map(|l| l.iter_regions()).unwrap_or_default();
    let region = regions.get(index).ok_or_else(|| {
        profile_err(format!(
            "profile {index}: expected one of {} profiles",
            regions.len()
        ))
    })?;
    let flat = border_segments(region.face().as_ref(), deflection).map_err(profile_err)?;
    place_outline_segments(flat, plane)
}

fn place_outline_segments(
    flat: Vec<[[f64; 3]; 2]>,
    plane: SketchPlane,
) -> Result<Vec<[[f64; 3]; 2]>, EvaluationFailure> {
    let place = |[x, y, _]: [f64; 3]| {
        plane
            .to_model([x, y])
            .map_err(|e| profile_err(e.to_string()))
    };
    flat.into_iter()
        .map(|[a, b]| Ok([place(a)?, place(b)?]))
        .collect()
}

fn profile_err(cause: String) -> EvaluationFailure {
    Phase::Profile.refused(Kind::InvalidInput, Entity::Body, cause)
}

/// The number of closed profiles that an extrusion of this sketch can use.
pub(crate) fn sketch_region_count(
    mut sketch: ResolvedDocumentSketch<'_>,
    policy: PrismResolutionPolicy,
) -> Result<usize, EvaluationFailure> {
    sketch.plane = SketchPlane::xy();
    let list = resolved_region_list(sketch, policy)?;
    Ok(list.map_or(0, |list| list.iter_regions().len()))
}

fn border_segments(face: &Shape, deflection: f64) -> Result<Vec<[[f64; 3]; 2]>, String> {
    let mut edges = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(face, ShapeEnum::Edge, &mut edges).map_err(|e| e.to_string())?;
    let mut segments = Vec::new();
    for index in 1..=edges.extent() {
        let edge = edges.find_key(index).map_err(|cause| cause.to_string())?;
        segments.extend(edge_segments(edge, deflection)?);
    }
    Ok(segments)
}
