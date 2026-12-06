// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for HLR projection, section slicing, shaded sampling, break-view geometry,
//! `DrawingInteractiveTool`, wire error/default branches, and `DrawingCodec` validation.
use crate::{
    DrawingBaseViewDefinition as View, DrawingCodec as Codec, DrawingCommandKind as CmdKind,
    DrawingCommandSlice as Slice, DrawingDocument as Doc, DrawingProjectionService as Proj,
    SavedDrawingLine, SavedDrawingView, SavedDrawingViews, ShadedDrawingTriangle,
    apply_view_breaks,
    codec::DRAWING_VIEWS_SECTION,
    model::{
        DrawingBreakOrientation as BO, DrawingBreakSpec, DrawingBreakStyle as BS,
        DrawingSectionSpec, SectionDepthMode, auxiliary_frame_from_parent_edge,
    },
};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_api::{types::*, wire::*};
use oblikovati_assembly::{
    AssemblyDocument, AssemblyEvaluationService, ComponentSnapshotRegistry, identity_transform,
};
use oblikovati_command_core::{
    CommandSlice, CommandToken as Tok, FeatureSlice, PanelValue as PV, Surface, ToolLaunchMode,
    ToolPick, ToolStepOutcome, parse_coord,
};
use oblikovati_foundation::{DatumFeatureId, DocumentId, DocumentKind, DomainError, FeatureId};
use oblikovati_part::{EvaluatedPart, PartDocument, PartEvaluationService, PartFeatureSlice};
use oblikovati_sketch::{Sketch2D, SketchPlane, SketchPlaneOptions};
use oblikovati_storage::RawDocumentPackage;
use serde_json::{Value, json};
use std::sync::Arc;

const ALL_ORIENTS: [BaseViewOrientation; 7] = [
    BASE_VIEW_FRONT,
    BASE_VIEW_BACK,
    BASE_VIEW_TOP,
    BASE_VIEW_BOTTOM,
    BASE_VIEW_RIGHT,
    BASE_VIEW_LEFT,
    BASE_VIEW_ISO,
];

fn add_feat(p: &mut PartDocument, ev: &mut PartEvaluationService, kind: &str, v: Value) -> u64 {
    let req = json!({"kind": kind, "args": v}).to_string();
    let resp = PartFeatureSlice::dispatch_wire(p, ev, METHOD_FEATURES_ADD, &req).unwrap();
    serde_json::from_str::<FeatureInfo>(&resp).unwrap().id
}
fn add_box(p: &mut PartDocument, ev: &mut PartEvaluationService, id: u64, b: [f64; 6]) -> u64 {
    let ([z, x0, y0, w, h, d], o) = (b, SketchPlaneOptions::default());
    let plane = SketchPlane::new([0., 0., z], [1., 0., 0.], [0., 1., 0.], o).unwrap();
    let [p1, p2, p3, p4, l1, l2, l3, l4] = std::array::from_fn(|k| id + k as u64);
    let raw = json!({
        "version": 5, "circles": [], "arcs": [], "constraints": [],
        "construction_curves": [], "centerlines": [], "dimension_placements": [],
        "entity_order": [p1, p2, p3, p4, l1, l2, l3, l4],
        "points": [
            {"id": p1, "position": [x0, y0]}, {"id": p2, "position": [x0 + w, y0]},
            {"id": p3, "position": [x0 + w, y0 + h]}, {"id": p4, "position": [x0, y0 + h]}
        ],
        "lines": [
            {"id": l1, "endpoints": [p1, p2]}, {"id": l2, "endpoints": [p2, p3]},
            {"id": l3, "endpoints": [p3, p4]}, {"id": l4, "endpoints": [p4, p1]}
        ]
    });
    let sk_2d = Sketch2D::from_recipe(&serde_json::from_value(raw).unwrap()).unwrap();
    let sk = p.add_sketch(&format!("S{id}"), plane, sk_2d).unwrap();
    let ext = json!({"sketch": sk.0, "distance": d});
    add_feat(p, ev, featureargs::KIND_EXTRUDE, ext)
}
fn build_two_box_part() -> EvaluatedPart {
    let mut part = PartDocument::new(DocumentId::new(801).unwrap(), "TwoBox");
    let mut ev = PartEvaluationService::new();
    add_box(&mut part, &mut ev, 10, [0., 0., 0., 4., 3., 2.]);
    add_box(&mut part, &mut ev, 30, [0.5, 1., 3.5, 2., 1.5, 1.]);
    ev.evaluate(&mut part).unwrap()
}
fn build_unhealthy_part() -> EvaluatedPart {
    let mut part = PartDocument::new(DocumentId::new(802).unwrap(), "BadPart");
    let mut ev = PartEvaluationService::new();
    let bid = add_box(&mut part, &mut ev, 50, [0., 0., 0., 4., 3., 2.]);
    let e1 = ev.evaluate(&mut part).unwrap();
    let bk = STANDARD.encode(e1.body_reference_key(DatumFeatureId(bid)).unwrap());
    let hit = e1
        .pick_edge([4., 1.5, 10.], [0., 0., -1.], 0.05)
        .unwrap()
        .unwrap();
    let fp = json!({"bodyKey": bk, "edgeKeys": [STANDARD.encode(hit.key)], "radius": 50.});
    add_feat(&mut part, &mut ev, featureargs::KIND_FILLET, fp);
    ev.evaluate(&mut part).unwrap()
}
fn box_tris() -> Vec<[[f64; 3]; 3]> {
    let v = |i: usize| {
        [
            [-2., 2.][i & 1],
            [-1.5, 1.5][(i >> 1) & 1],
            [-1., 1.][(i >> 2) & 1],
        ]
    };
    let q = [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ];
    q.into_iter()
        .flat_map(|[a, b, c, d]| [[v(a), v(b), v(c)], [v(a), v(c), v(d)]])
        .collect()
}
fn sec(dist: Option<f64>, rev: bool, slice: bool) -> DrawingSectionSpec {
    let j =
        json!({"identifier": "A", "sketchName": "SecSk", "linePointsMm": [[0., -25.], [0., 25.]]});
    let mut s: DrawingSectionSpec = serde_json::from_value(j).unwrap();
    if let Some(d) = dist {
        (s.depth_mode, s.depth_distance_mm) = (SectionDepthMode::Distance, d);
    }
    (s.reversed, s.include_slice, s.slice_whole_part) = (rev, slice, slice);
    s
}
fn brk(style: BS, orient: BO, span: [f64; 2], symbols: u8) -> DrawingBreakSpec {
    let j = json!({"name": "B", "startOffsetMm": span[0], "endOffsetMm": span[1], "gapMm": 4.});
    let mut b: DrawingBreakSpec = serde_json::from_value(j).unwrap();
    (b.style, b.orientation, b.symbols) = (style, orient, symbols);
    b
}

