// SPDX-License-Identifier: GPL-2.0-only
//! Typed Part Freeform creation and editing through the certified part replay owner (#3918).
use oblikovati_api::Error;
use oblikovati_model::{
    feature::{
        FeatureId,
        freeform::{
            FreeformBoxSpec, FreeformCylinderSpec, FreeformDefinition, FreeformPlaneSpec,
            FreeformPrimitive, FreeformQuadballSpec, FreeformSphereSpec, FreeformThickenOp,
            FreeformTorusSpec,
        },
    },
    history::{DocumentSnapshot, RecipeReservations},
};

/// A validated Freeform feature recipe shared by creation and commit.
#[derive(Clone)]
pub struct PreparedFreeform {
    name: String,
    definition: FreeformDefinition,
}

impl PreparedFreeform {
    /// Inspect the generated feature name (`Form1`, `Form2`, ...).
    ///
    /// # Example
    /// ```no_run
    /// fn f(p: &oblikovati_automation::PreparedFreeform) { let _ = p.name(); }
    /// ```
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Inspect the validated Freeform definition.
    ///
    /// # Example
    /// ```no_run
    /// fn f(p: &oblikovati_automation::PreparedFreeform) { let _ = p.definition(); }
    /// ```
    pub fn definition(&self) -> &FreeformDefinition {
        &self.definition
    }

    /// Add the prepared Freeform feature to a private candidate or transaction.
    ///
    /// # Example
    /// ```no_run
    /// fn f(p: oblikovati_automation::PreparedFreeform, s: &mut oblikovati_model::history::DocumentSnapshot, ids: &mut oblikovati_model::history::RecipeReservations<'_>) { let _ = p.create(s, ids); }
    /// ```
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_freeform(&self.name, self.definition, ids)
            .map_err(|cause| Error(cause.to_string()))
    }
}

/// Prepare a new Freeform feature (`Form1`, `Form2`, ...) containing an initial Box primitive.
///
/// # Example
/// ```no_run
/// fn f(s: &oblikovati_model::history::DocumentSnapshot, spec: oblikovati_model::feature::freeform::FreeformBoxSpec) { let _ = oblikovati_automation::prepare_freeform_box(s, spec, false); }
/// ```
pub fn prepare_freeform_box(
    snapshot: &DocumentSnapshot,
    spec: FreeformBoxSpec,
    finished: bool,
) -> Result<PreparedFreeform, Error> {
    let definition = FreeformDefinition::from_box(spec, finished).map_err(Error)?;
    Ok(PreparedFreeform {
        name: crate::fillet::next_name(snapshot, "Form")?,
        definition,
    })
}

/// Prepare a new Freeform feature (`Form1`, `Form2`, ...) containing an initial Sphere primitive.
///
/// # Example
/// ```no_run
/// fn f(s: &oblikovati_model::history::DocumentSnapshot, spec: oblikovati_model::feature::freeform::FreeformSphereSpec) { let _ = oblikovati_automation::prepare_freeform_sphere(s, spec, false); }
/// ```
pub fn prepare_freeform_sphere(
    snapshot: &DocumentSnapshot,
    spec: FreeformSphereSpec,
    finished: bool,
) -> Result<PreparedFreeform, Error> {
    let definition = FreeformDefinition::from_sphere(spec, finished).map_err(Error)?;
    Ok(PreparedFreeform {
        name: crate::fillet::next_name(snapshot, "Form")?,
        definition,
    })
}

/// Prepare a new Freeform feature (`Form1`, `Form2`, ...) containing an initial Cylinder primitive.
///
/// # Example
/// ```no_run
/// fn f(s: &oblikovati_model::history::DocumentSnapshot, spec: oblikovati_model::feature::freeform::FreeformCylinderSpec) { let _ = oblikovati_automation::prepare_freeform_cylinder(s, spec, false); }
/// ```
pub fn prepare_freeform_cylinder(
    snapshot: &DocumentSnapshot,
    spec: FreeformCylinderSpec,
    finished: bool,
) -> Result<PreparedFreeform, Error> {
    let definition = FreeformDefinition::from_cylinder(spec, finished).map_err(Error)?;
    Ok(PreparedFreeform {
        name: crate::fillet::next_name(snapshot, "Form")?,
        definition,
    })
}

