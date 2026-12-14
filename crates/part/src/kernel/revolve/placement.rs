// SPDX-License-Identifier: GPL-2.0-only
//! Rigid placement of canonical-XY revolutions onto the authored 3D sketch plane.
use super::{RevolveFaceRole, solid::FULL_TURN_EPSILON};
use crate::kernel::{EvaluationEntity as Entity, EvaluationFailure, EvaluationPhase as Phase};
use crate::sketch::SketchPlane;
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::gp::{Axis1, Axis3, Direction3, Point3, Transform3};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform};

pub(super) fn rotate_source(
    source: &Shape,
    edges: &[(u64, Shape)],
    axis: Axis1,
    offset: f64,
) -> Result<(Shape, Vec<(u64, Shape)>), EvaluationFailure> {
    if offset.abs() <= FULL_TURN_EPSILON {
        return Ok((source.clone(), edges.to_vec()));
    }
    let mut transform = Transform3::default();
    transform.set_rotation(axis, offset).map_err(|cause| {
        Phase::Placement.native(Entity::Body, "revolve offset rotation".into(), cause)
    })?;
    let mut moved = transform_shape(source, transform)?;
    let rotated = extract_placed_shape(&mut moved)?;
    let rotated_edges = map_rotated_edges(&mut moved, edges)?;
    Ok((rotated, rotated_edges))
}

fn map_rotated_edges(
    moved: &mut BRepBuilderAPITransform,
    edges: &[(u64, Shape)],
) -> Result<Vec<(u64, Shape)>, EvaluationFailure> {
    edges
        .iter()
        .map(|(id, edge)| {
            let mapped = moved.modified_shape(edge).map_err(|cause| {
                Phase::History.native(
                    Entity::Edge(*id),
                    format!("revolve rotated edge {id}: expected transformed edge"),
                    cause,
                )
            })?;
            Ok((*id, mapped))
        })
        .collect()
}

pub(super) type PlacedSurfaceRevolve = (
    Shape,
    Vec<(RevolveFaceRole, Shape)>,
    Option<Shape>,
    Option<Shape>,
);

pub(super) fn place_solid_revolve(
    plane: SketchPlane,
    shape: Shape,
    faces: Vec<(RevolveFaceRole, Shape)>,
) -> Result<(Shape, Vec<(RevolveFaceRole, Shape)>), EvaluationFailure> {
    let Some(transform) = plane_transform(plane)? else {
        return Ok((shape, faces));
    };
    let mut moved = transform_shape(&shape, transform)?;
    let placed_shape = extract_placed_shape(&mut moved)?;
    let placed_faces = map_revolve_faces(&mut moved, &faces)?;
    Ok((placed_shape, placed_faces))
}

pub(super) fn place_surface_revolve(
    plane: SketchPlane,
    shell: Shape,
    faces: Vec<(RevolveFaceRole, Shape)>,
    start_trim: Option<Shape>,
    end_trim: Option<Shape>,
) -> Result<PlacedSurfaceRevolve, EvaluationFailure> {
    let Some(transform) = plane_transform(plane)? else {
        return Ok((shell, faces, start_trim, end_trim));
    };
    let mut moved = transform_shape(&shell, transform)?;
    let placed_shell = extract_placed_shape(&mut moved)?;
    let placed_faces = map_revolve_faces(&mut moved, &faces)?;
    let placed_start = map_optional_trim(&mut moved, start_trim.as_ref(), "start")?;
    let placed_end = map_optional_trim(&mut moved, end_trim.as_ref(), "end")?;
    Ok((placed_shell, placed_faces, placed_start, placed_end))
}

fn plane_transform(plane: SketchPlane) -> Result<Option<Transform3>, EvaluationFailure> {
    let recipe = plane.recipe();
    let normal = plane.normal();
    if recipe.origin == [0., 0., 0.] && recipe.x_axis == [1., 0., 0.] && normal == [0., 0., 1.] {
        return Ok(None);
    }
    let normal_dir = plane_direction(normal, "normal")?;
    let x_dir = plane_direction(recipe.x_axis, "x_axis")?;
    let origin = Point3::new(recipe.origin[0], recipe.origin[1], recipe.origin[2]);
    let target = Axis3::new(origin, normal_dir, x_dir).map_err(|cause| {
        Phase::Placement.native(
            Entity::Body,
            "revolve plane frame: expected right-handed orthonormal basis".into(),
            cause,
        )
    })?;
    Ok(Some(Transform3::displacement(Axis3::default(), target)))
}

fn plane_direction(axis: [f64; 3], label: &str) -> Result<Direction3, EvaluationFailure> {
    Direction3::new(axis[0], axis[1], axis[2]).map_err(|cause| {
        Phase::Placement.native(
            Entity::Body,
            format!("revolve plane {label} {axis:?}: expected nonzero direction"),
            cause,
        )
    })
}

fn transform_shape(
    shape: &Shape,
    transform: Transform3,
) -> Result<BRepBuilderAPITransform, EvaluationFailure> {
    BRepBuilderAPITransform::with_shape(shape, transform, true, false).map_err(|cause| {
        Phase::Placement.native(
            Entity::Body,
            "revolve placement: expected rigid transform".into(),
            cause,
        )
    })
}

fn extract_placed_shape(moved: &mut BRepBuilderAPITransform) -> Result<Shape, EvaluationFailure> {
    moved
        .shape()
        .map_err(|cause| {
            Phase::Placement.native(
                Entity::Body,
                "revolve placement: expected placed shape".into(),
                cause,
            )
        })
        .cloned()
}

fn map_revolve_faces(
    moved: &mut BRepBuilderAPITransform,
    faces: &[(RevolveFaceRole, Shape)],
) -> Result<Vec<(RevolveFaceRole, Shape)>, EvaluationFailure> {
    faces
        .iter()
        .map(|(role, face)| {
            let mapped = moved.modified_shape(face).map_err(|cause| {
                Phase::History.native(
                    Entity::Body,
                    format!("revolve placement face {role:?}: expected mapped face"),
                    cause,
                )
            })?;
            Ok((*role, mapped))
        })
        .collect()
}

fn map_optional_trim(
    moved: &mut BRepBuilderAPITransform,
    trim: Option<&Shape>,
    label: &str,
) -> Result<Option<Shape>, EvaluationFailure> {
    let Some(shape) = trim else {
        return Ok(None);
    };
    moved.modified_shape(shape).map(Some).map_err(|cause| {
        Phase::History.native(
            Entity::Body,
            format!("surface revolve placement {label} trim: expected mapped trim"),
            cause,
        )
    })
}
