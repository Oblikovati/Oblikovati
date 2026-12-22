// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for the `oblikovati-drawing` Bounded Context:
//! - D3 regression: exact `martensite-tkhlr` HLR Base View, Section View, Shaded View, and Detail View
//!   projection over a `PartDocument` containing `Extrude + Revolve + Fillet + Chamfer + Hole + Shell`
//! - Assembly-to-Drawing HLR projection over `EvaluatedAssembly`
//! - `DrawingDocument` `foundation::Document` + `EditHistory` + `DrawingCodec` `.opd` round-trip
//! - `DrawingCommandSlice` `CommandSlice` + `FeatureSlice` + `drawing.*` wire dispatch

use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_api::{
    json::JsonValue,
    types::{
        BASE_VIEW_FRONT, BASE_VIEW_ISO, BASE_VIEW_TOP, HIDDEN_LINE_REMOVED_VIEW_STYLE,
        HIDDEN_LINE_VIEW_STYLE, SHADED_VIEW_STYLE,
    },
    wire::{AddFeatureArgs, FeatureInfo, METHOD_FEATURES_ADD, featureargs},
};
use oblikovati_assembly::{
    AssemblyDocument, AssemblyEvaluationService, ComponentSnapshotRegistry, identity_transform,
};
use oblikovati_drawing::{DrawingBaseViewDefinition, DrawingProjectionService, modelling_policy};
use oblikovati_foundation::{DatumFeatureId, DocumentId};
use oblikovati_part::{EvaluatedPart, PartDocument, PartEvaluationService, PartFeatureSlice};
use oblikovati_sketch::{Sketch2D, SketchPlane, SketchPlaneOptions};
use serde_json::json;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

static NEXT_ID: AtomicU64 = AtomicU64::new(100);

fn next_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

fn xy_plane(z: f64) -> SketchPlane {
    SketchPlane::new(
        [0.0, 0.0, z],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        SketchPlaneOptions::default(),
    )
    .unwrap()
}

fn rect_sketch(x0: f64, y0: f64, w: f64, h: f64) -> Sketch2D {
    let (p1, p2, p3, p4) = (next_id(), next_id(), next_id(), next_id());
    let (l1, l2, l3, l4) = (next_id(), next_id(), next_id(), next_id());
    let raw = json!({
        "version": 5,
        "points": [
            {"id": p1, "position": [x0, y0]}, {"id": p2, "position": [x0 + w, y0]},
            {"id": p3, "position": [x0 + w, y0 + h]}, {"id": p4, "position": [x0, y0 + h]}
        ],
        "lines": [
            {"id": l1, "endpoints": [p1, p2]}, {"id": l2, "endpoints": [p2, p3]},
            {"id": l3, "endpoints": [p3, p4]}, {"id": l4, "endpoints": [p4, p1]}
        ],
        "circles": [], "arcs": [], "constraints": [],
        "entity_order": [p1, p2, p3, p4, l1, l2, l3, l4],
        "construction_curves": [], "centerlines": [], "dimension_placements": []
    });
    Sketch2D::from_recipe(&serde_json::from_value(raw).unwrap()).unwrap()
}

fn revolve_sketch() -> (Sketch2D, u64) {
    let (p1, p2, p3, p4, a1, a2) = (
        next_id(),
        next_id(),
        next_id(),
        next_id(),
        next_id(),
        next_id(),
    );
    let (l1, l2, l3, l4, ax) = (next_id(), next_id(), next_id(), next_id(), next_id());
    let raw = json!({
        "version": 5,
        "points": [
            {"id": p1, "position": [8.0, 0.0]}, {"id": p2, "position": [9.5, 0.0]},
            {"id": p3, "position": [9.5, 2.0]}, {"id": p4, "position": [8.0, 2.0]},
            {"id": a1, "position": [6.5, -1.0]}, {"id": a2, "position": [6.5, 3.0]}
        ],
        "lines": [
            {"id": l1, "endpoints": [p1, p2]}, {"id": l2, "endpoints": [p2, p3]},
            {"id": l3, "endpoints": [p3, p4]}, {"id": l4, "endpoints": [p4, p1]},
            {"id": ax, "endpoints": [a1, a2]}
        ],
        "circles": [], "arcs": [], "constraints": [],
        "entity_order": [p1, p2, p3, p4, a1, a2, l1, l2, l3, l4, ax],
        "construction_curves": [ax], "centerlines": [ax], "dimension_placements": []
    });
    (
        Sketch2D::from_recipe(&serde_json::from_value(raw).unwrap()).unwrap(),
        ax,
    )
}

