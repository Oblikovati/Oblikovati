// SPDX-License-Identifier: GPL-2.0-only
//! Decompose intersecting planar sketch profiles into individually certified atomic regions.
use super::intersecting_arrange::build_bounded_faces;
use super::intersecting_cells::face_to_single_profile;
use super::profile_decline::certify_planar_regions;
use super::regions::{SketchRegionBoundary, region_boundary};
use super::*;
use super::{curve_pieces::SplitCurves, distinct_curves::distinct_curves};
use crate::feature::sketch_prism::{SketchDirectedCurve, SketchPrismSelection};
use crate::kernel::RegionSelectionError;
use martensite_tkbo::profile_extrusion::{
    DeclineCause, PlanarRegion, PlanarRegionSet, PlanarRegionWorkFailure, Resolution, SketchProfile,
};
use martensite_tkbrep::topods::Face;

/// Either a single non-intersecting certified arrangement or per-cell certified intersecting regions.
pub(crate) enum ResolvedRegionList {
    Standard(Box<PlanarRegionSet>),
    Intersecting(Vec<(SketchRegionBoundary, PlanarRegionSet)>),
}

impl ResolvedRegionList {
    pub(crate) fn build(
        profile: &SketchProfile,
        resolution: Resolution,
    ) -> Result<std::sync::Arc<Self>, EvaluationFailure> {
        super::region_cache::get_or_build(profile, resolution, || {
            Self::build_uncached(profile, resolution)
        })
    }

    fn build_uncached(
        profile: &SketchProfile,
        resolution: Resolution,
    ) -> Result<Self, EvaluationFailure> {
        match super::profile_decline::build_planar_regions_raw(profile, resolution) {
            Ok(regions) => Ok(Self::Standard(Box::new(regions))),
            Err(failure) => Self::recover_or_enrich_failure(profile, resolution, failure),
        }
    }

    fn recover_or_enrich_failure(
        profile: &SketchProfile,
        resolution: Resolution,
        failure: PlanarRegionWorkFailure,
    ) -> Result<Self, EvaluationFailure> {
        use DeclineCause as Cause;
        let arranged = || build_intersecting_regions(profile, resolution).map(Self::Intersecting);
        let declined = |failure| super::profile_decline::enrich_work_failure(profile, failure);
        match failure.decline().cause {
            Cause::SelfIntersecting { .. } | Cause::BranchingProfile { .. } => arranged(),
            // An open chain can cross a closed profile, and then a part of it divides the profile.
            // The certificate has no answer for curves that lie on each other, as in the section of
            // two bodies with a common side (#4405).
            Cause::OpenProfile { .. } | Cause::IncompleteCertification { .. } => {
                arranged().map_err(|_| declined(failure))
            }
            _ => Err(declined(failure)),
        }
    }

    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "an entry point of the kernel tests against the OCCT oracle"
        )
    )]
    pub(crate) fn len(&self) -> usize {
        match self {
            Self::Standard(set) => set.regions().len(),
            Self::Intersecting(items) => items.len(),
        }
    }

    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "an entry point of the kernel tests against the OCCT oracle"
        )
    )]
    pub(crate) fn region(&self, index: usize) -> Option<&PlanarRegion> {
        match self {
            Self::Standard(set) => set.regions().get(index),
            Self::Intersecting(items) => {
                items.get(index).and_then(|(_, set)| set.regions().first())
            }
        }
    }

    pub(crate) fn iter_regions(&self) -> Vec<&PlanarRegion> {
        match self {
            Self::Standard(set) => set.regions().iter().collect(),
            Self::Intersecting(items) => items
                .iter()
                .filter_map(|(_, set)| set.regions().first())
                .collect(),
        }
    }

    pub(crate) fn boundaries(&self) -> Vec<SketchRegionBoundary> {
        match self {
            Self::Standard(set) => set.regions().iter().map(region_boundary).collect(),
            Self::Intersecting(items) => items.iter().map(|(b, _)| b.clone()).collect(),
        }
    }

    pub(crate) fn resolve_by_boundary(
        &self,
        selection: &SketchPrismSelection,
    ) -> Result<(usize, &PlanarRegion), RegionSelectionError> {
        match self {
            Self::Standard(set) => resolve_standard_boundary(set, selection),
            Self::Intersecting(items) => resolve_intersecting_boundary(items, selection),
        }
    }
}

