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
    boolean: &["symX", "symY", "symZ"],
    ..NO_ARGS
};

pub(crate) const TORUS_ARGS: ArgTable = ArgTable {
    text: &["plane", "radius", "ring"],
    ..SPHERE_ARGS
};

pub(crate) const CYLINDER_ARGS: ArgTable = ArgTable {
    text: &["plane", "radius", "height"],
    boolean: &["capped", "symmetric", "symX", "symY", "symZ"],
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

    fn sym(&self) -> Result<[bool; 3], DomainError> {
        Ok([
            flag_arg(self.args, "symX", self.kind)?,
            flag_arg(self.args, "symY", self.kind)?,
            flag_arg(self.args, "symZ", self.kind)?,
        ])
    }

    fn feature(&self, name: &str, made: Result<FreeformDefinition, String>) -> AddedFeature {
        let cage = made.map_err(|cause| wire_err(self.kind, cause))?;
        let definition = PartFeatureDefinition::Freeform(Box::new(cage));
        Ok((json_name(self.args, name), definition))
    }
}

fn cylinder_spec(cage: &Cage<'_>) -> Result<FreeformCylinderSpec, DomainError> {
    let d = FreeformCylinderSpec::default();
    let [symmetry_x, symmetry_y, symmetry_z] = cage.sym()?;
    let direction = match flag_arg(cage.args, "symmetric", cage.kind)? {
        true => FreeformCylinderDirection::Symmetric,
        false => FreeformCylinderDirection::OneSide,
    };
    let mut spec = FreeformCylinderSpec {
        plane: cage.plane()?,
        radius_cm: cage.length("radius")?,
        height_cm: cage.length("height")?,
        diameter_faces: cage.faces("facesAround", d.diameter_faces)?,
        height_faces: cage.faces("facesAlong", d.height_faces)?,
        direction,
        capped: flag_arg(cage.args, "capped", cage.kind)?,
        ..d
    };
    (spec.symmetry_x, spec.symmetry_y, spec.symmetry_z) = (symmetry_x, symmetry_y, symmetry_z);
    Ok(spec)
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
    cage.feature("Form", FreeformDefinition::from_cylinder(spec, true))
}

fn sphere_spec(cage: &Cage<'_>) -> Result<FreeformSphereSpec, DomainError> {
    let d = FreeformSphereSpec::default();
    let [symmetry_x, symmetry_y, symmetry_z] = cage.sym()?;
    Ok(FreeformSphereSpec {
        plane: cage.plane()?,
        radius_cm: cage.length("radius")?,
        longitude: cage.faces("facesAround", d.longitude)?,
        latitude: cage.faces("facesAlong", d.latitude)?,
        symmetry_x,
        symmetry_y,
        symmetry_z,
        ..d
    })
}

/// Make a sphere about the origin of the plane.
pub(crate) fn add_sphere(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let cage = Cage {
        doc,
        args,
        kind: KIND_SPHERE,
    };
    let spec = sphere_spec(&cage)?;
    cage.feature("Form", FreeformDefinition::from_sphere(spec, true))
}

fn torus_spec(cage: &Cage<'_>) -> Result<FreeformTorusSpec, DomainError> {
    let d = FreeformTorusSpec::default();
    let [symmetry_x, symmetry_y, symmetry_z] = cage.sym()?;
    Ok(FreeformTorusSpec {
        plane: cage.plane()?,
        radius_cm: cage.length("radius")?,
        ring_cm: cage.length("ring")?,
        radius_faces: cage.faces("facesAround", d.radius_faces)?,
        ring_faces: cage.faces("facesAlong", d.ring_faces)?,
        symmetry_x,
        symmetry_y,
        symmetry_z,
        ..d
    })
}

/// Make a torus about the origin of the plane, around its normal.
pub(crate) fn add_torus(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let cage = Cage {
        doc,
        args,
        kind: KIND_TORUS,
    };
    let spec = torus_spec(&cage)?;
    cage.feature("Form", FreeformDefinition::from_torus(spec, true))
}
