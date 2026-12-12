// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Split` (alias `"SPL"`) (#3918).

use crate::{
    feature::split::{
        SplitDefinition, SplitKeepSide, SplitMode, SplitRecipe, SplitTarget, SplitTool,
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

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.Split",
    label: "Split",
    alias: "SPL",
    primary_word: "SPLITPART",
    aliases: &["SP"],
    syntax: "SPLITPART (body) [SplitFace|SplitSolid] [Both|SideA|SideB]",
    prompt: "Select splitting tool and target solid or faces",
    options: &["SplitFace", "SplitSolid", "Both", "SideA", "SideB"],
    button_style: LARGE_ICON_BUTTON,
    sections: SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
});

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
    let recipe = SplitRecipe {
        version: 1,
        mode,
        tool: parse_tool(doc, v)?,
        target: build_split_target(mode, body, decode_ref_keys(v, "faceKeys", "faceRefs")?),
        keep_side: parse_keep_side(v.get("keepSide").and_then(Value::as_str))?,
    };
    let def = SplitDefinition::from_recipe(recipe).map_err(|e| wire_err("split", e))?;
    Ok((
        json_name(v, "Split"),
        PartFeatureDefinition::Split(Box::new(def)),
    ))
}

fn build_split_target(mode: SplitMode, body: Vec<u8>, faces: Vec<Vec<u8>>) -> SplitTarget {
    match mode {
        SplitMode::Solid => SplitTarget::Solid { body },
        SplitMode::Faces if faces.is_empty() => SplitTarget::AllFaces { body },
        SplitMode::Faces => SplitTarget::Faces { body, faces },
    }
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

fn parse_tool(doc: &PartDocument, v: &Value) -> Result<SplitTool, DomainError> {
    if let Some(wp) = json_u64(v, "workPlane").or_else(|| json_u64(v, "plane")) {
        let id = resolve_work_plane_id(doc, wp, "split workPlane")?;
        return Ok(SplitTool::WorkPlane(id));
    }
    if let (Some(sk), Some(ent)) = (json_u64(v, "sketch"), json_u64(v, "entity")) {
        return Ok(SplitTool::SketchCurve {
            sketch: DocumentSketchId(sk),
            entity: SketchEntityId(ent),
        });
    }
    let raw = v.get("workPlaneRef").or_else(|| v.get("plane"));
    let name = raw.and_then(Value::as_str).unwrap_or("xy");
    match resolve_origin_or_work_plane(doc, name, "split plane")? {
        ResolvedPlaneRef::Origin(origin) => Ok(SplitTool::OriginPlane(origin)),
        ResolvedPlaneRef::WorkPlane(id) => Ok(SplitTool::WorkPlane(id)),
    }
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
    if let Some(keep_side) = parse_edit_keep_side(req)? {
        recipe.keep_side = keep_side;
    }
    let updated = SplitDefinition::from_recipe(recipe).map_err(|e| wire_err("edit split", e))?;
    Ok(PartFeatureDefinition::Split(Box::new(updated)))
}

fn parse_edit_keep_side(req: &EditFeatureArgs) -> Result<Option<SplitKeepSide>, DomainError> {
    if let Some(side) = req
        .args
        .0
        .as_ref()
        .and_then(|v| v.get("keepSide"))
        .and_then(Value::as_str)
    {
        return parse_keep_side(Some(side)).map(Some);
    }
    Ok(scalar_f64_at(req, 0).map(|code| match code.round() as i64 {
        1 => SplitKeepSide::SideA,
        2 => SplitKeepSide::SideB,
        _ => SplitKeepSide::Both,
    }))
}