fn line(pts: &[[f64; 2]], hidden: bool) -> SavedDrawingLine {
    SavedDrawingLine {
        points: pts.to_vec(),
        hidden,
    }
}
fn wire(doc: &mut Doc, method: &str, body: &str) -> Result<String, DomainError> {
    Slice::dispatch_wire(doc, None, method, body)
}
fn is_rej(o: ToolStepOutcome) -> bool {
    matches!(o, ToolStepOutcome::Rejected { .. })
}
fn is_cont(o: ToolStepOutcome) -> bool {
    matches!(o, ToolStepOutcome::Continue { .. })
}

#[test]
#[allow(clippy::arc_with_non_send_sync)]
fn projection_errors_orientations_rotations_styles_and_aux() {
    let part = build_two_box_part();
    let bad_part = build_unhealthy_part();
    let base = View::new("V", BASE_VIEW_FRONT, 1., [150., 120.]).unwrap();
    assert!(Proj::project_part(&base, &bad_part).is_err());

    let mut bv = base.clone();
    bv.scale = 0.;
    assert!(Proj::project_part(&bv, &part).is_err());
    (bv.scale, bv.center_x_mm) = (1., f64::NAN);
    assert!(Proj::project_part(&bv, &part).is_err());
    (bv.center_x_mm, bv.rotation_deg) = (150., f64::INFINITY);
    assert!(Proj::project_part(&bv, &part).is_err());
    (bv.rotation_deg, bv.orientation) = (0., BaseViewOrientation(999));
    assert!(Proj::project_part(&bv, &part).is_err());
    (bv.orientation, bv.style) = (BASE_VIEW_FRONT, DrawingViewStyle(999));
    assert!(Proj::project_part(&bv, &part).is_err());

    let empty_doc = AssemblyDocument::new(DocumentId::new(810).unwrap(), "EmptyAsm");
    let mut asm_ev = AssemblyEvaluationService::new();
    let reg0 = ComponentSnapshotRegistry::new();
    let empty_asm = asm_ev.evaluate_full(&empty_doc, &reg0).unwrap();
    assert!(Proj::project_assembly(&base, &empty_asm).is_err());

    for o in ALL_ORIENTS {
        let v = View::new("O", o, 1., [150., 120.]).unwrap();
        let out = Proj::project_part(&v, &part).unwrap();
        assert!(out.visible_count > 0 && !out.lines.is_empty());
    }

    let mut aux = base.clone();
    let frame = auxiliary_frame_from_parent_edge(BASE_VIEW_FRONT, [1., 1.], 1.).unwrap();
    aux.auxiliary_frame = Some(frame);
    assert!(Proj::project_part(&aux, &part).unwrap().visible_count > 0);

    let pts: Vec<[f64; 2]> = [0., 90., 180., 270., 35.]
        .into_iter()
        .map(|deg| {
            let mut v = base.clone();
            v.rotation_deg = deg;
            Proj::project_part(&v, &part).unwrap().lines[0].points[0]
        })
        .collect();
    assert!(pts[0] != pts[1] && pts[0] != pts[4]);

    let styles = [
        (WIREFRAME_VIEW_STYLE, true, false),
        (SHADED_VIEW_STYLE, false, false),
        (HIDDEN_LINE_REMOVED_VIEW_STYLE, false, false),
        (HIDDEN_LINE_VIEW_STYLE, true, true),
        (SHADED_HIDDEN_LINE_VIEW_STYLE, true, true),
        (FROM_BASE_VIEW_STYLE, true, true),
    ];
    for (st, has_hid, hid_flag) in styles {
        let mut v = base.clone();
        v.style = st;
        let out = Proj::project_part(&v, &part).unwrap();
        assert!(out.hidden_count > 0);
        let ok = if has_hid {
            out.lines.iter().any(|l| l.hidden) == hid_flag
        } else {
            out.lines.iter().all(|l| !l.hidden)
        };
        assert!(ok);
    }

    let spec = sec(None, false, false);
    let sp = Proj::project_section_part(&base, 1., &spec, HIDDEN_LINE_VIEW_STYLE, &part).unwrap();
    assert!(!sp.lines.is_empty());
    let mut asm_doc = AssemblyDocument::new(DocumentId::new(811).unwrap(), "OneAsm");
    asm_doc
        .place_occurrence("P1", "box.opd", identity_transform())
        .unwrap();
    let mut reg = ComponentSnapshotRegistry::new();
    reg.insert_part("box.opd", Arc::new(part));
    let eval_asm = asm_ev.evaluate_full(&asm_doc, &reg).unwrap();
    let sa = Proj::project_section_assembly(&base, 1., &spec, HIDDEN_LINE_VIEW_STYLE, &eval_asm);
    assert!(!sa.unwrap().lines.is_empty());
}

