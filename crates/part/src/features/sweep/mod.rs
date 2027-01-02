// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Sweep` (alias `"SW"`).

use crate::features::panel_values::{
    boolean_value, choice_value, optional_angle_value, profile_tag,
};
use crate::features::{
    body_name,
    field::{NEW_SOLID, note, picks, quantity},
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        sketch_prism::PrismBoolean,
        sketch_sweep::{SketchSweepDefinition, SketchSweepOrientation},
        work_geometry::DatumAngle,
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            panel_map, sel_val,
        },
        wire_helpers::{dto::resolve_solid_target_body, scalar, scalar_f64_at, wire_err},
    },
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

use serde_json::Value;

mod panel;
mod wire_add;
pub(crate) use panel::panel_request;
pub(crate) use wire_add::wire_add;

pub(crate) const COMMAND: &str = "Create.Sweep";
pub(crate) const FOLLOW_PATH: &str = "Follow Path";
pub(crate) const FIXED: &str = "Fixed";
pub(crate) const GUIDE: &str = "Guide";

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
    picks("guide", "Guide", SelectorKind::Face, 0, Some(1)),
];

const BEHAVIOR_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Choice {
        id: "orientation",
        label: "Orientation",
        options: &[FOLLOW_PATH, FIXED, GUIDE],
        default_selected: FOLLOW_PATH,
        radio: true,
    },
    quantity("taper", "Taper", Dimension::Angle, "0 deg"),
    quantity("twist", "Twist", Dimension::Angle, "0 deg"),
    FieldBlueprint::Choice {
        id: "boolean",
        label: "Boolean",
        options: &["Join", "Cut", "Intersect", NEW_SOLID],
        default_selected: NEW_SOLID,
        radio: true,
    },
    FieldBlueprint::Toggle {
        id: "surface",
        label: "Surface Output",
        default_checked: false,
    },
    note(body_name::FIELD, "Body Name"),
];

const ADVANCED_FIELDS: &[FieldBlueprint] = &[FieldBlueprint::Toggle {
    id: "optimize_single_selection",
    label: "Optimize for Single Selection",
    default_checked: false,
}];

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
    SectionBlueprint {
        id: "advanced",
        title: "Advanced Properties",
        collapsed: true,
        fields: ADVANCED_FIELDS,
    },
];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: COMMAND,
        label: "Sweep",
        tab: "3D Model",
        category: "Create",
        alias: "SW",
        primary_word: "SWEEP",
        aliases: &[],
        syntax: "SWEEP (profile) (path) [Taper] [Twist]",
        prompt: "Select profile and sweep path",
        options: &["NewSolid", "Join", "Cut", "Intersect"],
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
    panel_request,
    selects_result: false,
};

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::SketchSweep(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let profile = profile_tag(doc, r.profile_sketch, &r.profile);
    let orient = choice_value(sweep_orientation_label(r.orientation));
    let op = d.boolean_target().map(|(op, _, _)| op);
    panel_map([
        ("profile", sel_val(profile.into_iter().collect())),
        ("path", sel_val(sweep_path_tags(r.path_sketch.0, &r.path))),
        ("orientation", orient),
        ("boolean", boolean_value(op)),
        ("surface", PanelValue::Toggle(r.surface)),
        ("taper", optional_angle_value(r.taper.as_ref(), doc)),
        ("twist", optional_angle_value(r.twist.as_ref(), doc)),
    ])
}

fn sweep_path_tags(
    sketch_id: u64,
    path: &[crate::feature::sketch_prism::SketchDirectedCurve],
) -> Vec<String> {
    path.iter()
        .map(|p| format!("sketch:{sketch_id}/entity/{}", p.curve.0))
        .collect()
}

fn sweep_orientation_label(orient: SketchSweepOrientation) -> &'static str {
    if orient == SketchSweepOrientation::Fixed {
        FIXED
    } else {
        FOLLOW_PATH
    }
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
    let orient = args.and_then(|v| v["orientation"].as_str());
    let boolean = args.and_then(|v| v["boolean"].as_str());
    let (twist, taper) = (scalar_f64_at(req, 0), scalar_f64_at(req, 1));
    require_sweep_edit_input(req, orient, boolean, twist, taper)?;
    let updated = apply_sweep_orientation(d.as_ref().clone(), orient)?;
    let updated = apply_sweep_drivers(updated, orient, twist, taper)?;
    let updated = apply_sweep_boolean(doc, eval, updated, args, boolean)?;
    Ok(PartFeatureDefinition::SketchSweep(Box::new(updated)))
}

fn require_sweep_edit_input(
    req: &EditFeatureArgs,
    orient_arg: Option<&str>,
    bool_arg: Option<&str>,
    twist: Option<f64>,
    taper: Option<f64>,
) -> Result<(), DomainError> {
    if orient_arg.is_none() && bool_arg.is_none() && twist.is_none() && taper.is_none() {
        let got = format!("edit sweep scalars={:?} args={:?}", req.scalars, req.args.0);
        return Err(wire_err(
            got,
            "twist/taper scalar, orientation, or boolean arg",
        ));
    }
    Ok(())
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
    recipe.version = recipe.canonical_version();
    SketchSweepDefinition::from_recipe(recipe).map_err(|e| wire_err("edit sweep", e))
}

fn apply_sweep_drivers(
    mut def: SketchSweepDefinition,
    orient_arg: Option<&str>,
    twist: Option<f64>,
    taper: Option<f64>,
) -> Result<SketchSweepDefinition, DomainError> {
    if def.recipe().orientation == SketchSweepOrientation::Fixed {
        return reject_fixed_drivers(def, orient_arg, twist, taper);
    }
    if let Some(deg) = twist {
        let ang = DatumAngle::constant(deg.to_radians()).map_err(|e| wire_err("edit sweep", e))?;
        def = def.with_twist(ang).map_err(|e| wire_err("edit sweep", e))?;
    }
    apply_sweep_taper(def, taper)
}

fn reject_fixed_drivers(
    def: SketchSweepDefinition,
    orient_arg: Option<&str>,
    twist: Option<f64>,
    taper: Option<f64>,
) -> Result<SketchSweepDefinition, DomainError> {
    let nonzero = twist.is_some_and(|v| v != 0.0) || taper.is_some_and(|v| v != 0.0);
    if orient_arg.is_none() && nonzero {
        return Err(wire_err(
            format!("edit sweep twist={twist:?} taper={taper:?}"),
            "Fixed orientation does not take non-zero twist or taper",
        ));
    }
    Ok(def)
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
        recipe.version = recipe.canonical_version();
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
    if mode == NEW_SOLID {
        return Ok(def.without_boolean_target());
    }
    let key = sweep_target_body(doc, eval, &def, args)?;
    apply_sweep_boolean_mode(def, mode, key)
}

fn apply_sweep_boolean_mode(
    def: SketchSweepDefinition,
    mode: &str,
    key: Vec<u8>,
) -> Result<SketchSweepDefinition, DomainError> {
    let res = match mode {
        "Join" => def.with_join_target(key),
        "Cut" => def.with_boolean_target(PrismBoolean::Cut, key),
        "Intersect" => def.with_boolean_target(PrismBoolean::Intersect, key),
        other => {
            return Err(wire_err(
                format!("edit sweep boolean {other:?}"),
                "New Solid, Join, Cut, or Intersect",
            ));
        }
    };
    res.map_err(|e| wire_err("edit sweep boolean", e))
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