/// Prepare a new Freeform feature (`Form1`, `Form2`, ...) containing an initial Torus primitive.
///
/// # Example
/// ```no_run
/// fn f(s: &oblikovati_model::history::DocumentSnapshot, spec: oblikovati_model::feature::freeform::FreeformTorusSpec) { let _ = oblikovati_automation::prepare_freeform_torus(s, spec, false); }
/// ```
pub fn prepare_freeform_torus(
    snapshot: &DocumentSnapshot,
    spec: FreeformTorusSpec,
    finished: bool,
) -> Result<PreparedFreeform, Error> {
    let definition = FreeformDefinition::from_torus(spec, finished).map_err(Error)?;
    Ok(PreparedFreeform {
        name: crate::fillet::next_name(snapshot, "Form")?,
        definition,
    })
}

/// Prepare a new Freeform feature (`Form1`, `Form2`, ...) containing an initial Plane primitive.
///
/// # Example
/// ```no_run
/// fn f(s: &oblikovati_model::history::DocumentSnapshot, spec: oblikovati_model::feature::freeform::FreeformPlaneSpec) { let _ = oblikovati_automation::prepare_freeform_plane(s, spec, false); }
/// ```
pub fn prepare_freeform_plane(
    snapshot: &DocumentSnapshot,
    spec: FreeformPlaneSpec,
    finished: bool,
) -> Result<PreparedFreeform, Error> {
    let definition = FreeformDefinition::from_plane(spec, finished).map_err(Error)?;
    Ok(PreparedFreeform {
        name: crate::fillet::next_name(snapshot, "Form")?,
        definition,
    })
}

/// Prepare a new Freeform feature (`Form1`, `Form2`, ...) containing an initial Quadball primitive.
///
/// # Example
/// ```no_run
/// fn f(s: &oblikovati_model::history::DocumentSnapshot, spec: oblikovati_model::feature::freeform::FreeformQuadballSpec) { let _ = oblikovati_automation::prepare_freeform_quadball(s, spec, false); }
/// ```
pub fn prepare_freeform_quadball(
    snapshot: &DocumentSnapshot,
    spec: FreeformQuadballSpec,
    finished: bool,
) -> Result<PreparedFreeform, Error> {
    let definition = FreeformDefinition::from_quadball(spec, finished).map_err(Error)?;
    Ok(PreparedFreeform {
        name: crate::fillet::next_name(snapshot, "Form")?,
        definition,
    })
}

/// Replace an existing Freeform feature's definition inside a transaction/preview candidate.
///
/// # Example
/// ```no_run
/// fn f(s: &mut oblikovati_model::history::DocumentSnapshot, id: oblikovati_model::feature::FeatureId, def: oblikovati_model::feature::freeform::FreeformDefinition) { let _ = oblikovati_automation::replace_freeform(s, id, def); }
/// ```
pub fn replace_freeform(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    definition: FreeformDefinition,
) -> Result<(), Error> {
    snapshot
        .edit_freeform(id, definition)
        .map_err(|cause| Error(cause.to_string()))
}

fn update_freeform_definition(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    transform: impl FnOnce(&FreeformDefinition) -> Result<FreeformDefinition, String>,
) -> Result<FreeformDefinition, Error> {
    let feature = snapshot
        .work_geometry
        .get(id)
        .map_err(|cause| Error(cause.to_string()))?;
    let oblikovati_model::feature::part::PartFeatureDefinition::Freeform(current) =
        feature.definition()
    else {
        return Err(Error(format!(
            "feature {id:?}: expected a Freeform feature"
        )));
    };
    let updated = transform(current).map_err(Error)?;
    replace_freeform(snapshot, id, updated.clone())?;
    Ok(updated)
}

/// Append a validated Freeform primitive to an existing Form feature in place.
///
/// # Example
/// ```no_run
/// fn f(s: &mut oblikovati_model::history::DocumentSnapshot, id: oblikovati_model::feature::FeatureId, prim: oblikovati_model::feature::freeform::FreeformPrimitive) { let _ = oblikovati_automation::append_freeform_primitive(s, id, prim); }
/// ```
pub fn append_freeform_primitive(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    primitive: FreeformPrimitive,
) -> Result<FreeformDefinition, Error> {
    update_freeform_definition(snapshot, id, |cur| cur.with_appended_primitive(primitive))
}

/// Append a validated Freeform Thicken operation to an existing Form feature in place.
///
/// # Example
/// ```no_run
/// fn f(s: &mut oblikovati_model::history::DocumentSnapshot, id: oblikovati_model::feature::FeatureId, op: oblikovati_model::feature::freeform::FreeformThickenOp) { let _ = oblikovati_automation::append_freeform_thicken(s, id, op); }
/// ```
pub fn append_freeform_thicken(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    op: FreeformThickenOp,
) -> Result<FreeformDefinition, Error> {
    update_freeform_definition(snapshot, id, |cur| cur.with_appended_thicken(op))
}
