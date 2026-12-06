// SPDX-License-Identifier: GPL-2.0-only
//! Certified sketch regions reported with source curve identities rather than native handles.
use super::*;
use martensite_tkbo::profile_extrusion::{PlanarRegion, PlanarRegionSet, ProfileLoop};
use martensite_tkg3d::top_abs::State;
use martensite_tkmath::gp::Point3;
use martensite_tktopalgo::brep_class::BRepClassFaceClassifier;
use crate::{
    feature::work_geometry::WorkGeometryEvaluation, history::ResolvedDocumentSketch,
    sketch::SketchEntityId,
};
#[path = "region_input.rs"]
pub mod input;

/// One directed use of an authored sketch curve in a region boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SketchRegionCurveUse {
    pub curve: SketchEntityId,
    pub reversed: bool,
}
/// One current bounded region; the curve lineage can be stored instead of its transient index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SketchRegionBoundary {
    pub outer: Vec<SketchRegionCurveUse>,
    pub holes: Vec<Vec<SketchRegionCurveUse>>,
}
impl SketchRegionBoundary {
    /// Capture its complete directed lineage. Example: `region.selection()` before storing tool inputs.
    pub fn selection(&self) -> SketchPrismSelection {
        let directed = |boundary: &[SketchRegionCurveUse]| {
            boundary
                .iter()
                .map(|item| SketchDirectedCurve {
                    curve: item.curve,
                    reversed: item.reversed,
                })
                .collect()
        };
        SketchPrismSelection {
            outer: directed(&self.outer),
            holes: self.holes.iter().map(|hole| directed(hole)).collect(),
        }
    }

    /// Convert a line-bounded region to a saved prism selection; example: `region.line_selection(sketch)?`.
    pub fn line_selection(
        &self,
        sketch: &crate::sketch::Sketch2D,
    ) -> Result<SketchPrismSelection, EvaluationFailure> {
        Ok(SketchPrismSelection {
            outer: line_uses(sketch, &self.outer)?,
            holes: self
                .holes
                .iter()
                .map(|hole| line_uses(sketch, hole))
                .collect::<Result<_, _>>()?,
        })
    }
}
fn line_uses(
    sketch: &crate::sketch::Sketch2D,
    curves: &[SketchRegionCurveUse],
) -> Result<Vec<SketchDirectedCurve>, EvaluationFailure> {
    let index = sketch.read_index();
    curves
        .iter()
        .map(|curve| {
            let geometry = index
                .entity(curve.curve)
                .map_err(|cause| Phase::Input.sketch(Entity::SketchEntity(curve.curve.0), cause))?;
            if !matches!(
                geometry,
                crate::sketch::OwnedSketchGeometry::Line(_)
            ) {
                return Err(Phase::Input.refused(
                    Kind::Unsupported,
                    Entity::SketchEntity(curve.curve.0),
                    format!(
                        "region curve {:?}: expected a line for the stored prism recipe",
                        curve.curve
                    ),
                ));
            }
            boundary::require_boundary_line(sketch, curve.curve)?;
            Ok(SketchDirectedCurve {
                curve: curve.curve,
                reversed: curve.reversed,
            })
        })
        .collect()
}
/// Resolve a current converged sketch to all bounded analytic regions.
/// Example: `certified_sketch_regions(&document, sketch_id, resolution)?` before choosing a profile.
pub fn certified_sketch_regions<S: crate::eval_source::PartEvalSource + ?Sized>(
    document: &S,
    sketch_id: DocumentSketchId,
    resolution: crate::kernel::PrismResolution,
) -> Result<Vec<SketchRegionBoundary>, EvaluationFailure> {
    certified_sketch_regions_with_policy(
        document,
        sketch_id,
        crate::kernel::PrismResolutionPolicy::Fixed(resolution),
    )
}
/// Discover profiles with the same per-sketch policy as certified replay.
/// Example: `certified_sketch_regions_with_policy(&document, sketch_id, policy)?`.
pub fn certified_sketch_regions_with_policy<S: crate::eval_source::PartEvalSource + ?Sized>(
    document: &S,
    sketch_id: DocumentSketchId,
    policy: crate::kernel::PrismResolutionPolicy,
) -> Result<Vec<SketchRegionBoundary>, EvaluationFailure> {
    let document = document.to_part_eval_snapshot();
    canonical_region_boundaries(resolve_sketch(&document, sketch_id, None)?, policy)
}

/// Discover profiles on a sketch supported by current named Part geometry.
/// Example: `certified_sketch_regions_with_datums(document, id, policy, datums)?`.
pub fn certified_sketch_regions_with_datums<S: crate::eval_source::PartEvalSource + ?Sized>(
    document: &S,
    sketch_id: DocumentSketchId,
    policy: crate::kernel::PrismResolutionPolicy,
    datums: &WorkGeometryEvaluation,
) -> Result<Vec<SketchRegionBoundary>, EvaluationFailure> {
    let document = document.to_part_eval_snapshot();
    canonical_region_boundaries(resolve_sketch(&document, sketch_id, Some(datums))?, policy)
}