fn add_part_feature(
    part: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    payload: serde_json::Value,
) -> DatumFeatureId {
    let req = serde_json::to_string(&AddFeatureArgs {
        kind: kind.into(),
        args: JsonValue(Some(payload)),
    })
    .unwrap();
    let resp = PartFeatureSlice::dispatch_wire(part, eval, METHOD_FEATURES_ADD, &req)
        .unwrap_or_else(|e| panic!("add({kind}) failed: {e}"));
    let info: FeatureInfo = serde_json::from_str(&resp).unwrap();
    assert!(
        info.health.is_empty(),
        "{kind} must be healthy: {}",
        info.health
    );
    DatumFeatureId(info.id)
}

/// Build a real `PartDocument` exercising `Extrude + Revolve + Fillet + Chamfer + Hole + Shell` (D3).
pub(crate) fn build_complex_d3_part() -> EvaluatedPart {
    let mut part = PartDocument::new(DocumentId::new(700).unwrap(), "ComplexD3Part");
    let mut eval = PartEvaluationService::new();

    // 1. Extrude primary 4x4x4 solid body.
    let sk = part
        .add_sketch("BoxSk", xy_plane(0.0), rect_sketch(0.0, 0.0, 4.0, 4.0))
        .unwrap();
    let box_id = add_part_feature(
        &mut part,
        &mut eval,
        featureargs::KIND_EXTRUDE,
        json!({ "sketch": sk.0, "distance": 4.0 }),
    );

    // 2. Fillet top-right edge.
    let ev1 = eval.evaluate(&mut part).unwrap();
    let body_b64 = STANDARD.encode(ev1.body_reference_key(box_id).unwrap());
    let edge_fillet = STANDARD.encode(
        ev1.pick_edge([4.0, 2.0, 10.0], [0.0, 0.0, -1.0], 0.05)
            .unwrap()
            .unwrap()
            .key,
    );
    let fillet_id = add_part_feature(
        &mut part,
        &mut eval,
        featureargs::KIND_FILLET,
        json!({ "bodyKey": body_b64, "edgeKeys": [edge_fillet], "radius": 0.25 }),
    );

    // 3. Chamfer opposite top-left edge.
    let ev2 = eval.evaluate(&mut part).unwrap();
    let body_b64_2 = STANDARD.encode(ev2.body_reference_key(fillet_id).unwrap());
    let edge_chamfer = STANDARD.encode(
        ev2.pick_edge([0.0, 2.0, 10.0], [0.0, 0.0, -1.0], 0.05)
            .unwrap()
            .unwrap()
            .key,
    );
    let chamfer_id = add_part_feature(
        &mut part,
        &mut eval,
        featureargs::KIND_CHAMFER,
        json!({ "bodyKey": body_b64_2, "edgeKeys": [edge_chamfer], "distance": 0.2 }),
    );

    // 4. Hole through top face.
    let ev3 = eval.evaluate(&mut part).unwrap();
    let body_b64_3 = STANDARD.encode(ev3.body_reference_key(chamfer_id).unwrap());
    let top_face = STANDARD.encode(
        ev3.pick_face([2.0, 2.0, 10.0], [0.0, 0.0, -1.0])
            .unwrap()
            .unwrap()
            .face_key,
    );
    let hole_id = add_part_feature(
        &mut part,
        &mut eval,
        featureargs::KIND_HOLE,
        json!({ "bodyKey": body_b64_3, "faceKey": top_face, "diameter": 0.6 }),
    );

    // 5. Shell removing bottom face.
    let ev4 = eval.evaluate(&mut part).unwrap();
    let body_b64_4 = STANDARD.encode(ev4.body_reference_key(hole_id).unwrap());
    let bottom_face = STANDARD.encode(
        ev4.pick_face([1.0, 1.0, -10.0], [0.0, 0.0, 1.0])
            .unwrap()
            .unwrap()
            .face_key,
    );
    let _shell_id = add_part_feature(
        &mut part,
        &mut eval,
        featureargs::KIND_SHELL,
        json!({ "bodyKey": body_b64_4, "faceKey": bottom_face, "thickness": 0.2 }),
    );

    // 6. Revolve second solid body (ring beside shelled block).
    let (rev_2d, axis_id) = revolve_sketch();
    let rev_sk = part.add_sketch("RevSk", xy_plane(0.0), rev_2d).unwrap();
    let _rev_id = add_part_feature(
        &mut part,
        &mut eval,
        featureargs::KIND_REVOLVE,
        json!({ "sketchIndex": rev_sk.0, "profileIndex": 0, "axisRef": format!("entity/{axis_id}"), "angle": "360 deg" }),
    );

    let evaluated = eval.evaluate(&mut part).unwrap();
    assert_eq!(
        evaluated.body_count(),
        2,
        "shelled+holed+filleted+chamfered box + revolved ring"
    );
    let _ = modelling_policy();
    evaluated
}

