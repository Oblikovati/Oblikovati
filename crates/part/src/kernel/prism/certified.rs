// SPDX-License-Identifier: GPL-2.0-only
//! Released region and extrusion operations, retaining measured tolerance and source lineage.
use super::*;
use crate::feature::sketch_prism::SketchPrismSelection;
use martensite_tkbo::profile_extrusion::{
    ExtrudeOptions, HistoryRole, HistorySource, OperationResult, PlanarRegion, Resolution,
    ResultEntity, SketchProfile, ToleranceCap, extrude,
};
use std::{
    collections::BTreeSet,
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};

/// A validated solid and its measured maximum vertex, edge and face tolerances.
pub struct CertifiedPrismSnapshot {
    pub body: PrismProbeSnapshot,
    pub achieved_tolerance: PrismAchievedTolerance,
    /// Complete lower-dimensional kernel lineage, without native handles.
    pub subentities: PrismSubentityHistory,
    pub(super) subentity_shapes: Vec<martensite_tkbrep::topods::Shape>,
    /// Authored point identities represented by each input profile vertex identity.
    pub vertex_sources: std::collections::BTreeMap<u64, Vec<u64>>,
}
pub use crate::kernel::prism_types::PrismAchievedTolerance;

/// Build a region and prism with the caller's explicit resolution and authored boundary.
/// Example: `retain_certified_profile_prism(&profile, &selection, vector, resolution)?`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "an entry point of the kernel tests against the OCCT oracle"
    )
)]
pub fn retain_certified_profile_prism(
    profile: &SketchProfile,
    selection: &SketchPrismSelection,
    vector: [f64; 3],
    resolution: Resolution,
) -> Result<CertifiedPrismSnapshot, EvaluationFailure> {
    retain_certified_tapered_prism(profile, selection, vector, resolution, None)
}

/// Extrude distinct selected regions of one planar sketch using a shared arrangement.
/// Returns one certified body per supplied boundary, in selection order. Boundary
/// lineage resolves each region and the entire batch must succeed before anything
/// is returned. Example: `retain_certified_profile_prisms(&profile, &selections, vector, resolution)?`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "an entry point of the kernel tests against the OCCT oracle"
    )
)]
pub fn retain_certified_profile_prisms(
    profile: &SketchProfile,
    selections: &[SketchPrismSelection],
    vector: [f64; 3],
    resolution: Resolution,
) -> Result<Vec<CertifiedPrismSnapshot>, EvaluationFailure> {
    retain_certified_tapered_prisms(profile, selections.iter(), vector, resolution, None)
}

pub(crate) fn retain_certified_tapered_prisms<'a>(
    profile: &SketchProfile,
    selections: impl Iterator<Item = &'a SketchPrismSelection>,
    vector: [f64; 3],
    resolution: Resolution,
    taper: Option<PrismTaper>,
) -> Result<Vec<CertifiedPrismSnapshot>, EvaluationFailure> {
    let mut selections = selections.peekable();
    if selections.peek().is_none() {
        let msg = "extrusion profiles: expected at least one selected region".into();
        return Err(Phase::Input.refused(Kind::InvalidInput, Entity::Body, msg));
    }
    let arrangement = CertifiedPrismRegions::new(profile, resolution)?;
    let selected = resolve_distinct_regions(&arrangement, selections)?;
    arrangement.retain_each(&selected, vector, taper)
}

fn resolve_distinct_regions<'a, 'b>(
    arrangement: &'a CertifiedPrismRegions<'_>,
    selections: impl Iterator<Item = &'b SketchPrismSelection>,
) -> Result<Vec<&'a PlanarRegion>, EvaluationFailure> {
    let mut seen = BTreeSet::new();
    selections
        .map(|sel| {
            let (key, region) = arrangement.resolve(sel)?;
            if !seen.insert(key) {
                let msg = format!("region boundary {sel:?}: expected a distinct extrusion profile");
                return Err(Phase::Profile.refused(Kind::InvalidReference, Entity::Body, msg));
            }
            Ok(region)
        })
        .collect()
}

