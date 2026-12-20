// SPDX-License-Identifier: GPL-2.0-only
//! Pattern, block, text, equation-curve, project-geometry, and dimension panel commits (#4306).

use super::{
    DesktopRuntime,
    sketch_panel_commit::{PanelReader, call_host_json, call_host_raw},
    sketch_panel_commit_ops::ensure_curve_ids,
};
use oblikovati_api::wire::*;
use oblikovati_gui::SketchPanelKind;
use oblikovati_workspace::DocumentFiles;

pub(super) fn commit_advanced<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    kind: SketchPanelKind,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    match kind {
        SketchPanelKind::RectangularPattern => commit_rect_pattern(rt, sk, r),
        SketchPanelKind::CircularPattern => commit_circ_pattern(rt, sk, r),
        SketchPanelKind::CreateBlock => commit_create_block(rt, sk, r),
        SketchPanelKind::PlaceBlock => commit_place_block(rt, sk, picks, r),
        SketchPanelKind::Text => commit_text(rt, sk, picks, r),
        SketchPanelKind::EquationCurve => commit_equation_curve(rt, sk, r),
        SketchPanelKind::ProjectGeometry => commit_project_geometry(rt, sk, r),
        SketchPanelKind::DimensionProperties => commit_dimension_props(rt, sk, r),
        _ => Ok(()),
    }
}

fn commit_rect_pattern<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let ids = ensure_curve_ids(rt, sk)?;
    call_host_json(
        rt,
        METHOD_SKETCH_ADD_PATTERN,
        &AddSketchPatternArgs {
            sketch_index: sk,
            kind: "rectangular".into(),
            entities: Some(ids),
            count1: r.i64_val("count1", 2).max(1),
            count2: 1,
            spacing1: r.str_val("spacing1", "10 mm"),
            ..Default::default()
        },
    )
}

fn commit_circ_pattern<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let ids = ensure_curve_ids(rt, sk)?;
    let angle_rad = r.rad_val("angle", std::f64::consts::TAU)?;
    let args = AddSketchPatternArgs {
        sketch_index: sk,
        kind: "circular".into(),
        entities: Some(ids),
        count: r.i64_val("count", 6).max(1),
        angle: format!("{angle_rad} rad"),
        ..Default::default()
    };
    call_host_json(rt, METHOD_SKETCH_ADD_PATTERN, &args)
}

fn commit_create_block<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let ids = ensure_curve_ids(rt, sk).unwrap_or_default();
    call_host_json(
        rt,
        METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
        &CreateBlockDefinitionArgs {
            name: r.str_val("name", "Block1"),
            source_sketch_index: if ids.is_empty() { 0 } else { sk },
            entity_refs: (!ids.is_empty()).then_some(ids),
        },
    )
}

fn commit_place_block<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let def = r.str_val("definition", "Block1");
    let rotation_rad = r.rad_val("rotation", 0.0)?;
    seed_block_definition(rt, &def);
    let args = AddSketchBlockArgs {
        sketch_index: sk,
        definition: def,
        position: Some(picks.first().copied().unwrap_or([0.0, 0.0]).to_vec()),
        rotation_angle: format!("{rotation_rad} rad"),
        scale: r.f64_val("scale", 1.0),
    };
    call_host_json(rt, METHOD_SKETCH_ADD_BLOCK_INSTANCE, &args)
}

fn seed_block_definition<F: DocumentFiles>(rt: &mut DesktopRuntime<F>, name: &str) {
    let seed = CreateBlockDefinitionArgs {
        name: name.to_owned(),
        source_sketch_index: 0,
        entity_refs: None,
    };
    let _ = call_host_json(rt, METHOD_SKETCH_BLOCK_DEFINITION_CREATE, &seed);
}

fn commit_text<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    picks: &[[f64; 2]],
    r: &PanelReader<'_>,
) -> Result<(), String> {
    call_host_json(
        rt,
        METHOD_SKETCH_ADD_TEXT,
        &AddTextArgs {
            sketch_index: sk,
            anchor: Some(picks.first().copied().unwrap_or([0.0, 0.0]).to_vec()),
            text: r.str_val("content", "Label"),
            height: r.str_val("height", "5 mm"),
            ..Default::default()
        },
    )
}

fn commit_equation_curve<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let (t0, t1) = parse_domain(&r.str_val("domain", "0..1"));
    let args = AddSketchEntityArgs {
        sketch_index: sk,
        kind: "equationCurve".into(),
        variant: "parametric".into(),
        x_expr: r.str_val("x_expr", "t"),
        y_expr: r.str_val("y_expr", "t * t"),
        t0,
        t1,
        ..Default::default()
    };
    call_host_json(rt, METHOD_SKETCH_ADD_ENTITY, &args)
}

fn commit_project_geometry<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let list = parse_project_refs(&r.str_val("refs", "origin"));
    call_host_json(
        rt,
        METHOD_SKETCH_PROJECT,
        &ProjectGeometryArgs {
            sketch_index: sk,
            refs: Some(list),
            ..Default::default()
        },
    )
}

fn parse_project_refs(raw: &str) -> Vec<String> {
    let refs: Vec<String> = raw
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    if refs.is_empty() {
        vec!["origin".into()]
    } else {
        refs
    }
}

fn commit_dimension_props<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    r: &PanelReader<'_>,
) -> Result<(), String> {
    let expr = r.str_val("expression", "10 mm");
    let driven = r.bool_val("driven", false);
    if has_sketch_dimensions(rt, sk) {
        return drive_first_sketch_dimension(rt, sk, expr, driven);
    }
    let ids = ensure_curve_ids(rt, sk)?;
    call_host_json(
        rt,
        METHOD_SKETCH_ADD_DIMENSION,
        &new_dim_args(sk, ids[0], expr, driven),
    )
}

fn new_dim_args(sk: i64, entity_id: u64, expression: String, driven: bool) -> AddDimensionArgs {
    AddDimensionArgs {
        sketch_index: sk,
        kind: "distance".into(),
        entities: Some(vec![entity_id]),
        expression,
        driven,
        ..Default::default()
    }
}

fn drive_first_sketch_dimension<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sk: i64,
    expr: String,
    driven: bool,
) -> Result<(), String> {
    call_host_json(
        rt,
        METHOD_SKETCH_DRIVE_DIMENSION,
        &DriveDimensionArgs {
            sketch_index: sk,
            dimension_index: 0,
            expression: if driven { String::new() } else { expr },
            set_driven: true,
            driven,
            ..Default::default()
        },
    )
}

fn has_sketch_dimensions<F: DocumentFiles>(rt: &mut DesktopRuntime<F>, sk: i64) -> bool {
    let Ok(raw) = call_host_raw(
        rt,
        METHOD_SKETCH_DIMENSIONS,
        &SketchArgs { sketch_index: sk },
    ) else {
        return false;
    };
    serde_json::from_slice::<ListDimensionsResult>(&raw)
        .ok()
        .and_then(|r| r.dimensions)
        .is_some_and(|d| !d.is_empty())
}

fn parse_domain(raw: &str) -> (f64, f64) {
    if let Some((a, b)) = raw.split_once("..") {
        let t0 = a.trim().parse::<f64>().unwrap_or(0.0);
        let t1 = b.trim().parse::<f64>().unwrap_or(1.0);
        if t1 > t0 {
            return (t0, t1);
        }
    }
    (0.0, 1.0)
}
