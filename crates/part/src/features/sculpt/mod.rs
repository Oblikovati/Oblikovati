// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Sculpt` (alias `"SCL"`) (#3918).

use crate::{
    feature::sculpt::{
        SculptDefinition, SculptOperation, SculptRecipe, SculptSurfaceSelection, SculptSurfaceSide,
    },
    features::spec::prelude::*,
};

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "surfaces",
        label: "Surfaces",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Choice {
        id: "operation",
        label: "Operation",
        options: &["Fill", "Remove", "NewSolid"],
        default_selected: "Fill",
        radio: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "sculpt",
    title: "Sculpt",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(
    "Modify.Sculpt",
    "Sculpt",
    "SCL",
    "SCULPT",
    &[],
    "SCULPT (surfaces) [Fill|Remove|NewSolid]",
    "Select bounding surfaces for sculpt operation",
    &["Fill", "Remove", "NewSolid"],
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
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let operation = parse_operation(v.get("operation").and_then(Value::as_str))?;
    let surfaces = decode_surfaces(v)?;
    let target_solid = if operation.requires_solid() {
        Some(match decode_opt_key(v, "targetBodyKey", "targetBodyRef")? {
            Some(key) => key,
            None => resolve_body_key(doc, eval, v)?,
        })
    } else {
        None
    };
    let recipe = SculptRecipe {
        version: 1,
        operation,
        surfaces,
        target_solid,
    };
    let def = SculptDefinition::from_recipe(recipe).map_err(|e| wire_err("sculpt", e))?;
    Ok((
        json_name(v, "Sculpt"),
        PartFeatureDefinition::Sculpt(Box::new(def)),
    ))
}

fn parse_operation(raw: Option<&str>) -> Result<SculptOperation, DomainError> {
    match raw.unwrap_or("fill").trim().to_ascii_lowercase().as_str() {
        "" | "fill" => Ok(SculptOperation::Fill),
        "remove" => Ok(SculptOperation::Remove),
        "newsolid" | "new_solid" | "newbody" => Ok(SculptOperation::NewSolid),
        other => Err(wire_err(
            format!("sculpt operation {other:?}"),
            "fill, remove, or newSolid",
        )),
    }
}

fn parse_side(raw: Option<&str>) -> Result<SculptSurfaceSide, DomainError> {
    match raw
        .unwrap_or("direction1")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "" | "direction1" | "dir1" => Ok(SculptSurfaceSide::Direction1),
        "direction2" | "dir2" => Ok(SculptSurfaceSide::Direction2),
        "both" => Ok(SculptSurfaceSide::Both),
        other => Err(wire_err(
            format!("sculpt side {other:?}"),
            "direction1, direction2, or both",
        )),
    }
}

fn decode_surfaces(v: &Value) -> Result<Vec<SculptSurfaceSelection>, DomainError> {
    if let Some(arr) = v.get("surfaces").and_then(Value::as_array) {
        let mut out = Vec::with_capacity(arr.len());
        for entry in arr {
            let body = decode_opt_key(entry, "bodyKey", "bodyRef")?
                .ok_or_else(|| wire_err("surfaces.bodyKey", "surface body reference key"))?;
            let side = parse_side(entry.get("side").and_then(Value::as_str))?;
            out.push(SculptSurfaceSelection { body, side });
        }
        return Ok(out);
    }
    let keys = decode_ref_keys(v, "surfaceBodyKeys", "surfaceBodyRefs")?;
    let side = parse_side(v.get("side").and_then(Value::as_str))?;
    Ok(keys
        .into_iter()
        .map(|body| SculptSurfaceSelection { body, side })
        .collect())
}

fn hydrate_edit(def: &PartFeatureDefinition, _params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::Sculpt(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let op = match r.operation {
        SculptOperation::Fill => "Fill",
        SculptOperation::Remove => "Remove",
        SculptOperation::NewSolid => "NewSolid",
    };
    panel_map([
        (
            "surfaces",
            sel_val(vec![format!("{} surface(s)", r.surfaces.len())]),
        ),
        ("operation", PanelValue::Choice(op.into())),
    ])
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Sculpt(d) = def else {
        return Vec::new();
    };
    let code = d.recipe().surfaces.first().map_or(0.0, |s| match s.side {
        SculptSurfaceSide::Direction1 => 0.0,
        SculptSurfaceSide::Direction2 => 1.0,
        SculptSurfaceSide::Both => 2.0,
    });
    vec![scalar_int(0, "Surface Side", code)]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Sculpt(d) = def else {
        return Err(wire_err("edit sculpt", "Sculpt definition"));
    };
    let mut recipe = d.recipe().clone();
    if let Some(side_raw) = req
        .args
        .0
        .as_ref()
        .and_then(|v| v.get("side"))
        .and_then(Value::as_str)
    {
        let side = parse_side(Some(side_raw))?;
        if let Some(first) = recipe.surfaces.first_mut() {
            first.side = side;
        }
    } else if let Some(code) = scalar_f64_at(req, 0) {
        let side = match code.round() as i64 {
            1 => SculptSurfaceSide::Direction2,
            2 => SculptSurfaceSide::Both,
            _ => SculptSurfaceSide::Direction1,
        };
        if let Some(first) = recipe.surfaces.first_mut() {
            first.side = side;
        }
    }
    let updated = SculptDefinition::from_recipe(recipe).map_err(|e| wire_err("edit sculpt", e))?;
    Ok(PartFeatureDefinition::Sculpt(Box::new(updated)))
}
