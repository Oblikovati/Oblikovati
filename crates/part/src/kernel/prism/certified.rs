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
        return Err(Phase::Input.refused(
            Kind::InvalidInput,
            Entity::Body,
            "extrusion profiles: expected at least one selected region".into(),
        ));
    }
    let arrangement = CertifiedPrismRegions::new(profile, resolution)?;
    let mut seen = BTreeSet::new();
    let selected = selections
        .map(|selection| {
            let (region_key, region) = arrangement.resolve(selection)?;
            if !seen.insert(region_key) {
                return Err(Phase::Profile.refused(
                    Kind::InvalidReference,
                    Entity::Body,
                    format!("region boundary {selection:?}: expected a distinct extrusion profile"),
                ));
            }
            Ok(region)
        })
        .collect::<Result<Vec<_>, _>>()?;
    arrangement.retain_each(&selected, vector, taper)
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
            return Err(Phase::Input.refused(
                Kind::InvalidInput,
                Entity::Body,
                format!(
                    "extrusion tolerance cap {:?}: expected an explicit refusal limit",
                    resolution.cap
                ),
            ));
        };
        let placement =
            super::certified_placement::CertifiedPlanePlacement::new(&profile.plane, resolution)?;
        // Certify in canonical XY and rigidly place the extruded solid onto the authored plane
        // to avoid tilted-plane self-join certification declines on arcs and circles (#3918, #4212).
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

/// Do the same work for each item, on all processors. The results have the order of the items.
///
/// The regions of a text do not depend on each other, and the kernel needs up to 0.5 s for one
/// region with splines: 21 letters needed 6.9 s one after the other (#4432).
fn in_parallel<Item: Sync, Done: Send + Sync>(
    items: &[Item],
    work: impl Fn(&Item) -> Done + Sync,
) -> Vec<Done> {
    let next = AtomicUsize::new(0);
    let slots: Vec<_> = items.iter().map(|_| OnceLock::new()).collect();
    let run = || {
        while let Some((item, slot)) = {
            let index = next.fetch_add(1, Ordering::Relaxed);
            items.get(index).zip(slots.get(index))
        } {
            slot.get_or_init(|| work(item));
        }
    };
    // A browser has no threads and answers with an error here.
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 1..threads.min(items.len()) {
            // Without one more thread, the others do its part of the work.
            let _started = std::thread::Builder::new().spawn_scoped(scope, run);
        }
        run();
    });
    slots.into_iter().filter_map(OnceLock::into_inner).collect()
}

fn retain_result(
    result: &OperationResult,
    placement: &super::certified_placement::CertifiedPlanePlacement,
    taper: Option<PrismTaper>,
    maximum: f64,
) -> Result<CertifiedPrismSnapshot, EvaluationFailure> {
    if !result.findings().is_empty() {
        return Err(Phase::Validation.refused(
            Kind::InvalidResult,
            Entity::Body,
            format!(
                "extrusion findings {:?}: expected no unreported defects",
                result.findings()
            ),
        ));
    }
    let lineage = result
        .faces()
        .iter()
        .enumerate()
        .map(|(index, face)| Ok((face_role(result, index)?, face.clone().into())))
        .collect::<Result<Vec<_>, EvaluationFailure>>()?;
    let mut subentities = super::provenance::capture(result)?;
    let sources = super::provenance::source_shapes(result, &subentities)?;
    let placed = placement.apply(
        result.solid(),
        &lineage,
        &sources,
        &mut subentities,
        maximum,
    )?;
    let (body, subentity_shapes, achieved_tolerance) = if let Some(taper) = taper {
        let (solid_ref, lineage_ref, sources_ref) = match &placed {
            Some(placed) => (
                &placed.solid,
                placed.lineage.as_slice(),
                placed.sources.as_slice(),
            ),
            None => (
                result.solid().as_ref(),
                lineage.as_slice(),
                sources.as_slice(),
            ),
        };
        let tapered = taper.apply(solid_ref, lineage_ref, sources_ref, Some(&mut subentities))?;
        for (record, shape) in subentities
            .edges
            .iter_mut()
            .chain(&mut subentities.vertices)
            .zip(&tapered.subentities)
        {
            record.point = super::provenance::representative(shape, "taper topology")?;
        }
        let achieved = crate::kernel::checked_shape::measured_tolerances(
            &tapered.shape,
            maximum,
            "extrusion taper",
        )?;
        let (body, subentity_shapes) = snapshot::capture_prism_with_subentities(
            &tapered.shape,
            &tapered.faces,
            &tapered.subentities,
        )?;
        (body, subentity_shapes, achieved)
    } else if let Some(placed) = placed {
        let (body, subentity_shapes) = snapshot::capture_certified_prism_with_subentities(
            placed.solid,
            placed.lineage,
            placed.sources,
        )?;
        (body, subentity_shapes, placed.achieved)
    } else {
        let achieved = result.achieved_tolerance();
        let (body, subentity_shapes) = snapshot::capture_certified_prism_with_subentities(
            result.solid().as_ref().clone(),
            lineage,
            sources,
        )?;
        (
            body,
            subentity_shapes,
            PrismAchievedTolerance {
                vertex: achieved.vertex,
                edge: achieved.edge,
                face: achieved.face,
            },
        )
    };
    Ok(CertifiedPrismSnapshot {
        body,
        achieved_tolerance,
        subentities,
        subentity_shapes,
        vertex_sources: Default::default(),
    })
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
