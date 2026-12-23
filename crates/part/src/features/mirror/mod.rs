// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Pattern.Mirror` (alias `"MIR"`).

mod panel;
mod wire_parse;

use crate::features::panel_values::{body_values, choice_value, feature_values};
pub(crate) use panel::panel_request;

use self::wire_parse::{
    MirrorPlaneArgs, build_feature_mirror_recipe, build_solid_mirror_from_wire,
    format_custom_mirror_plane, mirror_plane_args, parse_custom_mirror_plane, parse_mirror_mode,
    parse_selector_list, resolve_feature_selector,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        hole::HoleOriginPlane,
        mirror::{
            MirrorDefinition, MirrorMode, MirrorOriginPlane, MirrorPlaneRef, MirrorRecipe,
            MirrorSolidOperation,
        },
        part::PartFeatureDefinition,
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            panel_map, sel_val,
        },
        wire_helpers::{
            ResolvedPlaneRef,
            dto::{json_selector_str, primary_solid_body_key, resolve_body_selector},
            json_name, resolve_origin_or_work_plane, scalar, scalar_f64_at, wire_err,
        },
    },
};
use oblikovati_api::{
    types::SMALL_ICON_BUTTON,
    wire::{
        EditFeatureArgs, FeatureScalar, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT,
        METHOD_FEATURES_GET,
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;
use serde_json::Value;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Mirror feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Mirror feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Mirror feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "sources",
        label: "Features / Solid",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Selector {
        id: "mirror_plane",
        label: "Mirror Plane",
        kind: SelectorKind::WorkPlane,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "mode",
        label: "Mirror Mode",
        options: &["Features", "Solid"],
        default_selected: "Solid",
        radio: true,
    },
    FieldBlueprint::Choice {
        id: "operation",
        label: "Solid Output",
        options: &["NewSolid", "Join"],
        default_selected: "NewSolid",
        radio: true,
    },
    FieldBlueprint::Toggle {
        id: "remove_original",
        label: "Remove Original",
        default_checked: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "mirror",
    title: "Mirror",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Pattern.Mirror",
        label: "Mirror",
        tab: "3D Model",
        category: "Pattern",
        alias: "MIR",
        primary_word: "MIRRORBODY",
        aliases: &["MIRROR"],
        syntax: "MIRRORBODY (body) (plane) [Features|Solid] [NewSolid|Join]",
        prompt: "Select solid or features and mirror plane",
        options: &["Features", "Solid", "NewSolid", "Join"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 2,
        supports_dim_input: false,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
    panel_request,
};

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    // The frame of a plane of the part comes from the document, not from the arguments.
    let (reference, frame) = match mirror_plane_args(v)? {
        MirrorPlaneArgs::Reference(plane) => (Some(plane), ([0.0; 3], [0.0, 0.0, 1.0])),
        MirrorPlaneArgs::Frame(origin, normal) => (None, (origin, normal)),
    };
    let mut recipe = match parse_mirror_mode(v)? {
        MirrorMode::Features => build_feature_mirror_recipe(doc, v, frame)?,
        MirrorMode::Solid => build_solid_mirror_from_wire(doc, eval, v, frame)?,
    };
    apply_mirror_plane(doc, eval, &mut recipe, reference.as_deref())?;
    recipe.version = if recipe.uses_v2_fields() { 2 } else { 1 };
    let def = MirrorDefinition::new(recipe).map_err(|e| wire_err("mirror", e))?;
    Ok((
        json_name(v, "Mirror"),
        PartFeatureDefinition::Mirror(Box::new(def)),
    ))
}

fn hydrate_edit(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Mirror(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let (mode, operation) = mirror_labels(r.mode, r.solid_operation);
    let sources = match r.mode {
        MirrorMode::Features => feature_values(&r.sources),
        MirrorMode::Solid => body_values(r.target_body.iter().chain(&r.additional_target_bodies)),
    };
    panel_map([
        ("sources", sources),
        ("mirror_plane", sel_val(vec![mirror_plane_tag(r)])),
        ("mode", choice_value(mode)),
        ("operation", choice_value(operation)),
        ("remove_original", PanelValue::Toggle(r.remove_original)),
    ])
}

fn mirror_plane_tag(r: &MirrorRecipe) -> String {
    match r.plane_ref {
        Some(MirrorPlaneRef::Origin(MirrorOriginPlane::Xy)) => "origin/plane/xy".into(),
        Some(MirrorPlaneRef::Origin(MirrorOriginPlane::Xz)) => "origin/plane/xz".into(),
        Some(MirrorPlaneRef::Origin(MirrorOriginPlane::Yz)) => "origin/plane/yz".into(),
        Some(MirrorPlaneRef::WorkPlane(id)) => format!("plane/{}", id.0),
        Some(MirrorPlaneRef::Custom { origin, normal }) => {
            format_custom_mirror_plane(origin, normal)
        }
        None => format_custom_mirror_plane(r.origin, r.normal),
    }
}

fn mirror_labels(mode: MirrorMode, op: MirrorSolidOperation) -> (&'static str, &'static str) {
    let m = if mode == MirrorMode::Features {
        "Features"
    } else {
        "Solid"
    };
    let o = if op == MirrorSolidOperation::Join {
        "Join"
    } else {
        "NewSolid"
    };
    (m, o)
}

fn mirror_source_tags(d: &MirrorDefinition) -> Vec<String> {
    let r = d.recipe();
    if r.sources.is_empty() {
        let sources = d.solid_body_sources();
        if sources.is_empty() {
            return vec!["body/0".into()];
        }
        return sources.iter().map(|id| format!("body:{}", id.0)).collect();
    }
    r.sources
        .iter()
        .map(|id| format!("feature:{}", id.0))
        .collect()
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Mirror(d) = def else {
        return Vec::new();
    };
    let r = d.recipe();
    let offset = crate::vec3::dot(r.origin, unit_normal(r.normal));
    vec![scalar(0, "Plane Offset", "cm", offset)]
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Mirror(d) = def else {
        return Err(wire_err("edit mirror", "Mirror definition"));
    };
    let mut recipe = d.recipe().clone();
    apply_mirror_patch(doc, eval, d, &mut recipe, req)?;
    let updated = MirrorDefinition::new(recipe).map_err(|e| wire_err("edit mirror", e))?;
    Ok(PartFeatureDefinition::Mirror(Box::new(updated)))
}

struct MirrorPatchArgs<'a> {
    offset: Option<f64>,
    mode: Option<&'a str>,
    op: Option<&'a str>,
    sources: Option<&'a Value>,
    plane: Option<&'a str>,
}

impl MirrorPatchArgs<'_> {
    fn is_empty(&self) -> bool {
        self.offset.is_none()
            && self.mode.is_none()
            && self.op.is_none()
            && self.sources.is_none()
            && self.plane.is_none()
    }
}

fn parse_mirror_patch_args(req: &EditFeatureArgs) -> Result<MirrorPatchArgs<'_>, DomainError> {
    let args = req.args.0.as_ref();
    let patch = MirrorPatchArgs {
        offset: scalar_f64_at(req, 0),
        mode: args.and_then(|v| v.get("mode")).and_then(Value::as_str),
        op: args
            .and_then(|v| v.get("operation"))
            .and_then(Value::as_str),
        sources: args.and_then(|v| v.get("sources")).filter(|v| !v.is_null()),
        plane: mirror_plane_arg(args)?,
    };
    if patch.is_empty() {
        let got = format!("edit mirror scalars={:?} args={args:?}", req.scalars);
        return Err(wire_err(
            got,
            "offset, mode, operation, sources, or mirror_plane",
        ));
    }
    Ok(patch)
}

