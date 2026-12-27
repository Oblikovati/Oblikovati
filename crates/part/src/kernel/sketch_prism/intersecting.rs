// SPDX-License-Identifier: GPL-2.0-only
//! Decompose intersecting planar sketch profiles into individually certified atomic regions.
use super::intersecting_cells::face_to_single_profile;
use super::regions::{SketchRegionBoundary, region_boundary};
use super::*;
use crate::feature::sketch_prism::{SketchDirectedCurve, SketchPrismSelection};
use crate::kernel::RegionSelectionError;
use martensite_tkbo::{
    bop_algo::BuilderFace,
    brep_algo_api::BRepAlgoAPIBuilderAlgo,
    profile_extrusion::{
        ArcSense, DeclineCause, PlanarRegion, PlanarRegionSet, ProfileCurve, ProfileVertexId,
        Resolution, SketchProfile, build_planar_regions,
    },
};
use martensite_tkbrep::{
    topexp,
    topods::{Edge, Face, edge, face},
    toptools::IndexedMapOfShape,
};
use martensite_tkernel::ncollection::List;
use martensite_tkg3d::top_abs::{Orientation, ShapeEnum, State};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::gp::{Axis2, Circle3, Direction3, Ellipse3, Plane3, Point3};
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace},
    brep_gprop::BRepGProp,
    brep_lib,
    brep_top_adaptor::BRepTopAdaptorFClass2d,
};
use std::collections::BTreeMap;

