// SPDX-License-Identifier: GPL-2.0-only
//! From the reference of a relationship to the exact geometry of the component.

use super::{
    pose::Pose,
    primitive::{Form, Primitive},
    vector::cross,
};
use crate::{
    document::AssemblyDocument,
    document_ops::doc_err,
    eval::{ComponentSnapshot, ComponentSnapshotRegistry, EvaluatedAssembly},
};
use oblikovati_api::wire::ConstraintGeomRef;
use oblikovati_foundation::DomainError;
use oblikovati_sketch::SketchPlane;

/// One side of a relationship: the geometry in the frame of its body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Anchor {
    /// The session ID of the occurrence; zero is the assembly itself, which never moves.
    pub(crate) body: u64,
    pub(crate) primitive: Primitive,
}

/// Find the geometry of `reference`. An entity that is not there is refused by name, because a
/// guess would move the component to a wrong position (#4380).
pub(crate) fn resolve(
    doc: &AssemblyDocument,
    components: &ComponentSnapshotRegistry,
    reference: &ConstraintGeomRef,
) -> Result<Anchor, DomainError> {
    let (body, entity) = (reference.occurrence, reference.entity.trim());
    if let Some(primitive) = origin_primitive(entity) {
        if body != 0 {
            let _ = doc.find_occurrence(body)?;
        }
        return Ok(Anchor { body, primitive });
    }
    if body == 0 {
        let shape = doc.work_shape(entity);
        let shape = shape.map_err(|cause| unknown(body, entity, &cause.to_string()))?;
        let primitive = Primitive::from_shape(shape);
        return Ok(Anchor { body, primitive });
    }
    let row = doc.find_occurrence(body)?;
    let component = row
        .component_reference()
        .and_then(|name| components.get(name))
        .ok_or_else(|| unknown(body, entity, "the component has no evaluated geometry"))?;
    let primitive =
        component_primitive(component, entity).map_err(|cause| unknown(body, entity, &cause))?;
    Ok(Anchor { body, primitive })
}

fn unknown(body: u64, entity: &str, cause: &str) -> DomainError {
    let expected = "expected the reference key of a face, an edge, or a vertex, a work feature, or \
                    an origin item such as \"XY Plane\"";
    doc_err(
        "reference",
        format!("entity {entity:?} of occurrence {body}: {expected}; {cause}"),
    )
}

/// The planes, axes, and centre that each document has.
fn origin_primitive(entity: &str) -> Option<Primitive> {
    let axis = |along| Primitive::new(Form::OriginAxis, [0.0; 3], along, 0.0);
    Some(match entity {
        "XY Plane" => origin_plane(SketchPlane::xy()),
        "XZ Plane" => origin_plane(SketchPlane::xz()),
        "YZ Plane" => origin_plane(SketchPlane::yz()),
        "X Axis" => axis([1.0, 0.0, 0.0]),
        "Y Axis" => axis([0.0, 1.0, 0.0]),
        "Z Axis" => axis([0.0, 0.0, 1.0]),
        "Center Point" => Primitive::new(Form::Point, [0.0; 3], [0.0, 0.0, 1.0], 0.0),
        _ => return None,
    })
}

fn origin_plane(plane: SketchPlane) -> Primitive {
    let recipe = plane.recipe();
    let normal = cross(recipe.x_axis, recipe.y_axis);
    Primitive::plane(recipe.origin, normal, recipe.x_axis)
}

fn component_primitive(component: &ComponentSnapshot, entity: &str) -> Result<Primitive, String> {
    match component {
        ComponentSnapshot::Part(part) => part
            .reference_shape(entity)
            .map(Primitive::from_shape)
            .map_err(|cause| cause.to_string()),
        ComponentSnapshot::SubAssembly(inner) => leaf_primitive(inner, entity),
    }
}

/// A subassembly moves as one body. Two placements of the same part have the same key, thus the
/// key alone does not name one of them.
fn leaf_primitive(inner: &EvaluatedAssembly, entity: &str) -> Result<Primitive, String> {
    let found: Vec<Primitive> = inner
        .occurrences()
        .iter()
        .filter_map(|leaf| {
            let shape = leaf.part.reference_shape(entity).ok()?;
            let pose: &Pose = &leaf.world_transform;
            Some(Primitive::from_shape(shape).placed(pose))
        })
        .collect();
    match found.as_slice() {
        [one] => Ok(*one),
        [] => Err("no part of the subassembly has it".into()),
        many => Err(format!("{} parts of the subassembly have it", many.len())),
    }
}
