// SPDX-License-Identifier: GPL-2.0-only
//! Certified sketch regions reported with source curve identities rather than native handles.
use super::*;
use crate::{history::ResolvedDocumentSketch, sketch::SketchEntityId};
use martensite_tkbo::profile_extrusion::{PlanarRegion, PlanarRegionSet, ProfileLoop};
use martensite_tkg3d::top_abs::State;
use martensite_tkmath::gp::Point3;
use martensite_tktopalgo::brep_class::BRepClassFaceClassifier;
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
    curves
        .iter()
        .map(|curve| line_use(sketch, *curve))
        .collect()
}

fn line_use(
    sketch: &crate::sketch::Sketch2D,
    curve: SketchRegionCurveUse,
) -> Result<SketchDirectedCurve, EvaluationFailure> {
    require_line_entity(sketch, curve.curve)?;
    boundary::require_boundary_line(sketch, curve.curve)?;
    Ok(SketchDirectedCurve {
        curve: curve.curve,
        reversed: curve.reversed,
    })
}

fn require_line_entity(
    sketch: &crate::sketch::Sketch2D,
    id: SketchEntityId,
) -> Result<(), EvaluationFailure> {
    let geometry = sketch
        .read_index()
        .entity(id)
        .map_err(|cause| Phase::Input.sketch(Entity::SketchEntity(id.0), cause))?;
    if !matches!(geometry, crate::sketch::OwnedSketchGeometry::Line(_)) {
        let msg = format!("region curve {id:?}: expected a line for the stored prism recipe");
        return Err(Phase::Input.refused(Kind::Unsupported, Entity::SketchEntity(id.0), msg));
    }
    Ok(())
}
/// Resolve a current converged sketch to all bounded analytic regions.
/// Example: `certified_sketch_regions(&document, sketch_id, resolution)?` before choosing a profile.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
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
    canonical_region_boundaries(sketch_in_own_plane(&document, sketch_id)?, policy)
}

fn canonical_region_boundaries(
    sketch: ResolvedDocumentSketch<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
) -> Result<Vec<SketchRegionBoundary>, EvaluationFailure> {
    // Region topology is invariant under rigid 3D plane placement; the canonical XY plane of the
    // sketch avoids tilted-plane self-join certification declines on full circles (#3918).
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
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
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
    sketch: ResolvedDocumentSketch<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
    [origin, direction]: [[f64; 3]; 2],
    project: impl FnMut(usize, &PlanarRegion) -> T,
) -> Result<Option<T>, EvaluationFailure> {
    let Some(pt) = project_sketch_point(sketch.plane, origin, direction)? else {
        return Ok(None);
    };
    let flat = ResolvedDocumentSketch {
        plane: crate::sketch::SketchPlane::xy(),
        ..sketch
    };
    let Some(regions) = resolved_region_list(flat, policy)? else {
        return Ok(None);
    };
    let tol = policy.for_sketch(&sketch)?.weld;
    classify_region_list(&regions, Point3::new(pt[0], pt[1], 0.0), tol, project)
}

fn project_sketch_point(
    plane: crate::sketch::SketchPlane,
    origin: [f64; 3],
    direction: [f64; 3],
) -> Result<Option<[f64; 2]>, EvaluationFailure> {
    let min_cos = crate::kernel::SKETCH_PROJECTION_MIN_NORMAL_COSINE;
    crate::kernel::sketch_projection(plane, origin, direction, min_cos)
        .map_err(|c| Phase::Profile.refused(Kind::InvalidInput, Entity::Body, c))
}

pub(super) fn classify_region_list<T>(
    regions: &super::intersecting::ResolvedRegionList,
    point: Point3,
    tol: f64,
    mut project: impl FnMut(usize, &PlanarRegion) -> T,
) -> Result<Option<T>, EvaluationFailure> {
    let mut hit = None;
    for (i, region) in regions.iter_regions().into_iter().enumerate() {
        if face_contains_point(region.face(), &point, tol)? {
            if hit.is_some() {
                return Ok(None);
            }
            hit = Some(project(i, region));
        }
    }
    Ok(hit)
}

fn face_contains_point(
    face: &martensite_tkbrep::topods::Face,
    point: &Point3,
    tol: f64,
) -> Result<bool, EvaluationFailure> {
    let cls = BRepClassFaceClassifier::with_face_point3d(face, point, tol, false, tol)
        .map_err(|c| Phase::Profile.native(Entity::Body, "classify sketch profile".into(), c))?;
    Ok(matches!(cls.state(), State::In | State::On))
}

/// The solved curves of a sketch in its own plane. The bounded regions do not depend on the place of
/// the sketch, and only an evaluated part knows the place of a sketch on a face (#4432).
pub(super) fn sketch_in_own_plane(
    document: &DocumentSnapshot,
    sketch_id: DocumentSketchId,
) -> Result<ResolvedDocumentSketch<'_>, EvaluationFailure> {
    let sketch = document.require_converged_sketch_in_own_plane(sketch_id);
    sketch.map_err(|cause| sketch_input_err(sketch_id, cause.to_string()))
}

fn sketch_input_err(sketch_id: DocumentSketchId, cause: String) -> EvaluationFailure {
    Phase::Input
        .refused(Kind::InvalidInput, Entity::Body, cause)
        .with_sketch_identity(sketch_id)
}

pub(super) fn with_prepared_profile<T>(
    sketch: ResolvedDocumentSketch<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
    build: impl FnOnce(
        &martensite_tkbo::profile_extrusion::SketchProfile,
        martensite_tkbo::profile_extrusion::Resolution,
    ) -> Result<T, EvaluationFailure>,
) -> Result<Option<T>, EvaluationFailure> {
    let sketch_id = sketch.sketch.id();
    let Some((profile, res)) = prepare_profile(&sketch, policy)? else {
        return Ok(None);
    };
    build(&profile, res)
        .map(Some)
        .map_err(|c| c.with_sketch_identity(sketch_id))
}

type PreparedProfile = (
    martensite_tkbo::profile_extrusion::SketchProfile,
    martensite_tkbo::profile_extrusion::Resolution,
);

fn prepare_profile(
    sketch: &ResolvedDocumentSketch<'_>,
    policy: crate::kernel::PrismResolutionPolicy,
) -> Result<Option<PreparedProfile>, EvaluationFailure> {
    let sketch_id = sketch.sketch.id();
    let policy = policy
        .validate()
        .map_err(|c| sketch_input_err(sketch_id, c))?;
    let (profile, _) = input::profile(sketch.sketch.geometry(), sketch.plane)
        .map_err(|c| c.with_sketch_identity(sketch_id))?;
    if profile.curves.is_empty() {
        return Ok(None);
    }
    let res = policy.for_sketch(sketch)?;
    Ok(Some((profile, res.kernel())))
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