fn apply_mirror_patch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: &MirrorDefinition,
    recipe: &mut MirrorRecipe,
    req: &EditFeatureArgs,
) -> Result<(), DomainError> {
    let patch = parse_mirror_patch_args(req)?;
    apply_mirror_mode(doc, eval, def, recipe, patch.mode)?;
    apply_mirror_operation(recipe, patch.op)?;
    apply_mirror_sources(doc, eval, recipe, patch.sources)?;
    apply_mirror_plane(doc, eval, recipe, patch.plane)?;
    apply_mirror_offset(recipe, patch.offset)?;
    recipe.version = if recipe.uses_v2_fields() { 2 } else { 1 };
    Ok(())
}

fn mirror_plane_arg(args: Option<&Value>) -> Result<Option<&str>, DomainError> {
    let Some(v) = args else {
        return Ok(None);
    };
    json_selector_str(v, "mirror_plane")
}

fn apply_mirror_offset(recipe: &mut MirrorRecipe, offset: Option<f64>) -> Result<(), DomainError> {
    let Some(off) = offset else {
        return Ok(());
    };
    let base_normal = mirror_offset_normal(recipe, off)?;
    let n = unit_normal(base_normal);
    let origin = [n[0] * off, n[1] * off, n[2] * off];
    recipe.origin = origin;
    recipe.normal = n;
    if recipe.plane_ref.is_some() {
        recipe.plane_ref = Some(MirrorPlaneRef::Custom { origin, normal: n });
    }
    Ok(())
}

