// SPDX-License-Identifier: GPL-2.0-only
//! `derive`: the solid body of another Part, with an optional scale and mirror.
use super::{KIND_DERIVE, SOURCE_NAME, SOURCE_PATH, source_name, source_path, text};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        derived_part::{
            DeriveMirrorPlane, DeriveStyle, DerivedComponent, DerivedPartDefinition,
            DerivedPartRecipe,
        },
        hole::HoleOriginPlane,
        part::PartFeatureDefinition,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::named_arg,
        wire_helpers::{
            ResolvedPlaneRef, origin_plane_ref, resolve_origin_or_work_plane, wire_err,
        },
    },
};
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

/// The engine derives one or more solid bodies (`SingleSolid` or `MaintainSolids`).
pub(crate) const ARGS: ArgTable = ArgTable {
    number: &["scale"],
    boolean: &["mirror"],
    object: &[COMPONENT],
    text: &[SOURCE_PATH, SOURCE_NAME, MIRROR_PLANE],
    choice: &[("style", &["SingleSolid", "MaintainSolids"])],
    ..NO_ARGS
};

/// The place of the source in a simplified assembly, and the details that it loses (#4433).
const COMPONENT: &str = "component";

/// An origin plane (`XY`, `YZ`, `XZ`) or a work plane (`plane/7`), as all plane arguments.
pub(super) const MIRROR_PLANE: &str = "mirrorPlane";

/// The model state and the design view that each Part has.
const PRIMARY: &str = "Primary";

/// Read the `features.add` arguments of a derived part.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let style = derive_style(args)?;
    let path = source_path(args, KIND_DERIVE)?;
    if !doc.derived_sources().contains_key(path) {
        let expected = "a Part file that the workspace can load";
        return Err(wire_err(format!("derive {SOURCE_PATH} {path:?}"), expected));
    }
    let recipe = recipe(doc, args, path, style)?;
    let derived = DerivedPartDefinition::from_recipe(&recipe);
    let derived = derived.map_err(|cause| wire_err(KIND_DERIVE, cause))?;
    let derived = PartFeatureDefinition::DerivedPart(Box::new(derived));
    Ok(("Derive".into(), derived))
}

fn derive_style(args: &Value) -> Result<DeriveStyle, DomainError> {
    let choices = [
        ("SingleSolid", DeriveStyle::SingleSolid),
        ("MaintainSolids", DeriveStyle::MaintainSolids),
    ];
    named_arg(args, "style", &choices, KIND_DERIVE)
}

fn recipe(
    doc: &PartDocument,
    args: &Value,
    path: &str,
    style: DeriveStyle,
) -> Result<DerivedPartRecipe, DomainError> {
    let mirror_plane = mirror_plane(doc, args)?;
    let mut r = base_derived_recipe(path, source_name(args, path, KIND_DERIVE)?, style);
    r.scale = scale(args)?;
    r.mirror = mirror_plane.is_some();
    r.mirror_plane = mirror_plane.unwrap_or_default();
    r.component = component(args)?;
    Ok(r)
}

fn base_derived_recipe(path: &str, source_name: String, style: DeriveStyle) -> DerivedPartRecipe {
    DerivedPartRecipe {
        version: 1,
        source_path: path.to_owned(),
        source_name,
        style,
        include_bodies: true,
        scale: 1.0,
        linked: true,
        model_state: PRIMARY.into(),
        design_view: PRIMARY.into(),
        ..Default::default()
    }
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
fn mirror_plane(
    doc: &PartDocument,
    args: &Value,
) -> Result<Option<DeriveMirrorPlane>, DomainError> {
    let mirror = &args["mirror"];
    let plane = text(args, MIRROR_PLANE, KIND_DERIVE)?;
    match (mirror.as_bool(), mirror.is_null()) {
        (Some(true), _) if plane.is_empty() => Ok(Some(DeriveMirrorPlane::default())),
        (Some(true), _) => named_plane(doc, plane).map(Some),
        (Some(false), _) | (None, true) if plane.is_empty() => Ok(None),
        (Some(false), _) | (None, true) => {
            let subject = format!("derive mirrorPlane {plane:?}");
            Err(wire_err(subject, "mirror true, or no mirrorPlane"))
        }
        (None, false) => Err(wire_err(format!("derive mirror {mirror}"), "true or false")),
    }
}

fn named_plane(doc: &PartDocument, plane: &str) -> Result<DeriveMirrorPlane, DomainError> {
    let plane = resolve_origin_or_work_plane(doc, plane, "derive mirrorPlane")?;
    Ok(match plane {
        ResolvedPlaneRef::Origin(HoleOriginPlane::Xy) => DeriveMirrorPlane::XY,
        ResolvedPlaneRef::Origin(HoleOriginPlane::Yz) => DeriveMirrorPlane::YZ,
        ResolvedPlaneRef::Origin(HoleOriginPlane::Xz) => DeriveMirrorPlane::XZ,
        ResolvedPlaneRef::WorkPlane(plane) => DeriveMirrorPlane::WorkPlane(plane),
    })
}

/// The plane as the browser and the panels select it.
pub(super) fn plane_ref(plane: DeriveMirrorPlane) -> String {
    let origin = match plane {
        DeriveMirrorPlane::XY => HoleOriginPlane::Xy,
        DeriveMirrorPlane::YZ => HoleOriginPlane::Yz,
        DeriveMirrorPlane::XZ => HoleOriginPlane::Xz,
        DeriveMirrorPlane::WorkPlane(plane) => return format!("plane/{}", plane.0),
    };
    origin_plane_ref(origin).to_owned()
}

/// The plane in the arguments. The origin planes keep the names that they had at first.
fn plane_name(plane: DeriveMirrorPlane) -> String {
    match plane {
        DeriveMirrorPlane::XY => "XY".into(),
        DeriveMirrorPlane::YZ => "YZ".into(),
        DeriveMirrorPlane::XZ => "XZ".into(),
        DeriveMirrorPlane::WorkPlane(plane) => format!("plane/{}", plane.0),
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
    if recipe.style == DeriveStyle::MaintainSolids {
        args["style"] = json!("MaintainSolids");
    }
    if recipe.mirror {
        args["mirror"] = json!(true);
        args[MIRROR_PLANE] = json!(plane_name(recipe.mirror_plane));
    }
    if let Some(component) = &recipe.component {
        args[COMPONENT] = json!(component);
    }
    args
}