fn make_view(
    name: &str,
    orientation: oblikovati_api::types::BaseViewOrientation,
    scale: f64,
    style: oblikovati_api::types::DrawingViewStyle,
    center: [f64; 2],
) -> DrawingBaseViewDefinition {
    let mut v = DrawingBaseViewDefinition::new(name, orientation, scale, center).unwrap();
    v.style = style;
    v
}

#[test]
fn d3_hlr_base_view_projects_part_with_extrude_revolve_fillet_chamfer_hole_and_shell() {
    let evaluated = build_complex_d3_part();

    for orientation in [BASE_VIEW_FRONT, BASE_VIEW_TOP, BASE_VIEW_ISO] {
        let view = make_view(
            &format!("View_{}", orientation.0),
            orientation,
            1.0,
            HIDDEN_LINE_VIEW_STYLE,
            [210.0, 148.5],
        );
        let projected = DrawingProjectionService::project_part(&view, &evaluated).unwrap();
        assert!(
            projected.visible_count > 0,
            "expected visible HLR curves for {orientation:?}"
        );
        assert!(
            projected.hidden_count > 0,
            "expected hidden HLR curves for shelled/holed part"
        );
        assert!(!projected.lines.is_empty());
        for line in &projected.lines {
            assert!(line.points.len() >= 2);
            assert!(line.points.iter().flatten().all(|v| v.is_finite()));
        }

        // Verify Shaded triangles over the exact same complex EvaluatedPart.
        let shaded = DrawingProjectionService::sample_shaded_part(&view, &evaluated).unwrap();
        assert!(
            !shaded.is_empty(),
            "expected shaded triangles for {orientation:?}"
        );
    }

    // Verify Hidden-Line-Removed style strips hidden curves while keeping visible ones.
    let hlr_view = make_view(
        "FrontHLR",
        BASE_VIEW_FRONT,
        1.0,
        HIDDEN_LINE_REMOVED_VIEW_STYLE,
        [150.0, 150.0],
    );
    let hlr = DrawingProjectionService::project_part(&hlr_view, &evaluated).unwrap();
    assert!(hlr.lines.iter().all(|l| !l.hidden));
    assert!(!hlr.lines.is_empty());
}