pub(crate) fn retain_certified_tapered_prism(
    profile: &SketchProfile,
    selection: &SketchPrismSelection,
    vector: [f64; 3],
    resolution: Resolution,
    taper: Option<PrismTaper>,
) -> Result<CertifiedPrismSnapshot, EvaluationFailure> {
    let arrangement = CertifiedPrismRegions::new(profile, resolution)?;
    let (_, region) = arrangement.resolve(selection)?;
    arrangement.retain(&arrangement.extruded(region, vector)?, taper)
}

struct CertifiedPrismRegions<'a> {
    profile: &'a SketchProfile,
    regions: std::sync::Arc<crate::kernel::sketch_prism::intersecting::ResolvedRegionList>,
    placement: super::certified_placement::CertifiedPlanePlacement,
    resolution: Resolution,
    maximum: f64,
}

impl<'a> CertifiedPrismRegions<'a> {
    fn new(profile: &'a SketchProfile, resolution: Resolution) -> Result<Self, EvaluationFailure> {
        let ToleranceCap::Refuse(maximum) = resolution.cap else {
            return Err(missing_cap_err(resolution.cap));
        };
        let placement =
            super::certified_placement::CertifiedPlanePlacement::new(&profile.plane, resolution)?;
        let canonical = placement.canonical_profile(profile);
        let region_profile = canonical.as_ref().unwrap_or(profile);
        let regions = crate::kernel::sketch_prism::intersecting::ResolvedRegionList::build(
            region_profile,
            resolution,
        )?;
        Ok(Self {
            profile,
            regions,
            placement,
            resolution,
            maximum,
        })
    }

    fn resolve(
        &self,
        selection: &SketchPrismSelection,
    ) -> Result<(usize, &PlanarRegion), EvaluationFailure> {
        self.regions
            .resolve_by_boundary(selection)
            .map_err(|cause| {
                Phase::Profile.refused(Kind::InvalidReference, Entity::Body, cause.to_string())
            })
    }

    fn retain_each(
        &self,
        regions: &[&PlanarRegion],
        vector: [f64; 3],
        taper: Option<PrismTaper>,
    ) -> Result<Vec<CertifiedPrismSnapshot>, EvaluationFailure> {
        let extruded = in_parallel(regions, |region| self.extruded(region, vector));
        extruded
            .into_iter()
            .map(|result| self.retain(&result?, taper))
            .collect()
    }

    /// The checked body of the kernel, in the canonical plane of the profile.
    fn extruded(
        &self,
        region: &PlanarRegion,
        vector: [f64; 3],
    ) -> Result<OperationResult, EvaluationFailure> {
        let options = ExtrudeOptions {
            resolution: self.resolution,
        };
        extrude(region, self.placement.to_local_vector(vector), &options)
            .map_err(|cause| Phase::Prism.operation(Entity::Body, cause))
    }

    fn retain(
        &self,
        result: &OperationResult,
        taper: Option<PrismTaper>,
    ) -> Result<CertifiedPrismSnapshot, EvaluationFailure> {
        let mut retained = retain_result(result, &self.placement, taper, self.maximum)?;
        retained.vertex_sources = self
            .profile
            .vertices
            .iter()
            .map(|vertex| (vertex.id.0, vec![vertex.id.0]))
            .collect();
        Ok(retained)
    }
}

fn missing_cap_err(cap: ToleranceCap) -> EvaluationFailure {
    let msg = format!("extrusion tolerance cap {cap:?}: expected an explicit refusal limit");
    Phase::Input.refused(Kind::InvalidInput, Entity::Body, msg)
}

/// Do the same work for each item, on all processors. The results have the order of the items.
///
/// The regions of a text do not depend on each other, and the kernel needs up to 0.5 s for one
/// region with splines: 21 letters needed 6.9 s one after the other (#4432).
///
/// Example: `in_parallel(&[1, 2], |it| 2 * it)` gives `[2, 4]`.
pub(crate) fn in_parallel<Item: Sync, Done: Send + Sync>(
    items: &[Item],
    work: impl Fn(&Item) -> Done + Sync,
) -> Vec<Done> {
    let next = AtomicUsize::new(0);
    let slots: Vec<_> = items.iter().map(|_| OnceLock::new()).collect();
    let run = || run_parallel_worker(items, &slots, &next, &work);
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 1..threads.min(items.len()) {
            let _ = std::thread::Builder::new().spawn_scoped(scope, run);
        }
        run();
    });
    slots.into_iter().filter_map(OnceLock::into_inner).collect()
}