fn canonical_region_boundaries(
    mut sketch: ResolvedDocumentSketch<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
) -> Result<Vec<SketchRegionBoundary>, EvaluationFailure> {
    // Region topology is invariant under rigid 3D plane placement; canonical XY avoids
    // tilted-plane self-join certification declines on full circles (#3918).
    sketch.plane = crate::sketch::SketchPlane::xy();
    Ok(resolved_region_list(sketch, policy)?.map_or_else(Vec::new, |regions| regions.boundaries()))
}

pub(crate) fn region_boundary(region: &PlanarRegion) -> SketchRegionBoundary {
    SketchRegionBoundary {
        outer: boundary(region.outer()),
        holes: region.holes().iter().map(boundary).collect(),
    }
}

/// Pick an unambiguous analytic profile, including its boundary.
/// Example: `pick_sketch_region(sketch, resolution, view_line)?` while selecting a profile.
pub fn pick_sketch_region(
    sketch: ResolvedDocumentSketch<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
    [origin, direction]: [[f64; 3]; 2],
) -> Result<Option<SketchPrismSelection>, EvaluationFailure> {
    pick_region(sketch, policy, [origin, direction], |_, region| {
        region_boundary(region).selection()
    })
}

/// Pick the index used by certified extrusion selection.
/// Example: `pick_sketch_region_index(sketch, policy, view_line)?`.
pub fn pick_sketch_region_index(
    sketch: ResolvedDocumentSketch<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
    line: [[f64; 3]; 2],
) -> Result<Option<usize>, EvaluationFailure> {
    pick_region(sketch, policy, line, |index, _| index)
}

fn pick_region<T>(
    mut sketch: ResolvedDocumentSketch<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
    [origin, direction]: [[f64; 3]; 2],
    project: impl FnMut(usize, &PlanarRegion) -> T,
) -> Result<Option<T>, EvaluationFailure> {
    let failed = |cause| Phase::Profile.refused(Kind::InvalidInput, Entity::Body, cause);
    let Some(point) = crate::kernel::sketch_projection(
        sketch.plane,
        origin,
        direction,
        crate::kernel::SKETCH_PROJECTION_MIN_NORMAL_COSINE,
    )
    .map_err(failed)?
    else {
        return Ok(None);
    };
    let resolution = policy.for_sketch(&sketch)?;
    // Classify in canonical XY so tilted-plane arc/circle sketches avoid kernel self-join declines (#3918, #4212).
    sketch.plane = crate::sketch::SketchPlane::xy();
    let Some(regions) = resolved_region_list(sketch, policy)? else {
        return Ok(None);
    };
    classify_region_list(
        &regions,
        Point3::new(point[0], point[1], 0.0),
        resolution.weld,
        project,
    )
}

pub(super) fn classify_region_list<T>(
    regions: &super::intersecting::ResolvedRegionList,
    point: Point3,
    tolerance: f64,
    mut project: impl FnMut(usize, &PlanarRegion) -> T,
) -> Result<Option<T>, EvaluationFailure> {
    let mut hit = None;
    for (index, region) in regions.iter_regions().into_iter().enumerate() {
        let classifier = BRepClassFaceClassifier::with_face_point3d(
            region.face(),
            &point,
            tolerance,
            false,
            tolerance,
        )
        .map_err(|cause| {
            Phase::Profile.native(Entity::Body, "classify sketch profile".into(), cause)
        })?;
        if matches!(classifier.state(), State::In | State::On) {
            if hit.is_some() {
                return Ok(None);
            }
            hit = Some(project(index, region));
        }
    }
    Ok(hit)
}

/// Area in database square centimetres and hole count of a certified bounded region.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchRegionMeasure {
    pub area: f64,
    pub holes: usize,
}

/// Measure the regions in the order used by certified extrusion selection.
/// Example: `certified_sketch_region_measures(&document, sketch_id, policy)?`.
pub fn certified_sketch_region_measures<S: crate::eval_source::PartEvalSource + ?Sized>(
    document: &S,
    sketch_id: DocumentSketchId,
    policy: crate::kernel::PrismResolutionPolicy,
) -> Result<Vec<SketchRegionMeasure>, EvaluationFailure> {
    let document = document.to_part_eval_snapshot();
    map_regions(
        resolve_sketch(&document, sketch_id, None)?,
        policy,
        |region| SketchRegionMeasure {
            area: region.area().value,
            holes: region.holes().len(),
        },
    )
}