#[test]
fn section_shaded_and_break_view_geometry() {
    let tris = box_tris();
    let mut view = View::new("Sec", BASE_VIEW_FRONT, 1., [200., 140.]).unwrap();
    let full = sec(None, false, false);
    let emp =
        Proj::project_section_from_meshes(&view, 1., &full, HIDDEN_LINE_VIEW_STYLE, &[]).unwrap();
    assert!(emp.lines.is_empty() && emp.shaded_triangles.is_empty() && emp.max_depth_mm == 0.);

    let cases = [
        (sec(None, false, false), HIDDEN_LINE_VIEW_STYLE),
        (sec(Some(8.), true, false), HIDDEN_LINE_REMOVED_VIEW_STYLE),
        (sec(None, false, false), WIREFRAME_VIEW_STYLE),
        (sec(None, false, false), SHADED_VIEW_STYLE),
        (sec(None, false, true), HIDDEN_LINE_VIEW_STYLE),
    ];
    for (spec, st) in cases {
        view.rotation_deg = 25.;
        let out = Proj::project_section_from_meshes(&view, 1., &spec, st, &tris).unwrap();
        assert!(!out.lines.is_empty());
        assert!(!(spec.include_slice && spec.slice_whole_part) || out.shaded_triangles.is_empty());
    }

    assert!(
        Proj::sample_shaded_from_meshes(&view, &[])
            .unwrap()
            .is_empty()
    );
    for o in ALL_ORIENTS {
        let mut sv = View::new("S", o, 1., [100., 100.]).unwrap();
        sv.rotation_deg = 45.;
        let sampled = Proj::sample_shaded_from_meshes(&sv, &tris).unwrap();
        assert!(!sampled.is_empty() && sampled.iter().all(|t| (0.4..=1.).contains(&t.shade)));
    }
    let mut aux_v = view.clone();
    let fr = auxiliary_frame_from_parent_edge(BASE_VIEW_FRONT, [1., 0.5], -1.).unwrap();
    aux_v.auxiliary_frame = Some(fr);
    assert!(
        !Proj::sample_shaded_from_meshes(&aux_v, &tris)
            .unwrap()
            .is_empty()
    );
    let mut bad_o = view;
    bad_o.orientation = BaseViewOrientation(999);
    assert!(Proj::sample_shaded_from_meshes(&bad_o, &tris).is_err());

    let (mut el, mut es) = (Vec::new(), Vec::new());
    let deg = brk(BS::Rectangular, BO::Horizontal, [10., 5.], 1);
    assert!(
        apply_view_breaks([200., 150.], std::slice::from_ref(&deg), &mut el, &mut es).is_empty()
    );

    let mut lines = vec![
        line(
            &[
                [140., 140.],
                [260., 140.],
                [260., 160.],
                [140., 160.],
                [140., 140.],
            ],
            false,
        ),
        line(&[[150., 145.], [250., 155.]], true),
    ];
    let tri = ShadedDrawingTriangle {
        points: [[140., 140.], [260., 140.], [200., 160.]],
        shade: 0.75,
    };
    let mut shaded = vec![tri];
    let hb = brk(BS::Structural, BO::Horizontal, [-20., 20.], 3);
    let b1 = apply_view_breaks([200., 150.], &[deg, hb], &mut lines, &mut shaded);
    assert!(b1.len() == 1 && b1[0].polylines[0].len() == 14);
    assert!(shaded.len() >= 2 && lines.iter().any(|l| l.hidden));

    let vb = brk(BS::Rectangular, BO::Vertical, [-5., 5.], 1);
    let b2 = apply_view_breaks([200., 150.], &[vb], &mut lines, &mut shaded);
    assert!(b2.len() == 1 && !shaded.is_empty());
}

