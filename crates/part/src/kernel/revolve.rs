// SPDX-License-Identifier: GPL-2.0-only
//! Exact planar-profile revolutions backed by Martensite construction history.
mod placement;
mod solid;
mod solid_build;

fn matches_selection(
    region: &martensite_tkbo::profile_extrusion::PlanarRegion,
    selection: &crate::feature::sketch_prism::SketchPrismSelection,
) -> bool {
    crate::kernel::sketch_prism::regions::matches_region_selection(region, selection)
}
use crate::kernel::{
    EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
    EvaluationPhase as Phase,
};
use crate::sketch::SketchPlane;
use martensite_tkbrep::{topexp, topods::Shape, toptools::IndexedMapOfShape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Axis1, Direction3, Point3};
use martensite_tkprim::brep_prim_api::{BRepPrimAPIMakeRevol, BRepPrimAPIMakeSweep};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
pub use solid::{RevolveCandidate, SurfaceRevolveCandidate, build_revolve, build_surface_revolve};

/// Semantic face provenance derived from the Revolve construction history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevolveFaceRole {
    Start,
    End,
    ProfileEdge(u64),
}

fn model_axis(plane: SketchPlane, endpoints: [[f64; 2]; 2]) -> Result<Axis1, EvaluationFailure> {
    let origin = model_point(plane, endpoints[0])?;
    let end = model_point(plane, endpoints[1])?;
    let direction = Direction3::new(
        end.x() - origin.x(),
        end.y() - origin.y(),
        end.z() - origin.z(),
    )
    .map_err(|cause| {
        Phase::Placement.native(
            Entity::Body,
            format!("revolve axis {endpoints:?}: expected a usable model-space direction"),
            cause,
        )
    })?;
    Ok(Axis1::new(origin, direction))
}

fn model_point(plane: SketchPlane, point: [f64; 2]) -> Result<Point3, EvaluationFailure> {
    let [x, y, z] = plane
        .to_model(point)
        .map_err(|cause| Phase::Placement.sketch(Entity::Body, cause))?;
    Ok(Point3::new(x, y, z))
}

fn require_completed(maker: &BRepPrimAPIMakeRevol, angle: f64) -> Result<(), EvaluationFailure> {
    if maker.is_done() {
        return Ok(());
    }
    Err(Phase::Prism.refused(
        Kind::InvalidGeometry,
        Entity::Body,
        format!(
            "revolve angle {angle:?}: expected a profile that does not cross the rotation axis"
        ),
    ))
}

fn cap_lineage(
    maker: &mut BRepPrimAPIMakeRevol,
) -> Result<Vec<(RevolveFaceRole, Shape)>, EvaluationFailure> {
    Ok(vec![
        (
            RevolveFaceRole::Start,
            cap_face(maker.first_shape(), "revolve start")?,
        ),
        (
            RevolveFaceRole::End,
            cap_face(maker.last_shape(), "revolve end")?,
        ),
    ])
}

fn cap_face(
    result: Result<Shape, martensite_tkernel::standard::Failure>,
    context: &str,
) -> Result<Shape, EvaluationFailure> {
    let shape = result.map_err(|cause| {
        Phase::History.native(
            Entity::Body,
            format!("{context}: expected cap history"),
            cause,
        )
    })?;
    require_face(shape, context)
}

fn require_face(shape: Shape, context: &str) -> Result<Shape, EvaluationFailure> {
    martensite_tkbrep::topods::face(&shape).map_err(|cause| {
        Phase::History.native(
            Entity::Body,
            format!("{context}: expected a native face"),
            cause,
        )
    })?;
    Ok(shape)
}

fn require_face_coverage(
    shape: &Shape,
    lineage: &[(RevolveFaceRole, Shape)],
) -> Result<(), EvaluationFailure> {
    let faces = result_faces(shape)?;
    require_face_count(faces.extent(), lineage.len())?;
    for index in 1..=faces.extent() {
        require_unique_face_role(&faces, index, lineage)?;
    }
    Ok(())
}

fn require_unique_face_role(
    faces: &IndexedMapOfShape,
    index: usize,
    lineage: &[(RevolveFaceRole, Shape)],
) -> Result<(), EvaluationFailure> {
    let face = faces
        .find_key(index)
        .map_err(|cause| Phase::History.native(Entity::Body, String::new(), cause))?;
    let count = lineage
        .iter()
        .filter(|(_, candidate)| candidate.is_same(face))
        .count();
    if count == 1 {
        return Ok(());
    }
    Err(Phase::History.refused(
        Kind::IncompleteHistory,
        Entity::FaceIndex(index),
        format!(
            "revolve face {index} history count={count}: expected exactly one construction role"
        ),
    ))
}

fn result_faces(shape: &Shape) -> Result<IndexedMapOfShape, EvaluationFailure> {
    let mut faces = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, ShapeEnum::Face, &mut faces)
        .map_err(|cause| Phase::History.native(Entity::Body, String::new(), cause))?;
    Ok(faces)
}

fn require_face_count(faces: usize, lineage: usize) -> Result<(), EvaluationFailure> {
    if faces == lineage {
        return Ok(());
    }
    Err(Phase::History.refused(
        Kind::IncompleteHistory,
        Entity::Body,
        format!("revolve faces={faces}, lineage={lineage}: expected complete face coverage"),
    ))
}