fn resolve_sketch<'a>(
    document: &'a DocumentSnapshot,
    sketch_id: DocumentSketchId,
    datums: Option<&WorkGeometryEvaluation>,
) -> Result<ResolvedDocumentSketch<'a>, EvaluationFailure> {
    if document
        .sketches
        .get(sketch_id)
        .is_ok_and(|sketch| sketch.is_wrapped_cylinder())
    {
        let (sketch, verification) = document
            .require_converged_wrapped_sketch(sketch_id)
            .map_err(|cause| {
                Phase::Input
                    .refused(Kind::InvalidInput, Entity::Body, cause.to_string())
                    .with_sketch_identity(sketch_id)
            })?;
        return Ok(ResolvedDocumentSketch {
            sketch,
            plane: crate::sketch::SketchPlane::xy(),
            verification,
        });
    }
    match datums {
        Some(datums) => document.require_converged_resolved_sketch_with_datums(sketch_id, datums),
        None => document.require_converged_resolved_sketch(sketch_id),
    }
    .map_err(|cause| {
        Phase::Input
            .refused(Kind::InvalidInput, Entity::Body, cause.to_string())
            .with_sketch_identity(sketch_id)
    })
}

fn map_regions<T>(
    mut sketch: ResolvedDocumentSketch<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
    project: impl FnMut(&PlanarRegion) -> T,
) -> Result<Vec<T>, EvaluationFailure> {
    // Region topology and area are invariant under rigid 3D plane placement; canonical XY avoids
    // tilted-plane self-join certification declines on full circles (#3918).
    sketch.plane = crate::sketch::SketchPlane::xy();
    Ok(
        resolved_region_list(sketch, policy)?.map_or_else(Vec::new, |regions| {
            regions.iter_regions().into_iter().map(project).collect()
        }),
    )
}

fn with_prepared_profile<T>(
    sketch: ResolvedDocumentSketch<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
    build: impl FnOnce(
        &martensite_tkbo::profile_extrusion::SketchProfile,
        martensite_tkbo::profile_extrusion::Resolution,
    ) -> Result<T, EvaluationFailure>,
) -> Result<Option<T>, EvaluationFailure> {
    let sketch_id = sketch.sketch.id();
    let policy = policy.validate().map_err(|cause| {
        Phase::Input
            .refused(Kind::InvalidInput, Entity::Body, cause)
            .with_sketch_identity(sketch_id)
    })?;
    let (profile, _) = input::profile(sketch.sketch.geometry(), sketch.plane)
        .map_err(|cause| cause.with_sketch_identity(sketch_id))?;
    if profile.curves.is_empty() {
        return Ok(None);
    }
    let resolution = policy.for_sketch(&sketch)?;
    let regions = build(&profile, resolution.kernel())
        .map_err(|cause| cause.with_sketch_identity(sketch_id))?;
    Ok(Some(regions))
}

pub(crate) fn resolved_region_list(
    sketch: ResolvedDocumentSketch<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
) -> Result<Option<std::sync::Arc<super::intersecting::ResolvedRegionList>>, EvaluationFailure> {
    with_prepared_profile(
        sketch,
        policy,
        super::intersecting::ResolvedRegionList::build,
    )
}

pub(crate) fn resolved_regions(
    sketch: ResolvedDocumentSketch<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
) -> Result<Option<PlanarRegionSet>, EvaluationFailure> {
    with_prepared_profile(
        sketch,
        policy,
        super::profile_decline::build_regions_with_context,
    )
}
fn boundary(loop_: &ProfileLoop) -> Vec<SketchRegionCurveUse> {
    loop_
        .uses
        .iter()
        .map(|use_| SketchRegionCurveUse {
            curve: SketchEntityId(use_.curve.0),
            reversed: use_.reversed,
        })
        .collect()
}

pub(crate) fn matches_region_selection(
    region: &PlanarRegion,
    selection: &crate::feature::sketch_prism::SketchPrismSelection,
) -> bool {
    let boundary = region_boundary(region);
    same_directed_loop(&boundary.outer, &selection.outer)
        && boundary.holes.len() == selection.holes.len()
        && selection.holes.iter().all(|expected| {
            boundary
                .holes
                .iter()
                .any(|current| same_directed_loop(current, expected))
        })
}

fn same_directed_loop(
    current: &[SketchRegionCurveUse],
    saved: &[crate::kernel::sketch_prism::SketchDirectedCurve],
) -> bool {
    current.len() == saved.len()
        && current.first().is_some_and(|first| {
            let Some(start) = saved.iter().position(|item| item.curve == first.curve) else {
                return false;
            };
            current
                .iter()
                .zip(saved.iter().cycle().skip(start))
                .all(|(l, r)| l.curve == r.curve && l.reversed == r.reversed)
        })
}