fn mirror_offset_normal(recipe: &MirrorRecipe, off: f64) -> Result<[f64; 3], DomainError> {
    match recipe.plane_ref {
        Some(MirrorPlaneRef::Origin(o)) => Ok(o.normal()),
        Some(MirrorPlaneRef::Custom { normal, .. }) => Ok(normal),
        Some(MirrorPlaneRef::WorkPlane(id)) => Err(wire_err(
            format!("edit mirror offset {off} on WorkPlane({})", id.0),
            "custom or origin mirror_plane (edit the WorkPlane feature to move it)",
        )),
        None => Ok(recipe.normal),
    }
}

fn apply_mirror_sources(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    recipe: &mut MirrorRecipe,
    raw: Option<&Value>,
) -> Result<(), DomainError> {
    let Some(val) = raw else {
        return Ok(());
    };
    let tags = parse_selector_list(val, "sources")?;
    if recipe.mode == MirrorMode::Solid {
        return apply_mirror_solid_sources(doc, eval, recipe, &tags);
    }
    recipe.sources = tags
        .iter()
        .map(|t| resolve_feature_selector(doc, eval, t))
        .collect::<Result<_, _>>()?;
    Ok(())
}

fn apply_mirror_solid_sources(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    recipe: &mut MirrorRecipe,
    tags: &[&str],
) -> Result<(), DomainError> {
    let ev = eval.evaluate(doc)?;
    let mut keys: Vec<Vec<u8>> = tags
        .iter()
        .map(|t| resolve_body_selector(&ev, t, "sources"))
        .collect::<Result<_, _>>()?;
    recipe.target_body = Some(keys.remove(0));
    recipe.additional_target_bodies = keys;
    Ok(())
}

fn apply_mirror_plane(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    recipe: &mut MirrorRecipe,
    plane: Option<&str>,
) -> Result<(), DomainError> {
    let Some(raw) = plane else {
        return Ok(());
    };
    if let Some((origin, normal)) = parse_custom_mirror_plane(raw)? {
        recipe.origin = origin;
        recipe.normal = normal;
        recipe.plane_ref = Some(MirrorPlaneRef::Custom { origin, normal });
        return Ok(());
    }
    let resolved = resolve_origin_or_work_plane(doc, raw, "mirror_plane")?;
    match resolved {
        ResolvedPlaneRef::Origin(p) => set_mirror_origin_plane(recipe, p),
        ResolvedPlaneRef::WorkPlane(id) => set_mirror_work_plane(doc, eval, recipe, id)?,
    }
    Ok(())
}