fn run_parallel_worker<Item, Done>(
    items: &[Item],
    slots: &[OnceLock<Done>],
    next: &AtomicUsize,
    work: &impl Fn(&Item) -> Done,
) {
    loop {
        let index = next.fetch_add(1, Ordering::Relaxed);
        let Some((item, slot)) = items.get(index).zip(slots.get(index)) else {
            break;
        };
        slot.get_or_init(|| work(item));
    }
}

fn retain_result(
    result: &OperationResult,
    placement: &super::certified_placement::CertifiedPlanePlacement,
    taper: Option<PrismTaper>,
    maximum: f64,
) -> Result<CertifiedPrismSnapshot, EvaluationFailure> {
    require_no_findings(result)?;
    let (lineage, mut subs, sources) = collect_result_inputs(result)?;
    let placed = placement.apply(result.solid(), &lineage, &sources, &mut subs, maximum)?;
    let parts = finalize_retained_prism(
        result,
        (lineage, sources),
        (placed, taper),
        &mut subs,
        maximum,
    )?;
    Ok(assemble_certified_snapshot(parts, subs))
}

type PrismResultInputs = (
    Vec<(PrismFaceRole, martensite_tkbrep::topods::Shape)>,
    PrismSubentityHistory,
    Vec<martensite_tkbrep::topods::Shape>,
);

fn collect_result_inputs(result: &OperationResult) -> Result<PrismResultInputs, EvaluationFailure> {
    let lineage = collect_result_lineage(result)?;
    let subentities = super::provenance::capture(result)?;
    let sources = super::provenance::source_shapes(result, &subentities)?;
    Ok((lineage, subentities, sources))
}

fn assemble_certified_snapshot(
    (body, subentity_shapes, achieved_tolerance): RetainedParts,
    subentities: PrismSubentityHistory,
) -> CertifiedPrismSnapshot {
    CertifiedPrismSnapshot {
        body,
        achieved_tolerance,
        subentities,
        subentity_shapes,
        vertex_sources: Default::default(),
    }
}

fn collect_result_lineage(
    result: &OperationResult,
) -> Result<Vec<(PrismFaceRole, martensite_tkbrep::topods::Shape)>, EvaluationFailure> {
    result
        .faces()
        .iter()
        .enumerate()
        .map(|(i, f)| Ok((face_role(result, i)?, f.clone().into())))
        .collect()
}

fn require_no_findings(result: &OperationResult) -> Result<(), EvaluationFailure> {
    if result.findings().is_empty() {
        return Ok(());
    }
    let msg = format!(
        "extrusion findings {:?}: expected no unreported defects",
        result.findings()
    );
    Err(Phase::Validation.refused(Kind::InvalidResult, Entity::Body, msg))
}

type RetainedParts = (
    PrismProbeSnapshot,
    Vec<martensite_tkbrep::topods::Shape>,
    PrismAchievedTolerance,
);

type LineageAndSources = (
    Vec<(PrismFaceRole, martensite_tkbrep::topods::Shape)>,
    Vec<martensite_tkbrep::topods::Shape>,
);

type LineageAndSourcesRef<'a> = (
    &'a [(PrismFaceRole, martensite_tkbrep::topods::Shape)],
    &'a [martensite_tkbrep::topods::Shape],
);

type PlacedOrTaper = (
    Option<super::certified_placement::PlacedPrism>,
    Option<PrismTaper>,
);

fn finalize_retained_prism(
    result: &OperationResult,
    (lineage, sources): LineageAndSources,
    (placed, taper): PlacedOrTaper,
    subs: &mut PrismSubentityHistory,
    max: f64,
) -> Result<RetainedParts, EvaluationFailure> {
    if let Some(t) = taper {
        return apply_taper_retention(result, (&lineage, &sources), placed.as_ref(), t, subs, max);
    }
    match placed {
        Some(p) => retain_placed_prism(p),
        None => retain_unplaced_prism(result, lineage, sources),
    }
}

