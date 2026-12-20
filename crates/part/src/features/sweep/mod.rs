// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Sweep` (alias `"SW"`).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        sketch_prism::{PrismBoolean, SketchDirectedCurve},
        sketch_sweep::{SketchSweepDefinition, SketchSweepOrientation, SketchSweepRecipe},
        work_geometry::DatumAngle,
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map, sel_val,
        },
        wire_helpers::{
            dto::{
                parse_thin_feature_value, resolve_open_or_closed_profile, resolve_solid_target_body,
            },
            json_bool, json_name, json_opt_angle_rad, json_u64, resolve_profile, scalar,
            scalar_f64_at, wire_err,
        },
    },
    sketch::SketchEntityId,
};
use oblikovati_api::{
    types::LARGE_ICON_BUTTON,
    wire::{
        EditFeatureArgs, FeatureScalar, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT,
        METHOD_FEATURES_GET,
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::DocumentSketchId;
use serde_json::Value;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Sweep feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Sweep feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Sweep feature"),
];

const INPUT_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "profile",
        label: "Profile",
        kind: SelectorKind::Profile,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Selector {
        id: "path",
        label: "Path",
        kind: SelectorKind::SketchEntity,
        min_count: 1,
        max_count: None,
    },
];

const BEHAVIOR_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Choice {
        id: "orientation",
        label: "Orientation",
        options: &["FollowPath", "Fixed"],
        default_selected: "FollowPath",
        radio: false,
    },
    FieldBlueprint::Quantity {
        id: "twist",
        label: "Twist",
        dimension: Dimension::Angle,
        default_expr: "0 deg",
    },
    FieldBlueprint::Quantity {
        id: "taper",
        label: "Taper",
        dimension: Dimension::Angle,
        default_expr: "0 deg",
    },
    FieldBlueprint::Choice {
        id: "boolean",
        label: "Boolean",
        options: &["NewBody", "Join", "Cut", "Intersect"],
        default_selected: "NewBody",
        radio: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint {
        id: "input",
        title: "Input Geometry",
        collapsed: false,
        fields: INPUT_FIELDS,
    },
    SectionBlueprint {
        id: "behavior",
        title: "Behavior",
        collapsed: false,
        fields: BEHAVIOR_FIELDS,
    },
];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Create.Sweep",
        label: "Sweep",
        tab: "3D Model",
        category: "Create",
        alias: "SW",
        primary_word: "SWEEP",
        aliases: &[],
        syntax: "SWEEP (profile) (path) [FollowPath|Fixed] [Taper] [Twist]",
        prompt: "Select profile and sweep path",
        options: &["FollowPath", "Fixed", "NewBody", "Join", "Cut"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("twist"),
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
};

pub(crate) fn wire_add(
    doc: &PartDocument,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let thin = parse_thin_feature_value(doc, v)?;
    let profile = resolve_sweep_profile(doc, v, thin.is_some())?;
    let (path_sketch, path) = resolve_wire_path(doc, v)?;
    let twist = opt_angle_rad(json_opt_angle_rad(doc, v, "twistDeg")?, "sweep twist")?;
    let surface = json_bool(v, "surface").unwrap_or(false);
    let recipe = sweep_recipe(profile, path_sketch, path, twist, surface);
    let def = SketchSweepDefinition::from_recipe(recipe)
        .map_err(|e| wire_err("sweep", e))?
        .with_thin_feature(thin)
        .map_err(|e| wire_err("sweep thin", e))?;
    Ok((
        json_name(v, "Sweep"),
        PartFeatureDefinition::SketchSweep(Box::new(def)),
    ))
}

fn resolve_sweep_profile(
    doc: &PartDocument,
    v: &Value,
    allow_open: bool,
) -> Result<SweepProfile, DomainError> {
    if !allow_open {
        return resolve_profile(doc, v);
    }
    let raw_sk = json_u64(v, "sketch")
        .or_else(|| json_u64(v, "sketchIndex"))
        .filter(|&id| id > 0)
        .ok_or_else(|| wire_err("sketch", "positive sketch id"))?;
    let idx = json_u64(v, "profileIndex").unwrap_or(0) as usize;
    let sk = DocumentSketchId(raw_sk);
    let sel = resolve_open_or_closed_profile(doc, sk, idx, None, true)?;
    Ok((sk, sel))
}

fn resolve_wire_path(
    doc: &PartDocument,
    v: &Value,
) -> Result<(DocumentSketchId, Vec<SketchDirectedCurve>), DomainError> {
    if let Some(sk_idx) = v.get("pathSketchIndex").and_then(Value::as_i64) {
        let path_idx = v.get("pathIndex").and_then(Value::as_i64).unwrap_or(0);
        return crate::feature::sketch_sweep::resolve_sweep_path_by_index(
            &doc.to_eval_snapshot(),
            sk_idx,
            path_idx,
        )
        .map_err(|e| wire_err("sweep", e));
    }
    let sketch = DocumentSketchId(req_u64(v, "pathSketch")?);
    if let Some(items) = v.get("pathEntities").and_then(Value::as_array) {
        return parse_entity_list(sketch, items);
    }
    Ok((
        sketch,
        vec![directed_curve(SketchEntityId(req_u64(v, "pathEntity")?))],
    ))
}

