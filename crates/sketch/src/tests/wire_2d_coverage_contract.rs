// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 wire contract tests for 2D `SketchToolSlice` constraints, silhouette, and formatting.

use std::{collections::BTreeMap, f64::consts::TAU};

use crate::{
    DocumentSketchId, DocumentSketches, Sketch2D, SketchEntityId, SketchPlane, SketchToolSlice,
    SketchWireSession,
};
use oblikovati_api::{Error, types::*, wire::*};
use oblikovati_foundation::{DocumentGuid, PlanarCurve, RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::json;

pub(super) struct WireEnv2D {
    pub(super) sk: DocumentSketches,
    pub(super) ids: RecipeIdAllocator,
    pub(super) guid: DocumentGuid,
    pub(super) units: UnitsOfMeasure,
    pub(super) ses: SketchWireSession,
    pub(super) id: i64,
}

fn seed_base_2d(ids: &mut RecipeIdAllocator) -> Sketch2D {
    let mut g = Sketch2D::default();
    let [p0, p1, p2, p3, l0, l1] =
        std::array::from_fn(|_| SketchEntityId(ids.allocate().expect("eid")));
    let [c0, c1, c2, c3] = std::array::from_fn(|_| ids.allocate().expect("cid"));
    for (id, pt) in [
        (p0, [0.0, 0.0]),
        (p1, [10.0, 0.0]),
        (p2, [0.0, 6.0]),
        (p3, [0.0, 0.0]),
    ] {
        g.add_point(id, pt).expect("seed pt");
    }
    g.add_line(l0, [p0, p1]).expect("l0");
    g.add_line(l1, [p3, p2]).expect("l1");
    g.add_coincident_constraint(c0, [p0, p3])
        .expect("coincident");
    g.add_ground_point(c1, p0).expect("ground");
    g.add_horizontal_constraint(c2, [p0, p1]).expect("horiz");
    g.add_vertical_constraint(c3, [p3, p2]).expect("vert");
    g
}

pub(super) fn new_env() -> WireEnv2D {
    let (mut sk, mut ids) = (DocumentSketches::default(), RecipeIdAllocator::default());
    let units = UnitsOfMeasure::default();
    let geom = seed_base_2d(&mut ids);
    let sk_id = DocumentSketchId(ids.allocate().expect("sk id"));
    sk.add(sk_id, "Sketch1", SketchPlane::xy(), geom)
        .expect("add sketch");
    let mut host_p = ParameterSheet::new(units.clone());
    for k in 1..=35_u64 {
        host_p
            .insert_expression(9_000 + k, &format!("d{k}"), MODEL_PARAM, "1 cm")
            .unwrap();
    }
    let dep = SketchDependent {
        id: 77,
        name: "Extrude1".into(),
        kind: "extrude".into(),
    };
    let mut ses = SketchWireSession::default();
    ses.set_host_state(host_p, BTreeMap::from([(sk_id.0, vec![dep])]));
    let guid = "4f424c4b-5654-4000-8000-000000000099"
        .parse()
        .expect("guid");
    WireEnv2D {
        sk,
        ids,
        guid,
        units,
        ses,
        id: 0,
    }
}

fn raw2d<Req: Serialize>(e: &mut WireEnv2D, m: &str, req: &Req) -> Result<Vec<u8>, Error> {
    let b = serde_json::to_vec(req).expect("encode 2d req");
    let u = e.units.clone();
    SketchToolSlice::dispatch_extra_wire(&mut e.sk, &mut e.ids, e.guid, u, &mut e.ses, m, &b)
        .expect("2d method dispatched")
}

pub(super) fn call2d<Req: Serialize, Res: DeserializeOwned>(
    e: &mut WireEnv2D,
    m: &str,
    req: &Req,
) -> Res {
    let out = raw2d(e, m, req).unwrap_or_else(|err| panic!("2d {m} failed: {err}"));
    serde_json::from_slice(&out).expect("decode 2d res")
}

pub(super) fn err2d<Req: Serialize>(e: &mut WireEnv2D, m: &str, req: &Req) -> String {
    raw2d(e, m, req).expect_err("expected 2d wire error").0
}

/// Draw in the test sketch with four new identities; the reply is the identity of the curve.
pub(super) fn draw2d(
    e: &mut WireEnv2D,
    build: impl FnOnce(&mut Sketch2D, [SketchEntityId; 4]) -> SketchEntityId,
) -> u64 {
    let ids = std::array::from_fn(|_| SketchEntityId(e.ids.allocate().expect("id")));
    let sketch = e.sk.at_wire_index(e.id).expect("sketch").id();
    let mut geometry = e.sk.get(sketch).expect("sketch").geometry().clone();
    let curve = build(&mut geometry, ids);
    e.sk.replace_geometry(sketch, geometry).expect("geometry");
    curve.0
}

pub(super) fn draw_line2d(e: &mut WireEnv2D, ends: [[f64; 2]; 2]) -> u64 {
    draw2d(e, |geometry, [start, end, line, _]| {
        geometry.add_defining_point(start, ends[0]).expect("start");
        geometry.add_defining_point(end, ends[1]).expect("end");
        geometry.add_line(line, [start, end]).expect("line");
        line
    })
}

pub(super) fn draw_circle2d(e: &mut WireEnv2D, center: [f64; 2], radius: f64) -> u64 {
    draw2d(e, |geometry, [point, circle, ..]| {
        geometry.add_defining_point(point, center).expect("center");
        geometry.add_circle(circle, point, radius).expect("circle");
        circle
    })
}

/// A quarter arc about the origin.
pub(super) fn draw_arc2d(e: &mut WireEnv2D, radius: f64, ccw: bool) -> u64 {
    draw2d(e, |geometry, [center, start, end, arc]| {
        for (id, at) in [
            (center, [0.0; 2]),
            (start, [radius, 0.0]),
            (end, [0.0, radius]),
        ] {
            geometry.add_defining_point(id, at).expect("arc point");
        }
        let ends = [start, end];
        geometry.add_arc(arc, center, ends, ccw).expect("arc");
        arc
    })
}

fn seed_auto_dim_curves(e: &mut WireEnv2D) -> [u64; 4] {
    [
        draw_line2d(e, [[2.0, 2.0], [8.0, 2.0]]),
        draw_line2d(e, [[2.0, 2.0], [2.0, 7.0]]),
        draw_circle2d(e, [4.0, 4.0], 1.5),
        draw_arc2d(e, 2.0, true),
    ]
}

fn assert_glyph_visibility(e: &mut WireEnv2D) {
    let sid = e.id;
    let arg = json!({"sketchIndex": sid});
    let v0: ConstraintGlyphsVisibilityResult =
        call2d(e, METHOD_SKETCH_CONSTRAINT_GLYPH_VISIBILITY, &arg);
    let rels = v0.relation_i_ds.expect("relation ids");
    assert!(!v0.shown && rels.len() >= 6);
    let all: OKResult = call2d(
        e,
        METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY,
        &json!({"sketchIndex": sid, "visible": true}),
    );
    let one: OKResult = call2d(
        e,
        METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY,
        &json!({"sketchIndex": sid, "constraintId": rels[0], "visible": false}),
    );
    let v1: ConstraintGlyphsVisibilityResult =
        call2d(e, METHOD_SKETCH_CONSTRAINT_GLYPH_VISIBILITY, &arg);
    assert!(all.ok && one.ok && v1.shown && v1.hidden_i_ds.as_deref() == Some(&[rels[0]]));
    let bad = json!({"sketchIndex": sid, "constraintId": 999_999, "visible": false});
    assert!(err2d(e, METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY, &bad).contains("relation"));
}

fn assert_dimension_ops(e: &mut WireEnv2D) {
    let (s, m_mv, m_dr) = (
        e.id,
        METHOD_SKETCH_MOVE_DIMENSION,
        METHOD_SKETCH_DRIVE_DIMENSION,
    );
    let mv: OKResult = call2d(
        e,
        m_mv,
        &json!({"sketchIndex": s, "dimensionIndex": 0, "textPoint": [3.0, 4.0]}),
    );
    assert!(mv.ok && err2d(e, m_mv, &json!({"sketchIndex": s})).contains("textPoint"));
    assert!(err2d(e, m_mv, &json!({"sketchIndex": s, "dimensionIndex": -1})).contains("-1"));
    let drv: OKResult = call2d(
        e,
        m_dr,
        &json!({"sketchIndex": s, "dimensionIndex": 0, "setLimits": true, "min": 1.0, "max": 30.0, "expression": "12 cm"}),
    );
    assert!(drv.ok && e.ses.take_updated_expressions().len() == 1);
    assert_dimension_driven_and_delete(e, s, m_dr);
}

fn assert_dimension_driven_and_delete(e: &mut WireEnv2D, s: i64, m_dr: &str) {
    let ok_ref: OKResult = call2d(
        e,
        m_dr,
        &json!({"sketchIndex": s, "dimensionIndex": 0, "setDriven": true, "driven": true}),
    );
    let ro = json!({"sketchIndex": s, "dimensionIndex": 0, "expression": "15 cm"});
    assert!(ok_ref.ok && err2d(e, m_dr, &ro).contains("reference"));
    let ok_un: OKResult = call2d(
        e,
        m_dr,
        &json!({"sketchIndex": s, "dimensionIndex": 0, "setDriven": true, "driven": false}),
    );
    let del: DeleteSketchDimensionResult = call2d(
        e,
        METHOD_SKETCH_DELETE_DIMENSION,
        &json!({"sketchIndex": s}),
    );
    let oob = json!({"sketchIndex": s, "dimensionIndex": 99});
    assert!(
        ok_un.ok && del.dof >= 0 && err2d(e, METHOD_SKETCH_DELETE_DIMENSION, &oob).contains("99")
    );
}

#[test]
fn constraints_glyphs_auto_and_drive_dimensions_contract() {
    let mut e = new_env();
    let sid = e.id;
    assert_eq!(seed_auto_dim_curves(&mut e).len(), 4);
    let (sk_arg, m_del) = (
        SketchArgs { sketch_index: sid },
        METHOD_SKETCH_DELETE_CONSTRAINT,
    );
    let auto: AutoDimensionResult = call2d(&mut e, METHOD_SKETCH_AUTO_DIMENSION, &sk_arg);
    assert!(auto.added >= 6 && e.ses.take_added_parameters().iter().any(|p| p.1 == "d36"));
    assert_glyph_visibility(&mut e);
    assert_dimension_ops(&mut e);
    let list: ListConstraintsResult = call2d(&mut e, METHOD_SKETCH_CONSTRAINTS, &sk_arg);
    let rows = list.constraints.expect("constraints");
    assert!(rows.iter().any(|c| c.kind == "coincident") && rows.iter().any(|c| c.kind == "ground"));
    let last = rows.len() - 1;
    let d1: OKResult = call2d(
        &mut e,
        m_del,
        &json!({"sketchIndex": sid, "constraintIndex": last}),
    );
    let d0: OKResult = call2d(
        &mut e,
        m_del,
        &json!({"sketchIndex": sid, "constraintIndex": 0}),
    );
    let bad = json!({"sketchIndex": sid, "constraintIndex": -1});
    assert!(d1.ok && d0.ok && err2d(&mut e, m_del, &bad).contains("-1"));
}

fn arc(radii: [f64; 2], sweep: f64) -> PlanarCurve {
    let v = [0.0, radii[1]];
    PlanarCurve::from_conic([1.0, 2.0], [radii[0], 0.0], v, [0.0, sweep], 1e-7)
}

#[test]
fn a_silhouette_keeps_the_type_of_each_exact_curve() {
    let mut e = new_env();
    let (s, m) = (e.id, METHOD_SKETCH_PROJECT_SILHOUETTE);
    let (start, end) = ([0.0, 0.0], [0.0, 4.0]);
    let bent = vec![[0.0, 0.0], [1.0, 1.0], [2.0, 0.0], [1.0, -1.0], [0.0, 0.0]];
    e.ses.set_host_silhouette(Ok(vec![
        PlanarCurve::Segment { start, end },
        arc([3.0, 3.0], TAU),
        arc([3.0, 3.0], 1.0),
        arc([3.0, 2.999], TAU),
        arc([3.0, 1.0], 1.0),
        PlanarCurve::Path(bent),
    ]));
    let request = json!({"sketchIndex": s, "faceRef": "all"});
    let reply: ProjectGeometryResult = call2d(&mut e, m, &request);
    let ids: Vec<_> = reply
        .created
        .unwrap()
        .into_iter()
        .map(SketchEntityId)
        .collect();
    let [line, circle, open, ellipse, elliptic, spline] = ids[..] else {
        panic!("expected one entity for each curve, got {ids:?}");
    };
    let sketch = e.sk.at_wire_index(s).unwrap().geometry();
    assert!(sketch.line(line).is_ok() && sketch.arc(open).is_ok());
    assert_eq!(sketch.circle(circle).unwrap().radius, 3.0);
    assert!(
        sketch.ellipse(ellipse).is_ok(),
        "a nearly round ellipse stays an ellipse"
    );
    assert!(!sketch.spline(elliptic).unwrap().closed());
    assert!(sketch.spline(spline).unwrap().closed());
}

#[test]
fn a_silhouette_without_curves_is_refused_with_its_reason() {
    let mut e = new_env();
    let (s, m) = (e.id, METHOD_SKETCH_PROJECT_SILHOUETTE);
    assert!(err2d(&mut e, m, &json!({"sketchIndex": s, "faceRef": " "})).contains("faceRef"));
    let point = json!({"sketchIndex": s, "faceRef": "B1", "proximityPoint": [1.0]});
    assert!(err2d(&mut e, m, &point).contains("proximityPoint"));
    let request = json!({"sketchIndex": s, "faceRef": "B1"});
    assert!(err2d(&mut e, m, &request).contains("expected a host"));
    e.ses.set_host_silhouette(Ok(Vec::new()));
    assert!(err2d(&mut e, m, &request).contains("with a silhouette"));
    e.ses.set_host_silhouette(Err("face B1 is gone".into()));
    assert!(err2d(&mut e, m, &request).contains("face B1 is gone"));
}

pub(super) fn override_color() -> Color {
    Color {
        r: 200,
        g: 80,
        b: 40,
        opacity: 1.0,
        source: OVERRIDE_COLOR_SOURCE,
    }
}

fn assert_entity_format(e: &mut WireEnv2D, entity_id: u64) {
    let q = SketchEntityFormatArgs { entity_id };
    let v0: SketchEntityFormatView = call2d(e, METHOD_SKETCH_GET_ENTITY_FORMAT, &q);
    assert!(!v0.has_format);
    let format = SketchEntityFormat {
        line_type: SketchLineType("Dashed".into()),
        override_color: override_color(),
        line_weight: 0.5,
    };
    let set_req = SetSketchEntityFormatArgs { entity_id, format };
    let v1: SketchEntityFormatView = call2d(e, METHOD_SKETCH_SET_ENTITY_FORMAT, &set_req);
    let v2: SketchEntityFormatView = call2d(e, METHOD_SKETCH_GET_ENTITY_FORMAT, &q);
    assert!(v1.has_format && v2.has_format && (v2.format.line_weight - 0.5).abs() < 1e-9);
    let miss = json!({"entityId": 999_999, "format": SketchEntityFormat::default()});
    assert!(err2d(e, METHOD_SKETCH_SET_ENTITY_FORMAT, &miss).contains("999999"));
}

fn assert_custom_linetypes(e: &mut WireEnv2D) {
    let (s, m_set) = (e.id, METHOD_SKETCH_SET_CUSTOM_LINE_TYPE);
    let sk_arg = SketchArgs { sketch_index: s };
    let c0: SketchCustomLineTypeResult = call2d(e, METHOD_SKETCH_GET_CUSTOM_LINE_TYPE, &sk_arg);
    assert!(!c0.loaded);
    assert!(err2d(e, m_set, &json!({"sketchIndex": s, "lineTypeName": " "})).contains("non-empty"));
    for name in [
        "CONTINUOUS",
        "CENTER",
        "HIDDEN",
        "PHANTOM",
        "DOT",
        "DASHDOT",
    ] {
        let r: SketchCustomLineTypeResult =
            call2d(e, m_set, &json!({"sketchIndex": s, "lineTypeName": name}));
        assert!(r.loaded && !r.pattern.unwrap_or_default().is_empty());
    }
    let same = json!({"sketchIndex": s, "lineTypeName": "DASHDOT"});
    assert!(err2d(e, m_set, &same).contains("replaceExisting"));
    // An earlier type stays in the sketch, thus its name is not free.
    let earlier = json!({"sketchIndex": s, "lineTypeName": "CENTER"});
    assert!(err2d(e, m_set, &earlier).contains("replaceExisting"));
    let other = json!({"sketchIndex": s, "lineTypeName": "OTHER"});
    assert!(err2d(e, m_set, &other).contains("PHANTOM"));
    let no_file = json!({"sketchIndex": s, "fullFileName": "/no/x.lin", "lineTypeName": "NEW"});
    assert!(err2d(e, m_set, &no_file).contains("/no/x.lin"));
    let path = std::env::temp_dir().join(format!("obk_lt_{}.lin", std::process::id()));
    std::fs::write(&path, "*MYDASH,Dash\nA,1.5,-0.5,0.25,-0.5\n").expect("write lin");
    let f_req = json!({"sketchIndex": s, "fullFileName": path, "lineTypeName": "mydash"});
    let fr: SketchCustomLineTypeResult = call2d(e, m_set, &f_req);
    let absent = json!({"sketchIndex": s, "fullFileName": path, "lineTypeName": "NEW"});
    assert!(err2d(e, m_set, &absent).contains("a definition in"));
    let c1: SketchCustomLineTypeResult = call2d(e, METHOD_SKETCH_GET_CUSTOM_LINE_TYPE, &sk_arg);
    std::fs::remove_file(&path).expect("clean lin");
    assert!(fr.loaded && c1.pattern == Some(vec![1.5, -0.5, 0.25, -0.5]));
}

fn assert_inference_and_modes(e: &mut WireEnv2D, el_id: u64) {
    let sid = e.id;
    let modes = SketchFormatModes {
        suppress_format_overrides: true,
        ..Default::default()
    };
    let mv: SketchFormatModesView = call2d(
        e,
        METHOD_SKETCH_SET_FORMAT_MODES,
        &SketchFormatModesView { modes },
    );
    let inf = json!({"inferEnabled": true, "constrainEnabled": false, "priority": "none"});
    let iv: InferenceOptionsView = call2d(e, METHOD_SKETCH_SET_INFERENCE_OPTIONS, &inf);
    assert!(mv.modes.suppress_format_overrides && !e.sk.show_format() && iv.priority == "none");
    let bad = json!({"priority": "x"});
    assert!(err2d(e, METHOD_SKETCH_SET_INFERENCE_OPTIONS, &bad).contains("x"));
    let sc_q = SketchInferenceScopeArgs { sketch_index: sid };
    let sc0: SketchInferenceScopeView = call2d(e, METHOD_SKETCH_GET_INFERENCE_SCOPE, &sc_q);
    let sc_set = SketchInferenceScopeView {
        sketch_index: sid,
        scope: INFERENCE_SCOPE_SELECTED_GEOMETRY,
        entities: Some(vec![el_id]),
    };
    let sc1: SketchInferenceScopeView = call2d(e, METHOD_SKETCH_SET_INFERENCE_SCOPE, &sc_set);
    let sc2: SketchInferenceScopeView = call2d(e, METHOD_SKETCH_GET_INFERENCE_SCOPE, &sc_q);
    assert!(sc0.entities.unwrap().is_empty() && sc1.entities == sc2.entities);
}

#[test]
fn format_modes_custom_linetypes_and_inference_settings_contract() {
    let mut e = new_env();
    let el_id = draw2d(&mut e, |geometry, [center, ellipse, ..]| {
        geometry
            .add_defining_point(center, [1.0, 1.0])
            .expect("center");
        geometry
            .add_ellipse_raw(ellipse.0, center, [0.0, 1.0], [3.0, 1.0])
            .expect("ellipse");
        ellipse
    });
    assert_entity_format(&mut e, el_id);
    assert_custom_linetypes(&mut e);
    assert_inference_and_modes(&mut e, el_id);
}
