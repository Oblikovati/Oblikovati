// SPDX-License-Identifier: GPL-2.0-only
//! Exact measures of the regions that the features use as profiles, in their order (#4426).
use super::bounding_curves::{BoundingCurves, bounding_curves};
use super::intersecting::ResolvedRegionList;
use super::regions::{resolve_sketch, with_prepared_profile};
use super::*;
use crate::kernel::PrismResolutionPolicy;
use martensite_tkbo::profile_extrusion::PlanarRegion;
use martensite_tkernel::standard::Failure;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::brep_gprop::BRepGProp;
use std::sync::Arc;

/// The measures of one bounded region, in sketch coordinates and centimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchRegionProperties {
    pub area: f64,
    pub perimeter: f64,
    pub centroid: [f64; 2],
    /// The second moments `[ixx, iyy, ixy]` about the centroid.
    pub inertia: [f64; 3],
    pub holes: usize,
}

/// Measure the regions in the order that a feature uses for its profile index. A sketch that has
/// open chains only gives an empty list.
/// Example: `certified_sketch_region_properties(&document, sketch_id, policy)?`.
pub fn certified_sketch_region_properties<S: crate::eval_source::PartEvalSource + ?Sized>(
    document: &S,
    sketch_id: DocumentSketchId,
    policy: PrismResolutionPolicy,
) -> Result<Vec<SketchRegionProperties>, EvaluationFailure> {
    let document = document.to_part_eval_snapshot();
    let mut sketch = resolve_sketch(&document, sketch_id, None)?;
    sketch.plane = crate::sketch::SketchPlane::xy();
    let list = with_prepared_profile(sketch, policy, build_optional_regions)?;
    list.flatten().map_or_else(|| Ok(Vec::new()), measure_all)
}

fn build_optional_regions(
    profile: &martensite_tkbo::profile_extrusion::SketchProfile,
    resolution: martensite_tkbo::profile_extrusion::Resolution,
) -> Result<Option<Arc<ResolvedRegionList>>, EvaluationFailure> {
    match ResolvedRegionList::build(profile, resolution) {
        Ok(list) => Ok(Some(list)),
        Err(failure) => match bounding_curves(profile)? {
            BoundingCurves::Nothing => Ok(None),
            _ => Err(failure),
        },
    }
}

fn measure_all(
    list: Arc<ResolvedRegionList>,
) -> Result<Vec<SketchRegionProperties>, EvaluationFailure> {
    let regions = list.iter_regions().into_iter();
    let measured = regions.map(measure).collect::<Result<_, _>>();
    measured.map_err(|cause| {
        Phase::Profile.native(Entity::Body, "measure a sketch region".into(), cause)
    })
}

fn measure(region: &PlanarRegion) -> Result<SketchRegionProperties, Failure> {
    let face = region.face().as_ref();
    let mut surface = GProps::default();
    BRepGProp::surface_properties(face, &mut surface, false, false)?;
    let mut boundary = GProps::default();
    BRepGProp::linear_properties(face, &mut boundary, false, false)?;
    let center = surface.centre_of_mass();
    let matrix = surface.matrix_of_inertia();
    Ok(SketchRegionProperties {
        area: region.area().value,
        perimeter: boundary.mass(),
        centroid: [center.x(), center.y()],
        inertia: [
            matrix.value(1, 1)?,
            matrix.value(2, 2)?,
            -matrix.value(1, 2)?,
        ],
        holes: region.holes().len(),
    })
}