fn resolve_standard_boundary<'a>(
    set: &'a PlanarRegionSet,
    selection: &SketchPrismSelection,
) -> Result<(usize, &'a PlanarRegion), RegionSelectionError> {
    let region = crate::kernel::resolve_region_by_boundary(set, selection)?;
    let index = set
        .regions()
        .iter()
        .position(|item| item.id() == region.id())
        .unwrap_or(0);
    Ok((index, region))
}

fn resolve_intersecting_boundary<'a>(
    items: &'a [(SketchRegionBoundary, PlanarRegionSet)],
    selection: &SketchPrismSelection,
) -> Result<(usize, &'a PlanarRegion), RegionSelectionError> {
    let directed =
        matching_intersecting_regions(items, |b| same_directed_boundary(&b.selection(), selection));
    if let [(index, region)] = directed.as_slice() {
        return Ok((*index, *region));
    }
    let matches = matching_intersecting_regions(items, |b| {
        crate::kernel::equivalent_region_boundary(&b.selection(), selection)
    });
    select_single_match(&matches, selection)
}

fn matching_intersecting_regions(
    items: &[(SketchRegionBoundary, PlanarRegionSet)],
    mut predicate: impl FnMut(&SketchRegionBoundary) -> bool,
) -> Vec<(usize, &PlanarRegion)> {
    items
        .iter()
        .enumerate()
        .filter_map(|(index, (boundary, set))| {
            let region = set.regions().first()?;
            predicate(boundary).then_some((index, region))
        })
        .collect()
}

fn select_single_match<'a>(
    matches: &[(usize, &'a PlanarRegion)],
    selection: &SketchPrismSelection,
) -> Result<(usize, &'a PlanarRegion), RegionSelectionError> {
    match matches {
        [(index, region)] => Ok((*index, *region)),
        [] => Err(RegionSelectionError::Missing {
            selection: selection.clone(),
        }),
        _ => Err(RegionSelectionError::Ambiguous {
            selection: selection.clone(),
            regions: matches.iter().map(|(_, region)| region.id()).collect(),
        }),
    }
}

fn build_intersecting_regions(
    profile: &SketchProfile,
    resolution: Resolution,
) -> Result<Vec<(SketchRegionBoundary, PlanarRegionSet)>, EvaluationFailure> {
    let profile = &*distinct_curves(profile);
    let split = SplitCurves::new(profile)?;
    let faces = build_bounded_faces(&split.edges)?;
    let certify = |face: &Face| certify_one_face(face, profile, &split, resolution);
    let results: Vec<_> = faces.iter().map(certify).collect::<Result<_, _>>()?;
    if results.is_empty() {
        let msg = "intersecting sketch profile: expected at least one certified bounded region";
        return Err(Phase::Profile.refused(Kind::InvalidInput, Entity::Body, msg.into()));
    }
    Ok(results)
}

fn certify_one_face(
    atomic_face: &Face,
    profile: &SketchProfile,
    split: &SplitCurves,
    resolution: Resolution,
) -> Result<(SketchRegionBoundary, PlanarRegionSet), EvaluationFailure> {
    let (boundary, cell) = face_to_single_profile(atomic_face, profile, split, resolution.weld)?;
    let certified = certify_planar_regions(&cell, resolution)
        .map_err(|cause| Phase::Profile.operation(Entity::Body, cause.decline().clone()))?;
    if certified.regions().is_empty() {
        let msg = format!(
            "the cell with the boundary {:?}: expected one region",
            boundary.outer
        );
        return Err(Phase::Profile.refused(Kind::InvalidGeometry, Entity::Body, msg));
    }
    Ok((boundary, certified))
}

fn same_directed_boundary(actual: &SketchPrismSelection, expected: &SketchPrismSelection) -> bool {
    same_cyclic_directed(&actual.outer, &expected.outer)
        && actual.holes.len() == expected.holes.len()
        && actual.holes.iter().all(|hole| {
            expected
                .holes
                .iter()
                .any(|other| same_cyclic_directed(hole, other))
        })
}

fn same_cyclic_directed(actual: &[SketchDirectedCurve], expected: &[SketchDirectedCurve]) -> bool {
    if actual.len() != expected.len() || actual.is_empty() {
        return false;
    }
    (0..actual.len()).any(|offset| {
        actual
            .iter()
            .enumerate()
            .all(|(i, item)| *item == expected[(i + offset) % expected.len()])
    })
}