fn parse_entity_list(
    sketch: DocumentSketchId,
    items: &[Value],
) -> Result<(DocumentSketchId, Vec<SketchDirectedCurve>), DomainError> {
    let curves = items
        .iter()
        .map(|item| {
            item.as_u64()
                .map(|id| directed_curve(SketchEntityId(id)))
                .ok_or_else(|| wire_err("sweep", format!("pathEntities item {item}: expected u64")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((sketch, curves))
}

fn req_u64(v: &Value, key: &str) -> Result<u64, DomainError> {
    json_u64(v, key).ok_or_else(|| wire_err("sweep", key))
}

type SweepProfile = (
    DocumentSketchId,
    crate::feature::sketch_prism::SketchPrismSelection,
);

fn sweep_recipe(
    profile: SweepProfile,
    path_sketch: DocumentSketchId,
    path: Vec<SketchDirectedCurve>,
    twist: Option<DatumAngle>,
    surface: bool,
) -> SketchSweepRecipe {
    SketchSweepRecipe {
        version: sweep_version(surface, twist.is_some()),
        profile_sketch: profile.0,
        profile: profile.1,
        path_sketch,
        path,
        taper: None,
        twist,
        orientation: SketchSweepOrientation::FollowPath,
        join_target: None,
        boolean_target: None,
        surface,
        thin_feature: None,
    }
}

fn directed_curve(curve: SketchEntityId) -> SketchDirectedCurve {
    SketchDirectedCurve {
        curve,
        reversed: false,
    }
}

fn sweep_version(surface: bool, has_twist: bool) -> u32 {
    if surface {
        7
    } else if has_twist {
        4
    } else {
        1
    }
}

fn opt_angle_rad(rad: Option<f64>, label: &str) -> Result<Option<DatumAngle>, DomainError> {
    rad.map(DatumAngle::constant)
        .transpose()
        .map_err(|e| wire_err(label, e))
}

fn hydrate_edit(def: &PartFeatureDefinition, params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::SketchSweep(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let orient = sweep_orientation_label(r.orientation);
    let boolean = sweep_boolean_label(d);
    let prof = format!("sketch:{}", r.profile_sketch.0);
    panel_map([
        ("profile", sel_val(vec![prof])),
        ("path", sel_val(sweep_path_tags(&r.path))),
        ("orientation", PanelValue::Choice(orient.into())),
        ("boolean", PanelValue::Choice(boolean.into())),
        ("taper", expr_val(angle_deg_or_zero(r.taper, params), "deg")),
        ("twist", expr_val(angle_deg_or_zero(r.twist, params), "deg")),
    ])
}

fn sweep_boolean_label(def: &SketchSweepDefinition) -> &'static str {
    match def.boolean_target().map(|(op, _, _)| op) {
        Some(PrismBoolean::Join) => "Join",
        Some(PrismBoolean::Cut) => "Cut",
        Some(PrismBoolean::Intersect) => "Intersect",
        None => "NewBody",
    }
}

fn sweep_orientation_label(orient: SketchSweepOrientation) -> &'static str {
    if orient == SketchSweepOrientation::Fixed {
        "Fixed"
    } else {
        "FollowPath"
    }
}

fn sweep_path_tags(path: &[SketchDirectedCurve]) -> Vec<String> {
    path.iter().map(|c| format!("path:{}", c.curve.0)).collect()
}

fn angle_deg_or_zero(angle: Option<DatumAngle>, params: &ParameterSheet) -> f64 {
    angle
        .and_then(|a| a.resolve(params).ok())
        .unwrap_or(0.0)
        .to_degrees()
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::SketchSweep(d) = def else {
        return Vec::new();
    };
    let r = d.recipe();
    vec![
        scalar(0, "Twist", "deg", angle_deg_or_zero(r.twist, params)),
        scalar(1, "Taper", "deg", angle_deg_or_zero(r.taper, params)),
    ]
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::SketchSweep(d) = def else {
        return Err(wire_err("edit sweep", "SketchSweep definition"));
    };
    let args = req.args.0.as_ref();
    let orient_arg = args
        .and_then(|v| v.get("orientation"))
        .and_then(Value::as_str);
    let bool_arg = args.and_then(|v| v.get("boolean")).and_then(Value::as_str);
    let (twist, taper) = (scalar_f64_at(req, 0), scalar_f64_at(req, 1));
    if orient_arg.is_none() && bool_arg.is_none() && twist.is_none() && taper.is_none() {
        return Err(wire_err(
            "edit sweep",
            "twist/taper scalar, orientation, or boolean arg",
        ));
    }
    let updated = apply_sweep_orientation(d.as_ref().clone(), orient_arg)?;
    let updated = apply_sweep_drivers(updated, orient_arg, twist, taper)?;
    let updated = apply_sweep_boolean(doc, eval, updated, args, bool_arg)?;
    Ok(PartFeatureDefinition::SketchSweep(Box::new(updated)))
}

fn apply_sweep_orientation(
    def: SketchSweepDefinition,
    orient_arg: Option<&str>,
) -> Result<SketchSweepDefinition, DomainError> {
    match orient_arg {
        None => Ok(def),
        Some("Fixed") => Ok(def.with_fixed_orientation()),
        Some("FollowPath") => switch_sweep_to_follow_path(def),
        Some(other) => Err(wire_err(
            format!("edit sweep orientation {other:?}"),
            "FollowPath or Fixed",
        )),
    }
}

fn switch_sweep_to_follow_path(
    def: SketchSweepDefinition,
) -> Result<SketchSweepDefinition, DomainError> {
    if def.recipe().orientation == SketchSweepOrientation::FollowPath {
        return Ok(def);
    }
    let mut recipe = def.recipe().clone();
    recipe.orientation = SketchSweepOrientation::FollowPath;
    recipe.version = canonical_sweep_version(&recipe);
    SketchSweepDefinition::from_recipe(recipe).map_err(|e| wire_err("edit sweep", e))
}

fn apply_sweep_drivers(
    mut def: SketchSweepDefinition,
    orient_arg: Option<&str>,
    twist: Option<f64>,
    taper: Option<f64>,
) -> Result<SketchSweepDefinition, DomainError> {
    if def.recipe().orientation == SketchSweepOrientation::Fixed {
        let nonzero = twist.is_some_and(|v| v != 0.0) || taper.is_some_and(|v| v != 0.0);
        if orient_arg.is_none() && nonzero {
            return Err(wire_err(
                format!("edit sweep twist={twist:?} taper={taper:?}"),
                "Fixed orientation does not take non-zero twist or taper",
            ));
        }
        return Ok(def);
    }
    if let Some(deg) = twist {
        let ang = DatumAngle::constant(deg.to_radians()).map_err(|e| wire_err("edit sweep", e))?;
        def = def.with_twist(ang).map_err(|e| wire_err("edit sweep", e))?;
    }
    apply_sweep_taper(def, taper)
}

fn apply_sweep_taper(
    def: SketchSweepDefinition,
    taper: Option<f64>,
) -> Result<SketchSweepDefinition, DomainError> {
    let Some(deg) = taper else {
        return Ok(def);
    };
    if deg == 0.0 {
        let mut recipe = def.recipe().clone();
        recipe.taper = None;
        recipe.version = canonical_sweep_version(&recipe);
        return SketchSweepDefinition::from_recipe(recipe)
            .map_err(|e| wire_err("edit sweep taper", e));
    }
    let ang =
        DatumAngle::constant(deg.to_radians()).map_err(|e| wire_err("edit sweep taper", e))?;
    def.with_taper(ang)
        .map_err(|e| wire_err("edit sweep taper", e))
}

fn apply_sweep_boolean(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: SketchSweepDefinition,
    args: Option<&Value>,
    bool_arg: Option<&str>,
) -> Result<SketchSweepDefinition, DomainError> {
    let Some(mode) = bool_arg else {
        return Ok(def);
    };
    match mode {
        "NewBody" => Ok(def.without_boolean_target()),
        "Join" => {
            let key = sweep_target_body(doc, eval, &def, args)?;
            def.with_join_target(key)
                .map_err(|e| wire_err("edit sweep boolean", e))
        }
        "Cut" => {
            let key = sweep_target_body(doc, eval, &def, args)?;
            def.with_boolean_target(PrismBoolean::Cut, key)
                .map_err(|e| wire_err("edit sweep boolean", e))
        }
        other => Err(wire_err(
            format!("edit sweep boolean {other:?}"),
            "NewBody, Join, or Cut",
        )),
    }
}

fn sweep_target_body(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: &SketchSweepDefinition,
    args: Option<&Value>,
) -> Result<Vec<u8>, DomainError> {
    if let Some((_, key, _)) = def.boolean_target() {
        return Ok(key.to_vec());
    }
    resolve_solid_target_body(
        doc,
        eval,
        args.unwrap_or(&Value::Null),
        "edit sweep boolean",
    )
}

fn canonical_sweep_version(recipe: &SketchSweepRecipe) -> u32 {
    if recipe.thin_feature.is_some() {
        8
    } else if recipe.surface {
        7
    } else if recipe.boolean_target.is_some() {
        6
    } else if recipe.join_target.is_some() {
        5
    } else if recipe.orientation == SketchSweepOrientation::Fixed {
        3
    } else if recipe.twist.is_some() {
        4
    } else if recipe.taper.is_some() {
        2
    } else {
        1
    }
}