fn retain_placed_prism(
    p: super::certified_placement::PlacedPrism,
) -> Result<RetainedParts, EvaluationFailure> {
    let (b, s) = snapshot::capture_certified_prism_with_subentities(p.solid, p.lineage, p.sources)?;
    Ok((b, s, p.achieved))
}

fn retain_unplaced_prism(
    result: &OperationResult,
    lineage: Vec<(PrismFaceRole, martensite_tkbrep::topods::Shape)>,
    sources: Vec<martensite_tkbrep::topods::Shape>,
) -> Result<RetainedParts, EvaluationFailure> {
    let a = result.achieved_tolerance();
    let solid = result.solid().as_ref().clone();
    let (body, shapes) =
        snapshot::capture_certified_prism_with_subentities(solid, lineage, sources)?;
    let achieved = PrismAchievedTolerance {
        vertex: a.vertex,
        edge: a.edge,
        face: a.face,
    };
    Ok((body, shapes, achieved))
}

fn apply_taper_retention(
    result: &OperationResult,
    (lineage, sources): LineageAndSourcesRef<'_>,
    placed: Option<&super::certified_placement::PlacedPrism>,
    taper: PrismTaper,
    subentities: &mut PrismSubentityHistory,
    maximum: f64,
) -> Result<RetainedParts, EvaluationFailure> {
    let (s, l, src) = match placed {
        Some(p) => (&p.solid, p.lineage.as_slice(), p.sources.as_slice()),
        None => (result.solid().as_ref(), lineage, sources),
    };
    let tapered = taper.apply(s, l, src, Some(subentities))?;
    capture_tapered_prism(&tapered, subentities, maximum)
}

fn capture_tapered_prism(
    tapered: &taper::TaperedPrism,
    subentities: &mut PrismSubentityHistory,
    maximum: f64,
) -> Result<RetainedParts, EvaluationFailure> {
    refresh_taper_points(subentities, &tapered.subentities)?;
    let achieved = crate::kernel::checked_shape::measured_tolerances(
        &tapered.shape,
        maximum,
        "extrusion taper",
    )?;
    let (b, sh) = snapshot::capture_prism_with_subentities(
        &tapered.shape,
        &tapered.faces,
        &tapered.subentities,
    )?;
    Ok((b, sh, achieved))
}

fn refresh_taper_points(
    subentities: &mut PrismSubentityHistory,
    shapes: &[martensite_tkbrep::topods::Shape],
) -> Result<(), EvaluationFailure> {
    for (rec, shape) in subentities
        .edges
        .iter_mut()
        .chain(&mut subentities.vertices)
        .zip(shapes)
    {
        rec.point = super::provenance::representative(shape, "taper topology")?;
    }
    Ok(())
}

fn face_role(result: &OperationResult, index: usize) -> Result<PrismFaceRole, EvaluationFailure> {
    let records: Vec<_> = result
        .history()
        .records
        .iter()
        .filter(|record| record.result == ResultEntity::Face(index))
        .copied()
        .collect();
    let record = match records.as_slice() {
        [record] => Some(*record),
        _ => None,
    };
    match record.map(|entry| (entry.source, entry.role)) {
        Some((HistorySource::Region(_), HistoryRole::StartCap)) => Ok(PrismFaceRole::Start),
        Some((HistorySource::Region(_), HistoryRole::EndCap)) => Ok(PrismFaceRole::End),
        Some((HistorySource::Curve(curve), HistoryRole::SideFace)) => Ok(PrismFaceRole::ProfileEdge(curve.0)),
        _ => Err(Phase::History.refused(Kind::IncompleteHistory, Entity::FaceIndex(index),
            format!("extrusion face {index} history {records:?}: expected one cap or source-curve side face"))),
    }
}

#[cfg(test)]
#[path = "certified_tests.rs"]
mod tests;