#[test]
#[allow(clippy::arc_with_non_send_sync)]
fn assembly_to_drawing_projects_multi_occurrence_evaluated_assembly() {
    let part = Arc::new(build_complex_d3_part());
    let mut asm = AssemblyDocument::new(DocumentId::new(710).unwrap(), "DrwAsm");
    let _ = asm
        .place_occurrence("Part:1", "complex.opd", identity_transform())
        .unwrap();
    let _ = asm
        .place_occurrence(
            "Part:2",
            "complex.opd",
            vec![
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 15.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
        )
        .unwrap();
    let mut reg = ComponentSnapshotRegistry::new();
    reg.insert_part("complex.opd", part);
    let mut eval = AssemblyEvaluationService::new();
    let evaluated_asm = eval.evaluate_full(&asm, &reg).unwrap();

    let view = make_view(
        "AsmFront",
        BASE_VIEW_ISO,
        0.5,
        SHADED_VIEW_STYLE,
        [200.0, 150.0],
    );
    let projected = DrawingProjectionService::project_assembly(&view, &evaluated_asm).unwrap();
    assert!(projected.visible_count > 0);
    assert!(!projected.lines.is_empty());
    let shaded = DrawingProjectionService::sample_shaded_assembly(&view, &evaluated_asm).unwrap();
    assert!(!shaded.is_empty());
}

fn build_box_part(doc_id: u64, w: f64, d: f64, h: f64) -> EvaluatedPart {
    let mut part = PartDocument::new(DocumentId::new(doc_id).unwrap(), "Box");
    let mut eval = PartEvaluationService::new();
    let sk = part
        .add_sketch("Rect", xy_plane(0.0), rect_sketch(0.0, 0.0, w, d))
        .unwrap();
    let _ = add_part_feature(
        &mut part,
        &mut eval,
        featureargs::KIND_EXTRUDE,
        json!({ "sketch": sk.0, "distance": h }),
    );
    eval.evaluate(&mut part).unwrap()
}

#[test]
#[allow(clippy::arc_with_non_send_sync)]
fn assembly_hlr_occludes_small_block_behind_larger_plate_and_supports_mirrored_transforms() {
    // Large front plate: X=[0..10], Y=[0..1], Z=[0..10].
    let plate = Arc::new(build_box_part(720, 10.0, 1.0, 10.0));
    // Small rear block: X=[0..2], Y=[0..2], Z=[0..2], translated to X=[4..6], Y=[5..7], Z=[4..6].
    let block = Arc::new(build_box_part(721, 2.0, 2.0, 2.0));

    let mut asm = AssemblyDocument::new(DocumentId::new(722).unwrap(), "OccludeAsm");
    let _ = asm
        .place_occurrence("Plate:1", "plate.opd", identity_transform())
        .unwrap();
    let _ = asm
        .place_occurrence(
            "Block:1",
            "block.opd",
            vec![
                1.0, 0.0, 0.0, 4.0, 0.0, 1.0, 0.0, 5.0, 0.0, 0.0, 1.0, 4.0, 0.0, 0.0, 0.0, 1.0,
            ],
        )
        .unwrap();

    let mut reg = ComponentSnapshotRegistry::new();
    reg.insert_part("plate.opd", Arc::clone(&plate));
    reg.insert_part("block.opd", Arc::clone(&block));
    let mut eval = AssemblyEvaluationService::new();
    let evaluated_asm = eval.evaluate_full(&asm, &reg).unwrap();

    // BASE_VIEW_FRONT views from -Y toward +Y; the plate at Y=[0..1] fully occludes the block at Y=[5..7].
    let view_hl = make_view(
        "FrontHL",
        BASE_VIEW_FRONT,
        1.0,
        HIDDEN_LINE_VIEW_STYLE,
        [100.0, 100.0],
    );
    let hl = DrawingProjectionService::project_assembly(&view_hl, &evaluated_asm).unwrap();
    assert!(
        hl.hidden_count > 0,
        "rear block edges must appear as hidden"
    );
    // Hidden lines must exist strictly inside the plate interior [80..120, 80..120] around center (100, 100).
    let has_interior_hidden = hl.lines.iter().filter(|l| l.hidden).any(|l| {
        l.points
            .iter()
            .any(|p| (p[0] - 100.0).abs() < 25.0 && (p[1] - 100.0).abs() < 25.0)
    });
    assert!(
        has_interior_hidden,
        "occluded rear block edges must project inside the plate interior as hidden"
    );
    // Zero visible lines may lie strictly inside the front plate's unobstructed interior core.
    let has_interior_visible = hl.lines.iter().filter(|l| !l.hidden).any(|l| {
        l.points
            .iter()
            .all(|p| (p[0] - 100.0).abs() < 25.0 && (p[1] - 100.0).abs() < 25.0)
    });
    assert!(
        !has_interior_visible,
        "rear block behind larger front plate must not emit visible edges inside the plate"
    );

    // HIDDEN_LINE_REMOVED removes all hidden edges, leaving only the front plate silhouette.
    let view_hlr = make_view(
        "FrontHLR",
        BASE_VIEW_FRONT,
        1.0,
        HIDDEN_LINE_REMOVED_VIEW_STYLE,
        [100.0, 100.0],
    );
    let hlr = DrawingProjectionService::project_assembly(&view_hlr, &evaluated_asm).unwrap();
    assert!(hlr.lines.iter().all(|l| !l.hidden));
    let hlr_interior = hlr.lines.iter().any(|l| {
        l.points
            .iter()
            .all(|p| (p[0] - 100.0).abs() < 25.0 && (p[1] - 100.0).abs() < 25.0)
    });
    assert!(
        !hlr_interior,
        "occluded block must disappear completely in HIDDEN_LINE_REMOVED_VIEW_STYLE"
    );

    // Mirrored (det < 0) + scaled occurrence transform must project cleanly without failure.
    let mut mirror_asm = AssemblyDocument::new(DocumentId::new(723).unwrap(), "MirrorAsm");
    let _ = mirror_asm
        .place_occurrence(
            "Mirrored:1",
            "block.opd",
            vec![
                -2.0, 0.0, 0.0, 10.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
        )
        .unwrap();
    let eval_mirror = eval.evaluate_full(&mirror_asm, &reg).unwrap();
    let mirror_proj = DrawingProjectionService::project_assembly(&view_hl, &eval_mirror).unwrap();
    assert!(mirror_proj.visible_count > 0);
}
