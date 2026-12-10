// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Split` (alias `"SPL"`) (#3918).

use crate::{
    feature::{
        FeatureId,
        split::{SplitDefinition, SplitKeepSide, SplitMode, SplitRecipe, SplitTarget, SplitTool},
    },
    features::spec::prelude::*,
};
use oblikovati_sketch::{DocumentSketchId, SketchEntityId};

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "target",
        label: "Body / Faces",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "mode",
        label: "Method",
        options: &["SplitFace", "SplitSolid"],
        default_selected: "SplitSolid",
        radio: true,
    },
    FieldBlueprint::Choice {
        id: "keep_side",
        label: "Keep Side",
        options: &["Both", "SideA", "SideB"],
        default_selected: "Both",
        radio: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "split",
    title: "Split",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(
    "Modify.Split",
    "Split",
    "SPL",
    "SPLITPART",
    &["SP"],
    "SPLITPART (body) [SplitFace|SplitSolid] [Both|SideA|SideB]",
    "Select splitting tool and target solid or faces",
    &["SplitFace", "SplitSolid", "Both", "SideA", "SideB"],
    LARGE_ICON_BUTTON,
    SECTIONS,
    None,
    false,
    hydrate_edit,
    scalars,
    apply_edit,
);

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    force_solid: bool,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let body = resolve_body_key(doc, eval, v)?;
    let mode = if force_solid {
        SplitMode::Solid
    } else {
        parse_mode(v)?
    };
    let tool = parse_tool(v)?;
    let faces = decode_ref_keys(v, "faceKeys", "faceRefs")?;
    let target = match mode {
        SplitMode::Solid => SplitTarget::Solid { body },
        SplitMode::Faces if faces.is_empty() => SplitTarget::AllFaces { body },
        SplitMode::Faces => SplitTarget::Faces { body, faces },
    };
    let recipe = SplitRecipe {
        version: 1,
        mode,
        tool,
        target,
        keep_side: parse_keep_side(v.get("keepSide").and_then(Value::as_str))?,
    };
    let def = SplitDefinition::from_recipe(recipe).map_err(|e| wire_err("split", e))?;
    Ok((
        json_name(v, "Split"),
        PartFeatureDefinition::Split(Box::new(def)),
    ))
}

fn parse_mode(v: &Value) -> Result<SplitMode, DomainError> {
    match v
        .get("mode")
        .and_then(Value::as_str)
        .unwrap_or("solid")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "" | "solid" | "splitsolid" => Ok(SplitMode::Solid),
        "faces" | "face" | "splitface" => Ok(SplitMode::Faces),
        other => Err(wire_err(format!("split mode {other:?}"), "faces or solid")),
    }
}

fn parse_tool(v: &Value) -> Result<SplitTool, DomainError> {
    if let Some(wp) = json_u64(v, "workPlane") {
        return Ok(SplitTool::WorkPlane(FeatureId(wp)));
    }
    if let (Some(sk), Some(ent)) = (json_u64(v, "sketch"), json_u64(v, "entity")) {
        return Ok(SplitTool::SketchCurve {
            sketch: DocumentSketchId(sk),
            entity: SketchEntityId(ent),
        });
    }
    let raw = v.get("plane").and_then(Value::as_str).unwrap_or("xy");
    Ok(SplitTool::OriginPlane(parse_hole_origin_plane(
        raw,
        "split plane",
    )?))
}

fn parse_keep_side(raw: Option<&str>) -> Result<SplitKeepSide, DomainError> {
    match raw.unwrap_or("both").trim().to_ascii_lowercase().as_str() {
        "" | "both" => Ok(SplitKeepSide::Both),
        "sidea" | "side_a" | "a" => Ok(SplitKeepSide::SideA),
        "sideb" | "side_b" | "b" => Ok(SplitKeepSide::SideB),
        other => Err(wire_err(
            format!("split keepSide {other:?}"),
            "both, sideA, or sideB",
        )),
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, _params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::Split(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let mode = match r.mode {
        SplitMode::Faces => "SplitFace",
        SplitMode::Solid => "SplitSolid",
    };
    let keep = match r.keep_side {
        SplitKeepSide::Both => "Both",
        SplitKeepSide::SideA => "SideA",
        SplitKeepSide::SideB => "SideB",
    };
    panel_map([
        ("target", sel_val(vec!["body:target".into()])),
        ("mode", PanelValue::Choice(mode.into())),
        ("keep_side", PanelValue::Choice(keep.into())),
    ])
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Split(d) = def else {
        return Vec::new();
    };
    let code = match d.recipe().keep_side {
        SplitKeepSide::Both => 0.0,
        SplitKeepSide::SideA => 1.0,
        SplitKeepSide::SideB => 2.0,
    };
    vec![scalar_int(0, "Keep Side", code)]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Split(d) = def else {
        return Err(wire_err("edit split", "Split definition"));
    };
    let mut recipe = d.recipe().clone();
    if let Some(side) = req
        .args
        .0
        .as_ref()
        .and_then(|v| v.get("keepSide"))
        .and_then(Value::as_str)
    {
        recipe.keep_side = parse_keep_side(Some(side))?;
    } else if let Some(code) = scalar_f64_at(req, 0) {
        recipe.keep_side = match code.round() as i64 {
            1 => SplitKeepSide::SideA,
            2 => SplitKeepSide::SideB,
            _ => SplitKeepSide::Both,
        };
    }
    let updated = SplitDefinition::from_recipe(recipe).map_err(|e| wire_err("edit split", e))?;
    Ok(PartFeatureDefinition::Split(Box::new(updated)))
}
