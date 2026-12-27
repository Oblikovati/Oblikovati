// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of the round freeform cages.
use super::{KIND_CYLINDER, KIND_SPHERE, KIND_TORUS};
use crate::{
    feature::{
        freeform::{
            FreeformCylinderDirection, FreeformCylinderSpec, FreeformDefinition,
            FreeformSphereSpec, FreeformTorusSpec,
        },
        work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        datum_refs::plane_link,
        feature_args::{flag_arg, optional_index_arg, positive_length},
        spec::prelude::*,
    },
};

pub(crate) const SPHERE_ARGS: ArgTable = ArgTable {
    integer: &["facesAround", "facesAlong"],
    text: &["plane", "radius"],
    ..NO_ARGS
};

pub(crate) const TORUS_ARGS: ArgTable = ArgTable {
    text: &["plane", "radius", "ring"],
    ..SPHERE_ARGS
};

pub(crate) const CYLINDER_ARGS: ArgTable = ArgTable {
    text: &["plane", "radius", "height"],
    boolean: &["capped", "symmetric"],
    ..SPHERE_ARGS
};

/// The arguments of one cage, and the name of its kind for an error.
struct Cage<'a> {
    doc: &'a PartDocument,
    args: &'a Value,
    kind: &'static str,
}

impl Cage<'_> {
    fn plane(&self) -> Result<WorkPlaneReference, DomainError> {
        match self.args.get("plane").and_then(Value::as_str) {
            Some(plane) => plane_link(plane),
            None => Ok(WorkPlaneReference::Origin(WorkPlaneOrigin::XY)),
        }
    }

    fn length(&self, key: &str) -> Result<f64, DomainError> {
        let length = positive_length(self.doc, self.args, key, self.kind)?;
        let length = length.resolve(self.doc.parameters());
        length.map_err(|cause| wire_err(format!("{} {key}", self.kind), cause))
    }

    fn faces(&self, key: &str, default: u32) -> Result<u32, DomainError> {
        let Some(count) = optional_index_arg(self.args, key)? else {
            return Ok(default);
        };
        let subject = format!("{} {key} {count}", self.kind);
        u32::try_from(count).map_err(|cause| wire_err(subject, cause))
    }

    fn feature(&self, name: &str, made: Result<FreeformDefinition, String>) -> AddedFeature {
        let cage = made.map_err(|cause| wire_err(self.kind, cause))?;
        let definition = PartFeatureDefinition::Freeform(Box::new(cage));
        Ok((json_name(self.args, name), definition))
    }
}

fn cylinder_spec(cage: &Cage<'_>) -> Result<FreeformCylinderSpec, DomainError> {
    let default = FreeformCylinderSpec::default();
    let direction = match flag_arg(cage.args, "symmetric", cage.kind)? {
        true => FreeformCylinderDirection::Symmetric,
        false => FreeformCylinderDirection::OneSide,
    };
    Ok(FreeformCylinderSpec {
        plane: cage.plane()?,
        radius_cm: cage.length("radius")?,
        height_cm: cage.length("height")?,
        diameter_faces: cage.faces("facesAround", default.diameter_faces)?,
        height_faces: cage.faces("facesAlong", default.height_faces)?,
        direction,
        capped: flag_arg(cage.args, "capped", cage.kind)?,
        ..default
    })
}

/// Make a cylinder about the origin of the plane, along its normal.
pub(crate) fn add_cylinder(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let cage = Cage {
        doc,
        args,
        kind: KIND_CYLINDER,
    };
    let spec = cylinder_spec(&cage)?;
    cage.feature(
        "FreeformCylinder",
        FreeformDefinition::from_cylinder(spec, true),
    )
}

/// Make a sphere about the origin of the plane.
pub(crate) fn add_sphere(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_SPHERE;
    let cage = Cage { doc, args, kind };
    let default = FreeformSphereSpec::default();
    let spec = FreeformSphereSpec {
        plane: cage.plane()?,
        radius_cm: cage.length("radius")?,
        longitude: cage.faces("facesAround", default.longitude)?,
        latitude: cage.faces("facesAlong", default.latitude)?,
        ..default
    };
    cage.feature(
        "FreeformSphere",
        FreeformDefinition::from_sphere(spec, true),
    )
}

/// Make a torus about the origin of the plane, around its normal.
pub(crate) fn add_torus(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_TORUS;
    let cage = Cage { doc, args, kind };
    let default = FreeformTorusSpec::default();
    let spec = FreeformTorusSpec {
        plane: cage.plane()?,
        radius_cm: cage.length("radius")?,
        ring_cm: cage.length("ring")?,
        radius_faces: cage.faces("facesAround", default.radius_faces)?,
        ring_faces: cage.faces("facesAlong", default.ring_faces)?,
        ..default
    };
    cage.feature("FreeformTorus", FreeformDefinition::from_torus(spec, true))
}