fn set_mirror_origin_plane(recipe: &mut MirrorRecipe, plane: HoleOriginPlane) {
    let origin_plane = match plane {
        HoleOriginPlane::Xy => MirrorOriginPlane::Xy,
        HoleOriginPlane::Xz => MirrorOriginPlane::Xz,
        HoleOriginPlane::Yz => MirrorOriginPlane::Yz,
    };
    recipe.origin = [0.0; 3];
    recipe.normal = origin_plane.normal();
    recipe.plane_ref = Some(MirrorPlaneRef::Origin(origin_plane));
}

fn set_mirror_work_plane(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    recipe: &mut MirrorRecipe,
    id: FeatureId,
) -> Result<(), DomainError> {
    let ev = eval.evaluate(doc)?;
    let datum = ev
        .datum_plane(id)
        .map_err(|e| wire_err("mirror_plane", e))?;
    recipe.origin = datum.recipe().origin;
    recipe.normal = datum.normal();
    recipe.plane_ref = Some(MirrorPlaneRef::WorkPlane(id));
    Ok(())
}

fn apply_mirror_mode(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: &MirrorDefinition,
    recipe: &mut MirrorRecipe,
    mode_arg: Option<&str>,
) -> Result<(), DomainError> {
    let lower = mode_arg.map(|s| s.trim().to_ascii_lowercase());
    match lower.as_deref() {
        None => Ok(()),
        Some("solid") | Some("body") => switch_mirror_to_solid(doc, eval, recipe),
        Some("features") => switch_mirror_to_features(def, recipe),
        Some(_) => Err(wire_err(
            format!("edit mirror mode {:?}", mode_arg.unwrap_or("")),
            "Features, Solid, or Body",
        )),
    }
}

fn switch_mirror_to_solid(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    recipe: &mut MirrorRecipe,
) -> Result<(), DomainError> {
    if recipe.mode == MirrorMode::Solid && recipe.target_body.is_some() {
        return Ok(());
    }
    let ev = eval.evaluate(doc)?;
    let mut keys: Vec<_> = recipe
        .sources
        .iter()
        .filter_map(|id| ev.body_reference_key(*id).ok())
        .collect();
    if keys.is_empty() {
        keys.push(primary_solid_body_key(&ev, "edit mirror solid target")?);
    }
    recipe.mode = MirrorMode::Solid;
    recipe.sources.clear();
    recipe.target_body = Some(keys.remove(0));
    recipe.additional_target_bodies = keys;
    Ok(())
}

fn switch_mirror_to_features(
    def: &MirrorDefinition,
    recipe: &mut MirrorRecipe,
) -> Result<(), DomainError> {
    if recipe.mode == MirrorMode::Features && !recipe.sources.is_empty() {
        return Ok(());
    }
    if recipe.sources.is_empty() {
        recipe.sources = def.solid_body_sources().to_vec();
    }
    recipe.mode = MirrorMode::Features;
    recipe.target_body = None;
    recipe.additional_target_bodies.clear();
    recipe.solid_operation = MirrorSolidOperation::NewSolid;
    recipe.remove_original = false;
    recipe.included_surfaces.clear();
    Ok(())
}

fn apply_mirror_operation(
    recipe: &mut MirrorRecipe,
    op_arg: Option<&str>,
) -> Result<(), DomainError> {
    let Some(raw) = op_arg else {
        return Ok(());
    };
    let op = MirrorSolidOperation::from_wire(raw).map_err(|e| wire_err("edit mirror", e))?;
    if recipe.mode == MirrorMode::Features && op == MirrorSolidOperation::Join {
        return Err(wire_err(
            format!("edit mirror operation {raw:?} in Features mode"),
            "NewSolid in Features mode, or Solid/Body mode for Join",
        ));
    }
    recipe.solid_operation = op;
    Ok(())
}

pub(super) fn unit_normal(normal: [f64; 3]) -> [f64; 3] {
    let len = crate::vec3::norm(normal);
    if len > crate::tolerances::DIRECTION_TOL {
        return [normal[0] / len, normal[1] / len, normal[2] / len];
    }
    [1.0, 0.0, 0.0]
}
