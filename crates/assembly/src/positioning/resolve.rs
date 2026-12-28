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
use oblikovati_part::EvaluatedPart;
use oblikovati_sketch::SketchPlane;
use std::cell::OnceCell;

/// One side of a relationship: the geometry in the frame of its body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Anchor {
    /// The session ID of the occurrence; zero is the assembly itself, which never moves.
    pub(crate) body: u64,
    pub(crate) primitive: Primitive,
}

/// The geometry that the relationships of one assembly can name.
pub(crate) struct GeometrySource<'a> {
    pub(crate) doc: &'a AssemblyDocument,
    pub(crate) components: &'a ComponentSnapshotRegistry,
    /// The work features of the assembly itself. All relationships of one solve use the same
    /// evaluation, because it copies and solves each sketch of the assembly (#4428).
    own: OnceCell<Result<EvaluatedPart, String>>,
}

impl<'a> GeometrySource<'a> {
    /// Example: `GeometrySource::new(doc, components).anchor(&row.a)?`.
    pub(crate) const fn new(
        doc: &'a AssemblyDocument,
        components: &'a ComponentSnapshotRegistry,
    ) -> Self {
        let own = OnceCell::new();
        Self {
            doc,
            components,
            own,
        }
    }

    /// Find the geometry of `reference`. An entity that is not there is refused by name, because a
    /// guess would move the component to a wrong position (#4380).
    pub(crate) fn anchor(&self, reference: &ConstraintGeomRef) -> Result<Anchor, DomainError> {
        let (body, entity) = (reference.occurrence, reference.entity.trim());
        let primitive = match origin_primitive(entity) {
            Some(primitive) if body == 0 => primitive,
            Some(primitive) => self.doc.find_occurrence(body).map(|_| primitive)?,
            None if body == 0 => self
                .work_primitive(entity)
                .map_err(|cause| unknown(body, entity, &cause))?,
            None => self.occurrence_primitive(body, entity)?,
        };
        Ok(Anchor { body, primitive })
    }

    fn work_primitive(&self, entity: &str) -> Result<Primitive, String> {
        if let Some((id, plane)) = parse_ucs_plane_entity(entity) {
            return self.doc.ucs_plane(id, plane).map(origin_plane);
        }
        let shape = self.work_features()?.reference_shape(entity);
        shape
            .map(Primitive::from_shape)
            .map_err(|cause| cause.to_string())
    }

    fn work_features(&self) -> Result<&EvaluatedPart, String> {
        let evaluate = || self.doc.evaluate_work_features();
        let own = self
            .own
            .get_or_init(|| evaluate().map_err(|cause| cause.to_string()));
        own.as_ref().map_err(String::clone)
    }

    fn occurrence_primitive(&self, body: u64, entity: &str) -> Result<Primitive, DomainError> {
        let row = self.doc.find_occurrence(body)?;
        let component = row
            .component_reference()
            .and_then(|name| self.components.get(name))
            .ok_or_else(|| unknown(body, entity, "the component has no evaluated geometry"))?;
        component_primitive(component, entity).map_err(|cause| unknown(body, entity, &cause))
    }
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

/// Parses `ucs/<id>/{xy,yz,xz}` into `(id, plane)`.
fn parse_ucs_plane_entity(entity: &str) -> Option<(u64, &str)> {
    let rest = entity.strip_prefix("ucs/")?;
    let (id_str, plane) = rest.split_once('/')?;
    let id = id_str.parse().ok()?;
    matches!(plane, "xy" | "yz" | "xz").then_some((id, plane))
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

#[cfg(test)]
#[path = "resolve_tests.rs"]
mod tests;
