// SPDX-License-Identifier: GPL-2.0-only
//! Decompose intersecting planar sketch profiles into individually certified atomic regions.
use super::intersecting_arrange::{build_bounded_faces, split_edges};
pub(super) use super::intersecting_arrange::{build_profile_edges, fuse_edges};
use super::intersecting_cells::face_to_single_profile;
use super::regions::{SketchRegionBoundary, region_boundary};
use super::*;
use crate::feature::sketch_prism::{SketchDirectedCurve, SketchPrismSelection};
use crate::kernel::RegionSelectionError;
use martensite_tkbo::profile_extrusion::{
    DeclineCause, PlanarRegion, PlanarRegionSet, PlanarRegionWorkFailure, ProfileVertexId,
    Resolution, SketchProfile, build_planar_regions,
};
use martensite_tkbrep::topods::Face;
use std::collections::BTreeMap;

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
        match failure.decline().cause {
            DeclineCause::SelfIntersecting { .. } | DeclineCause::BranchingProfile { .. } => {
                build_intersecting_regions(profile, resolution).map(Self::Intersecting)
            }
            // An open chain can cross a closed profile, and then a part of it divides the profile.
            DeclineCause::OpenProfile { .. } => build_intersecting_regions(profile, resolution)
                .map(Self::Intersecting)
                .map_err(|_| super::profile_decline::enrich_work_failure(profile, failure)),
            _ => Err(super::profile_decline::enrich_work_failure(
                profile, failure,
            )),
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
    let vertices: BTreeMap<ProfileVertexId, [f64; 2]> = profile
        .vertices
        .iter()
        .map(|vertex| (vertex.id, vertex.point))
        .collect();
    let edges = build_profile_edges(&profile.curves, &vertices)?;
    let faces = build_bounded_faces(&split_edges(&edges)?)?;
    let results = certify_atomic_faces(faces, profile, &vertices, resolution)?;
    if results.is_empty() {
        let msg = "intersecting sketch profile: expected at least one certified bounded region";
        return Err(Phase::Profile.refused(Kind::InvalidInput, Entity::Body, msg.into()));
    }
    Ok(results)
}

fn certify_atomic_faces(
    faces: Vec<Face>,
    profile: &SketchProfile,
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
    resolution: Resolution,
) -> Result<Vec<(SketchRegionBoundary, PlanarRegionSet)>, EvaluationFailure> {
    let mut results = Vec::new();
    for atomic_face in faces {
        if let Some(item) = certify_one_face(&atomic_face, profile, vertices, resolution)? {
            results.push(item);
        }
    }
    Ok(results)
}

fn certify_one_face(
    atomic_face: &Face,
    profile: &SketchProfile,
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
    resolution: Resolution,
) -> Result<Option<(SketchRegionBoundary, PlanarRegionSet)>, EvaluationFailure> {
    let Some((boundary, cell_profile)) =
        face_to_single_profile(atomic_face, profile, vertices, resolution.weld)?
    else {
        return Ok(None);
    };
    let Ok(certified) = build_planar_regions(&cell_profile, resolution) else {
        return Ok(None);
    };
    Ok((!certified.regions().is_empty()).then_some((boundary, certified)))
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