/// tol:native 2D face classification tolerance on the intrinsic sketch plane.
const CLASSIFICATION_TOLERANCE: f64 = 1e-9;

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
        let res = super::profile_decline::build_planar_regions_raw(profile, resolution);
        match res {
            Ok(regions) => Ok(Self::Standard(Box::new(regions))),
            Err(failure)
                if matches!(
                    failure.decline().cause,
                    DeclineCause::SelfIntersecting { .. } | DeclineCause::BranchingProfile { .. }
                ) =>
            {
                Ok(Self::Intersecting(build_intersecting_regions(
                    profile, resolution,
                )?))
            }
            // An open chain can cross a closed profile, and then a part of it divides the profile.
            Err(failure) if matches!(failure.decline().cause, DeclineCause::OpenProfile { .. }) => {
                build_intersecting_regions(profile, resolution)
                    .map(Self::Intersecting)
                    .map_err(|_| super::profile_decline::enrich_work_failure(profile, failure))
            }
            Err(failure) => Err(super::profile_decline::enrich_work_failure(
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
            Self::Standard(set) => {
                let region = crate::kernel::resolve_region_by_boundary(set, selection)?;
                let index = set
                    .regions()
                    .iter()
                    .position(|item| item.id() == region.id())
                    .unwrap_or(0);
                Ok((index, region))
            }
            Self::Intersecting(items) => {
                let directed: Vec<_> = items
                    .iter()
                    .enumerate()
                    .filter_map(|(index, (boundary, set))| {
                        let region = set.regions().first()?;
                        same_directed_boundary(&boundary.selection(), selection)
                            .then_some((index, region))
                    })
                    .collect();
                if let [(index, region)] = directed.as_slice() {
                    return Ok((*index, *region));
                }
                let matches: Vec<_> = items
                    .iter()
                    .enumerate()
                    .filter_map(|(index, (boundary, set))| {
                        let region = set.regions().first()?;
                        crate::kernel::equivalent_region_boundary(&boundary.selection(), selection)
                            .then_some((index, region))
                    })
                    .collect();
                match matches.as_slice() {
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
        }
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
    let split = split_edges(&edges)?;
    let faces = build_bounded_faces(&split)?;
    let mut results = Vec::new();
    for atomic_face in faces {
        let Some((boundary, cell_profile)) =
            face_to_single_profile(&atomic_face, profile, &vertices, resolution.weld)?
        else {
            continue;
        };
        if let Ok(certified) = build_planar_regions(&cell_profile, resolution)
            && !certified.regions().is_empty()
        {
            results.push((boundary, certified));
        }
    }
    if results.is_empty() {
        return Err(Phase::Profile.refused(
            Kind::InvalidInput,
            Entity::Body,
            "intersecting sketch profile: expected at least one certified bounded region".into(),
        ));
    }
    Ok(results)
}

pub(super) fn build_profile_edges(
    curves: &[ProfileCurve],
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Result<Vec<Edge>, EvaluationFailure> {
    let mut edges = Vec::with_capacity(curves.len());
    for curve in curves {
        let edge = match curve {
            ProfileCurve::Line { start, end, .. } => {
                let a = lookup_vertex(vertices, *start)?;
                let b = lookup_vertex(vertices, *end)?;
                BRepBuilderAPIMakeEdge::from_points(pt3(a), pt3(b)).and_then(|make| make.edge())
            }
            ProfileCurve::Circle { center, radius, .. } => {
                let axis = Axis2::new(pt3(*center), z_dir()?);
                axis.and_then(|ax| Circle3::new(ax, *radius))
                    .and_then(BRepBuilderAPIMakeEdge::from_circ)
                    .and_then(|make| make.edge())
            }
            ProfileCurve::Arc {
                start,
                end,
                center,
                sense,
                ..
            } => {
                let a = lookup_vertex(vertices, *start)?;
                let b = lookup_vertex(vertices, *end)?;
                let radius = (a[0] - center[0]).hypot(a[1] - center[1]);
                let axis = Axis2::new(pt3(*center), z_dir()?);
                axis.and_then(|ax| Circle3::new(ax, radius))
                    .and_then(|circ| {
                        let (first, last) = match sense {
                            ArcSense::CounterClockwise => (pt3(a), pt3(b)),
                            ArcSense::Clockwise => (pt3(b), pt3(a)),
                        };
                        BRepBuilderAPIMakeEdge::from_circ_points(circ, first, last)
                            .and_then(|make| make.edge())
                    })
            }
            ProfileCurve::Ellipse {
                center,
                major_axis,
                minor_radius,
                ..
            } => {
                let major = major_axis[0].hypot(major_axis[1]);
                Axis2::with_x_direction(
                    pt3(*center),
                    z_dir()?,
                    Direction3::new(major_axis[0], major_axis[1], 0.).map_err(|cause| {
                        Phase::Profile.native(Entity::Body, "ellipse axis".into(), cause)
                    })?,
                )
                .and_then(|ax| Ellipse3::new(ax, major, *minor_radius))
                .and_then(BRepBuilderAPIMakeEdge::from_elips)
                .and_then(|make| make.edge())
            }
            _ => continue,
        }
        .map_err(|cause| {
            Phase::Profile.native(Entity::Body, "build intersecting edge".into(), cause)
        })?;
        edges.push(edge);
    }
    Ok(edges)
}

/// Split the edges where they meet; the result keeps the history of each source edge.
pub(super) fn fuse_edges(sources: &[Edge]) -> Result<BRepAlgoAPIBuilderAlgo, EvaluationFailure> {
    let mut arguments = List::default();
    for source in sources {
        arguments.append(source.clone().into_shape());
    }
    let mut fuse = BRepAlgoAPIBuilderAlgo::new();
    fuse.set_arguments(&arguments);
    fuse.set_non_destructive(true);
    fuse.build().map_err(|cause| {
        Phase::Profile.native(Entity::Body, "fuse intersecting curves".into(), cause)
    })?;
    Ok(fuse)
}

fn split_edges(sources: &[Edge]) -> Result<IndexedMapOfShape, EvaluationFailure> {
    let fuse = fuse_edges(sources)?;
    let mut split = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(fuse.shape(), ShapeEnum::Edge, &mut split)
        .map_err(|cause| Phase::Profile.native(Entity::Body, "map split edges".into(), cause))?;
    Ok(split)
}

fn build_bounded_faces(split: &IndexedMapOfShape) -> Result<Vec<Face>, EvaluationFailure> {
    let plane = BRepBuilderAPIMakeFace::from_plane(Plane3::default())
        .and_then(|make| make.face())
        .map_err(|cause| Phase::Profile.native(Entity::Body, "make sketch plane".into(), cause))?;
    let mut inputs = List::default();
    for index in 1..=split.extent() {
        let segment =
            edge(split.find_key(index).map_err(|cause| {
                Phase::Profile.native(Entity::Body, "split edge".into(), cause)
            })?)
            .map_err(|cause| {
                Phase::Profile.native(Entity::Body, "cast split edge".into(), cause)
            })?;
        brep_lib::build_pcurve_for_edge_on_plane(&segment, &plane)
            .map_err(|cause| Phase::Profile.native(Entity::Body, "edge pcurve".into(), cause))?;
        inputs.append(segment.oriented(Orientation::Forward));
        inputs.append(segment.oriented(Orientation::Reversed));
    }
    let mut builder = BuilderFace::new();
    builder.set_face(&plane);
    builder.set_shapes(&inputs);
    builder
        .perform()
        .map_err(|cause| Phase::Profile.native(Entity::Body, "build atomic faces".into(), cause))?;
    let mut bounded: Vec<([f64; 3], Face)> = Vec::new();
    for shape in builder.areas().iter() {
        let candidate = face(shape)
            .map_err(|cause| Phase::Profile.native(Entity::Body, "atomic face".into(), cause))?;
        let classifier = BRepTopAdaptorFClass2d::new(&candidate, CLASSIFICATION_TOLERANCE)
            .map_err(|cause| {
                Phase::Profile.native(Entity::Body, "classify infinite".into(), cause)
            })?;
        if classifier
            .perform_infinite_point()
            .map_err(|cause| Phase::Profile.native(Entity::Body, "infinite point".into(), cause))?
            != State::Out
        {
            continue;
        }
        let mut props = GProps::default();
        BRepGProp::surface_properties(candidate.as_ref(), &mut props, false, false)
            .map_err(|cause| Phase::Profile.native(Entity::Body, "face props".into(), cause))?;
        let center = props.centre_of_mass();
        let area = props.mass();
        if area <= crate::tolerances::SINGULARITY_TOL {
            continue;
        }
        bounded.push(([center.x(), center.y(), area], candidate));
    }
    bounded.sort_by(|(a, _), (b, _)| {
        a[0].total_cmp(&b[0])
            .then_with(|| a[1].total_cmp(&b[1]))
            .then_with(|| a[2].total_cmp(&b[2]))
    });
    Ok(bounded.into_iter().map(|(_, face)| face).collect())
}

fn lookup_vertex(
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
    id: ProfileVertexId,
) -> Result<[f64; 2], EvaluationFailure> {
    vertices.get(&id).copied().ok_or_else(|| {
        Phase::Profile.refused(
            Kind::InvalidInput,
            Entity::Body,
            format!("profile vertex {id:?}: expected a defined coordinate"),
        )
    })
}

fn pt3(point: [f64; 2]) -> Point3 {
    Point3::new(point[0], point[1], 0.)
}

fn z_dir() -> Result<Direction3, EvaluationFailure> {
    Direction3::new(0., 0., 1.)
        .map_err(|cause| Phase::Profile.native(Entity::Body, "z direction".into(), cause))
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