#[test]
fn interactive_tool_rejections_and_slice_errors() {
    let base_sl = Slice::new(CmdKind::BaseView);
    let mode = ToolLaunchMode::Edit {
        target_id: FeatureId::new(1).unwrap(),
    };
    let Surface::Provided(mut tool) = base_sl.start_tool(mode) else {
        unreachable!()
    };
    assert!(tool.command_id() == "Drawing.BaseView" && !tool.prompt().is_empty());
    assert!(!tool.options().is_empty() && tool.dimension_input_focused());
    assert!(tool.panel_spec().title.starts_with("Edit ") && is_rej(tool.on_enter()));
    for (f, val) in [
        ("no_field", PV::Toggle(true)),
        ("scale", PV::Choice("Front".into())),
        ("orientation", PV::Choice("Skew".into())),
    ] {
        assert!(is_rej(tool.on_panel_edit(f, val)));
    }
    assert!(is_cont(
        tool.on_panel_edit("orientation", PV::Choice("Top".into()))
    ));
    for tok in [
        Tok::Value(-2.),
        Tok::Value(f64::NAN),
        Tok::Keyword("BOGUS".into()),
        Tok::Keyword("DONE".into()),
    ] {
        assert!(is_rej(tool.on_command_token(&tok)));
    }
    assert!(is_cont(
        tool.on_command_token(&Tok::Coord(parse_coord("120,80").unwrap()))
    ));
    assert!(matches!(
        tool.on_command_token(&Tok::Keyword("OK".into())),
        ToolStepOutcome::Committed { .. }
    ));
    assert!(matches!(
        tool.on_escape(),
        ToolStepOutcome::Cancelled { .. }
    ));

    let p_sl = Slice::new(CmdKind::ProjectedView);
    let Surface::Provided(mut pt) = p_sl.start_tool(ToolLaunchMode::Create) else {
        unreachable!()
    };
    assert!(!pt.dimension_input_focused());
    assert!(is_cont(
        pt.on_viewport_pick(ToolPick::Point3D([1., 2., 3.]))
    ));
    let ent = ToolPick::Entity {
        id: "v1".into(),
        role: "view".into(),
    };
    assert!(is_cont(pt.on_viewport_pick(ent)));
    assert!(is_cont(pt.on_command_token(&Tok::Value(1.5))));

    let Surface::Provided(codec) = base_sl.codec() else {
        unreachable!()
    };
    assert!((codec.decode)(b"not-json").is_err());
    let doc = Doc::new();
    let mut bad_r = doc.recipe().clone();
    bad_r.sheets.clear();
    let bad_bytes = (codec.encode)(&bad_r).unwrap();
    assert!((codec.decode)(&bad_bytes).is_err());
    let part = build_two_box_part();
    let mut ctx = (&doc, &part);
    let Surface::Provided(res) = base_sl.evaluate(FeatureId::new(2).unwrap(), &bad_r, &mut ctx)
    else {
        unreachable!();
    };
    assert!(res.is_err());
}

