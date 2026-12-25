// SPDX-License-Identifier: GPL-2.0-only
//! `derive`: the solid body of another Part, with an optional scale and mirror.
use super::{KIND_DERIVE, SOURCE_PATH, source_name, source_path, source_table, text};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        derived_part::{
            DeriveMirrorPlane, DeriveStyle, DerivedComponent, DerivedPartDefinition,
            DerivedPartRecipe,
        },
        part::PartFeatureDefinition,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::named_arg,
        wire_helpers::wire_err,
    },
};
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

/// The engine derives one solid body. Thus the options for sketches, work geometry, parameters,
/// and appearance of the source are not arguments, and `style` has one value.
pub(crate) const ARGS: ArgTable = source_table(ArgTable {
    number: &["scale"],
    boolean: &["mirror"],
    object: &[COMPONENT],
    choice: &[
        ("style", &["SingleSolid"]),
        ("mirrorPlane", &["XY", "YZ", "XZ"]),
    ],
    ..NO_ARGS
});

/// The place of the source in a simplified assembly, and the details that it loses (#4433).
const COMPONENT: &str = "component";

const MIRROR_PLANES: [(&str, DeriveMirrorPlane); 3] = [
    ("XY", DeriveMirrorPlane::XY),
    ("YZ", DeriveMirrorPlane::YZ),
    ("XZ", DeriveMirrorPlane::XZ),
];

/// The model state and the design view that each Part has.
const PRIMARY: &str = "Primary";

/// Read the `features.add` arguments of a derived part.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    named_arg(args, "style", &[("SingleSolid", ())], KIND_DERIVE)?;
    let path = source_path(args, KIND_DERIVE)?;
    if !doc.derived_sources().contains_key(path) {
        let expected = "a Part file that the workspace can load";
        return Err(wire_err(format!("derive {SOURCE_PATH} {path:?}"), expected));
    }
    let recipe = recipe(args, path)?;
    let derived = DerivedPartDefinition::from_recipe(&recipe);
    let derived = derived.map_err(|cause| wire_err(KIND_DERIVE, cause))?;
    let derived = PartFeatureDefinition::DerivedPart(Box::new(derived));
    Ok(("Derive".into(), derived))
}

fn recipe(args: &Value, path: &str) -> Result<DerivedPartRecipe, DomainError> {
    let mirror_plane = mirror_plane(args)?;
    Ok(DerivedPartRecipe {
        version: 1,
        source_path: path.to_owned(),
        source_name: source_name(args, path, KIND_DERIVE)?,
        style: DeriveStyle::SingleSolid,
        include_bodies: true,
        include_sketches: false,
        include_work_geometry: false,
        include_parameters: false,
        scale: scale(args)?,
        mirror: mirror_plane.is_some(),
        mirror_plane: mirror_plane.unwrap_or_default(),
        link_face_color: false,
        link_sketch_format: false,
        show_all_objects: false,
        linked: true,
        model_state: PRIMARY.into(),
        design_view: PRIMARY.into(),
        component: component(args)?,
    })
}

fn component(args: &Value) -> Result<Option<DerivedComponent>, DomainError> {
    let component = &args[COMPONENT];
    if component.is_null() {
        return Ok(None);
    }
    let read = serde_json::from_value(component.clone());
    read.map(Some).map_err(|cause| {
        let expected = format!("assembly, occurrence, and a placement of 16 numbers: {cause}");
        wire_err(format!("derive {COMPONENT} {component}"), expected)
    })
}

/// A plane without `mirror` has no effect, thus it is an error.
fn mirror_plane(args: &Value) -> Result<Option<DeriveMirrorPlane>, DomainError> {
    let mirror = &args["mirror"];
    let plane = text(args, "mirrorPlane", KIND_DERIVE)?;
    match (mirror.as_bool(), mirror.is_null()) {
        (Some(true), _) => named_arg(args, "mirrorPlane", &MIRROR_PLANES, KIND_DERIVE).map(Some),
        (Some(false), _) | (None, true) if plane.is_empty() => Ok(None),
        (Some(false), _) | (None, true) => {
            let subject = format!("derive mirrorPlane {plane:?}");
            Err(wire_err(subject, "mirror true, or no mirrorPlane"))
        }
        (None, false) => Err(wire_err(format!("derive mirror {mirror}"), "true or false")),
    }
}

fn scale(args: &Value) -> Result<f64, DomainError> {
    let scale = &args["scale"];
    if scale.is_null() {
        return Ok(1.0);
    }
    let positive = scale.as_f64().filter(|factor| *factor > 0.0);
    positive.ok_or_else(|| wire_err(format!("derive scale {scale}"), "a positive number"))
}

/// The arguments that make this derived part again.
pub(super) fn args(recipe: &DerivedPartRecipe) -> Value {
    let mut args = json!({
        "sourcePath": recipe.source_path,
        "sourceName": recipe.source_name,
        "scale": recipe.scale,
    });
    let mut planes = MIRROR_PLANES.iter();
    let plane = planes.find(|(_, plane)| recipe.mirror && *plane == recipe.mirror_plane);
    if let Some((name, _)) = plane {
        args["mirror"] = json!(true);
        args["mirrorPlane"] = json!(name);
    }
    if let Some(component) = &recipe.component {
        args[COMPONENT] = json!(component);
    }
    args
}