#[test]
fn wire_dispatch_errors_defaults_and_codec_tamper() {
    let mut doc = Doc::new();
    assert!(wire(&mut doc, "drawing.unknown", "{}").is_err());
    assert!(wire(&mut doc, METHOD_DRAWING_VIEWS_ADD_BASE, "{bad").is_err());

    doc.set_model_reference("part.opd").unwrap();
    let raw = wire(
        &mut doc,
        METHOD_DRAWING_VIEWS_ADD_BASE,
        r#"{"centerXmm":100,"centerYmm":100}"#,
    )
    .unwrap();
    let added: ViewResult = serde_json::from_str(&raw).unwrap();
    assert!(added.view.name == "VIEW:1" && added.view.scale == 1.);

    for (m, p) in [
        (METHOD_DRAWING_VIEWS_ADD_BASE, r#"{"orientation":"skew"}"#),
        (METHOD_DRAWING_VIEWS_ADD_BASE, r#"{"style":"sketchy"}"#),
        (METHOD_DRAWING_VIEWS_DELETE, r#"{"name":"Nope"}"#),
        (
            METHOD_DRAWING_VIEWS_ROTATE,
            r#"{"name":"Nope","angleDeg":10}"#,
        ),
        (METHOD_DRAWING_VIEWS_SET_LABEL, r#"{"name":"Nope"}"#),
        (METHOD_DRAWING_REMOVE_SHEET, r#"{"name":"Sheet:1"}"#),
        (METHOD_DRAWING_SET_ACTIVE_SHEET, r#"{"name":"Missing"}"#),
        (
            METHOD_DRAWING_SET_TITLE_BLOCK,
            r#"{"sheet":"","location":"center"}"#,
        ),
        (
            METHOD_DRAWING_SET_SHEET_REVISION,
            r#"{"sheet":"","revision":"A\u0000"}"#,
        ),
        (
            METHOD_DRAWING_ADD_DEFAULT_BORDER,
            r#"{"sheet":"","hZones":0,"vZones":3,"hLabelMode":"numeric","vLabelMode":"numeric"}"#,
        ),
        (METHOD_DRAWING_STYLES_SET_STANDARD, r#"{"standard":"jis"}"#),
        (METHOD_DRAWING_ANNOTATIONS_DELETE, r#"{"name":"Missing"}"#),
        (
            METHOD_DRAWING_ANNOTATIONS_ADD_NOTE,
            r#"{"name":"N1","text":"","xmm":10,"ymm":10}"#,
        ),
    ] {
        assert!(wire(&mut doc, m, p).is_err(), "{m}");
    }
    let sh = r#"{"size":"a4","orientation":"portrait"}"#;
    assert!(wire(&mut doc, METHOD_DRAWING_ADD_SHEET, sh).is_ok());

    let part_pkg = RawDocumentPackage::empty(DocumentKind::Part, "WrongKind");
    assert!(Codec::decode(DocumentId::new(1).unwrap(), &part_pkg).is_err());
    let mut bad_pkg = RawDocumentPackage::empty(DocumentKind::Drawing, "BadRecipe");
    let mut bad_map = serde_yaml_ng::Mapping::new();
    bad_map.insert("standard".into(), "BOGUS".into());
    bad_pkg
        .root_mut()
        .insert("model".into(), serde_yaml_ng::Value::Mapping(bad_map));
    assert!(Codec::decode(DocumentId::new(1).unwrap(), &bad_pkg).is_err());

    let plain = Codec::encode(&doc, None).unwrap();
    assert!(Codec::decode_saved_views(&plain, &doc).unwrap().is_none());
    let corrupt = plain.with_stream(DRAWING_VIEWS_SECTION, b":::not yaml:::");
    assert!(Codec::decode_saved_views(&corrupt, &doc).is_err());

    let sv = SavedDrawingView {
        sheet: "Sheet:1".into(),
        view: "VIEW:1".into(),
        lines: vec![line(&[[0., 0.], [10., 10.]], false)],
    };
    let good = SavedDrawingViews {
        version: SavedDrawingViews::VERSION,
        drawing_recipe: doc.recipe().clone(),
        views: vec![sv],
    };
    let (mut v1, mut v2, mut v3, mut v4, mut v5) =
        (good.clone(), good.clone(), good.clone(), good.clone(), good);
    v1.version = 99;
    v2.views.clear();
    v3.views.push(v3.views[0].clone());
    v4.views[0].lines[0].points.truncate(1);
    v5.views[0].lines[0].points[0][0] = f64::NAN;
    assert!(
        [v1, v2, v3, v4, v5]
            .iter()
            .all(|t| Codec::encode(&doc, Some(t)).is_err())
    );
}
