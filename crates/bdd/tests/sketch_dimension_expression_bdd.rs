// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box Tier-3 regressions for `#4298` items #4, #5, and #6 (`dimension_expression`):
//! parametric dimension reference propagation across undo/redo, read-only driven reference
//! dimension measurement, and `.opd` save/close/reopen dependency persistence.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    client::Client,
    wire::{
        AddConstraintArgs, AddDimensionArgs, AddSketchEntityArgs, CaptureWindowArgs,
        CloseDocumentArgs, CreateDocumentArgs, CreateSketchArgs, DimensionInfo, DriveDimensionArgs,
        OpenDocumentArgs, ParameterRenameArgs, ParameterSetArgs, SaveDocumentAsArgs, SketchArgs,
    },
};
use oblikovati_bdd::{AppProcess, InputProvenanceLedger, LaunchMode, WireCaller, mm_point};
#[cfg(target_os = "linux")]
use oblikovati_bdd::{KEYSYM_ESCAPE, NativeOsInput};
use std::{fs, path::Path};
use tempfile::TempDir;

// tol:metric — database centimetre comparison tolerance for solved parametric dimensions.
const CM_TOL: f64 = 1.0e-3;

#[test]
fn native_dimension_reference_updates_annotation_and_geometry_through_history() {
    let dir = TempDir::new().expect("tempdir");
    let (proc, mut ledger) = spawn_live_desktop_with_ledger();
    let client = proc.client();
    let sk = seed_named_rectangle(&client, "DimHistoryPart");
    let before_png = capture_png(&client, dir.path(), "history_01_initial");
    drive_named_dimension(&client, sk, "d50", "d63 * 2");
    assert_dim_cm(&client, sk, "d50", 1.2, false);
    assert_rect_span_cm(&client, sk, 0.6, 1.2);
    drive_named_dimension(&client, sk, "d63", "8 mm");
    assert_dim_cm(&client, sk, "d50", 1.6, false);
    assert_rect_span_cm(&client, sk, 0.8, 1.6);
    let after_png = capture_png(&client, dir.path(), "history_02_propagated");
    assert!(
        pixel_diff(&before_png, &after_png) > 10,
        "expected viewport re-render"
    );
    verify_history_undo_redo(&client, sk);
    exercise_native_os_focus(&proc, &mut ledger);
}

#[test]
fn native_reference_dimension_opens_a_read_only_measured_value() {
    let (proc, mut ledger) = spawn_live_desktop_with_ledger();
    let client = proc.client();
    let sk = seed_named_rectangle(&client, "DrivenRefPart");
    let d50 = find_dimension(&client, sk, "d50");
    set_dimension_driven_flag(&client, sk, d50.index, true);
    assert_dim_cm(&client, sk, "d50", 1.0, true);
    type_rejected_driven_input(&proc, &mut ledger, "99");
    assert_dim_cm(&client, sk, "d50", 1.0, true);
    assert_rect_span_cm(&client, sk, 0.6, 1.0);
    verify_driven_rejects_expression_edit(&client, sk, d50.index);
}

fn set_dimension_driven_flag(client: &Client<&WireCaller>, sk: i64, dim_index: i64, driven: bool) {
    let args = DriveDimensionArgs {
        sketch_index: sk,
        dimension_index: dim_index,
        set_driven: true,
        driven,
        ..Default::default()
    };
    client.dimension().edit(&args).expect("set driven flag");
}

#[test]
fn native_dimension_dependency_survives_save_close_and_reopen() {
    let dir = TempDir::new().expect("tempdir");
    let (proc, mut ledger) = spawn_live_desktop_with_ledger();
    let client = proc.client();
    let (doc_id, sk) = seed_oblique_dependent_line(&client);
    assert_dim_cm(&client, sk, "d64", 6.0, false);
    assert_dim_cm(&client, sk, "d78", 6.7082, true);
    let saved_path = save_and_close_part(&client, dir.path(), doc_id, sk);
    let reopened_sk = reopen_and_edit_sketch(&client, &saved_path);
    assert_reopened_dependency(&client, reopened_sk);
    drive_named_dimension(&client, reopened_sk, "d63", "40 mm");
    assert_dim_cm(&client, reopened_sk, "d64", 8.0, false);
    assert_dim_cm(&client, reopened_sk, "d78", 8.9443, true);
    exercise_native_os_focus(&proc, &mut ledger);
}

fn assert_reopened_dependency(client: &Client<&WireCaller>, sk: i64) {
    assert_dim_cm(client, sk, "d64", 6.0, false);
    let expr = find_dimension(client, sk, "d64")
        .expression
        .replace(' ', "");
    assert!(
        expr.contains("d63*2"),
        "expected d63*2 expression, got {expr:?}"
    );
}

fn spawn_live_desktop_with_ledger() -> (AppProcess, InputProvenanceLedger) {
    let proc = AppProcess::spawn_with_env(
        LaunchMode::LiveWindowTcp,
        &[],
        &[
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1"),
            ("WAYLAND_DISPLAY", ""),
            ("WINIT_UNIX_BACKEND", "x11"),
        ],
    )
    .expect("spawn live oblikovati desktop window");
    #[cfg(target_os = "linux")]
    {
        let win = proc
            .wait_for_os_window(150)
            .expect("mapped live X11 window");
        assert!(win.bounds[2] >= 640 && win.bounds[3] >= 400);
    }
    (proc, InputProvenanceLedger::new(true))
}

fn exercise_native_os_focus(proc: &AppProcess, ledger: &mut InputProvenanceLedger) {
    #[cfg(target_os = "linux")]
    {
        let win = proc
            .wait_for_os_window(150)
            .expect("mapped live X11 window");
        NativeOsInput::x11_click(ledger, win.center()).expect("x11_click");
        NativeOsInput::x11_key_tap(ledger, KEYSYM_ESCAPE).expect("x11_key_tap");
        ledger.verify_acceptance().expect("strict provenance");
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (proc, ledger);
    }
}

fn type_rejected_driven_input(proc: &AppProcess, ledger: &mut InputProvenanceLedger, text: &str) {
    #[cfg(target_os = "linux")]
    {
        let win = proc
            .wait_for_os_window(150)
            .expect("mapped live X11 window");
        NativeOsInput::x11_click(ledger, win.center()).expect("x11_click");
        NativeOsInput::x11_type_text(ledger, text).expect("x11_type_text");
        NativeOsInput::x11_key_tap(ledger, KEYSYM_ESCAPE).expect("x11_key_tap");
        ledger.verify_acceptance().expect("strict provenance");
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (proc, ledger, text);
    }
}

fn verify_driven_rejects_expression_edit(client: &Client<&WireCaller>, sk: i64, dim_index: i64) {
    let _ = client.dimension().edit(&DriveDimensionArgs {
        sketch_index: sk,
        dimension_index: dim_index,
        expression: "99 mm".into(),
        ..Default::default()
    });
    assert_dim_cm(client, sk, "d50", 1.0, true);
    assert_rect_span_cm(client, sk, 0.6, 1.0);
}

fn verify_history_undo_redo(client: &Client<&WireCaller>, sk: i64) {
    client.transactions().undo().expect("transactions.undo");
    assert_dim_cm(client, sk, "d50", 1.2, false);
    assert_rect_span_cm(client, sk, 0.6, 1.2);

    client.transactions().redo().expect("transactions.redo");
    let d50 = find_dimension(client, sk, "d50");
    assert!(
        (d50.value - 1.6).abs() < CM_TOL,
        "expected 1.6 cm, got {}",
        d50.value
    );
    assert!(
        d50.expression.replace(' ', "").contains("d63*2"),
        "expected retained d63*2 expression, got {:?}",
        d50.expression
    );
    assert_rect_span_cm(client, sk, 0.8, 1.6);
}

fn seed_named_rectangle(client: &Client<&WireCaller>, doc_name: &str) -> i64 {
    create_part_doc(client, doc_name);
    let sk = create_sketch(client, "xy");
    let (lines, pts) = draw_rect_lines(client, sk, 6.0, 10.0);
    constrain_rect_edges(client, sk, &lines, &pts);
    add_named_dim(client, sk, (&pts[0], "horizontal", "6 mm"), "d63", false);
    add_named_dim(client, sk, (&pts[3], "vertical", "10 mm"), "d50", false);
    sk
}

fn draw_rect_lines(
    client: &Client<&WireCaller>,
    sk: i64,
    w: f64,
    h: f64,
) -> ([u64; 4], [[u64; 2]; 4]) {
    let segs = [
        ([0.0, 0.0], [w, 0.0]),
        ([w, 0.0], [w, h]),
        ([w, h], [0.0, h]),
        ([0.0, h], [0.0, 0.0]),
    ];
    let (mut lines, mut pts) = ([0u64; 4], [[0u64; 2]; 4]);
    for (i, (p0, p1)) in segs.into_iter().enumerate() {
        (lines[i], pts[i]) = add_segment_line(client, sk, p0, p1);
    }
    (lines, pts)
}

fn add_segment_line(
    client: &Client<&WireCaller>,
    sk: i64,
    p0: [f64; 2],
    p1: [f64; 2],
) -> (u64, [u64; 2]) {
    let reply = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk,
            kind: "line".into(),
            points: Some(vec![mm_point(p0), mm_point(p1)]),
            ..Default::default()
        })
        .expect("sketch.addEntity(line)");
    let p = reply.point_i_ds.unwrap_or_default();
    (reply.entity_id, [p[0], p[1]])
}

fn constrain_rect_edges(
    client: &Client<&WireCaller>,
    sk: i64,
    lines: &[u64; 4],
    pts: &[[u64; 2]; 4],
) {
    for i in 0..4 {
        let (a, b) = (pts[i][1], pts[(i + 1) % 4][0]);
        if a != b {
            add_geo_constraint(client, sk, "coincident", &[a, b]);
        }
    }
    add_geo_constraint(client, sk, "fix", &[pts[0][0]]);
    add_geo_constraint(client, sk, "horizontal", &[lines[0]]);
    add_geo_constraint(client, sk, "horizontal", &[lines[2]]);
    add_geo_constraint(client, sk, "vertical", &[lines[1]]);
    add_geo_constraint(client, sk, "vertical", &[lines[3]]);
}

fn add_geo_constraint(client: &Client<&WireCaller>, sk: i64, kind: &str, entities: &[u64]) {
    client
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index: sk,
            kind: kind.into(),
            entities: Some(entities.to_vec()),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("constrain.add({kind}) failed: {e}"));
}

fn seed_oblique_dependent_line(client: &Client<&WireCaller>) -> (u64, i64) {
    let doc_id = create_part_doc(client, "DimPersistPart");
    let sk = create_sketch(client, "yz");
    let (_, pts) = add_segment_line(client, sk, [20.0, 20.0], [40.0, 70.0]);
    add_named_dim(client, sk, (&pts, "horizontal", "20 mm"), "d63", false);
    add_named_dim(client, sk, (&pts, "vertical", "50 mm"), "d64", false);
    add_named_dim(client, sk, (&pts, "aligned", "1 mm"), "d78", true);
    assert_dim_cm(client, sk, "d78", 5.3852, true);
    drive_named_dimension(client, sk, "d64", "d63 * 2");
    drive_named_dimension(client, sk, "d63", "30 mm");
    (doc_id, sk)
}

fn add_named_dim(
    client: &Client<&WireCaller>,
    sk: i64,
    (entities, orient, expr): (&[u64], &str, &str),
    target_name: &str,
    driven: bool,
) {
    let args = AddDimensionArgs {
        sketch_index: sk,
        kind: "distance".into(),
        entities: Some(entities.to_vec()),
        orientation: orient.into(),
        expression: expr.into(),
        driven,
        ..Default::default()
    };
    let added = client.dimension().add(&args).expect("dimension.add");
    rename_param(client, &added.parameter, target_name);
}

fn save_and_close_part(client: &Client<&WireCaller>, dir: &Path, doc_id: u64, sk: i64) -> String {
    let _ = client.sketch().exit_edit(&SketchArgs { sketch_index: sk });
    let path = dir
        .join("dependent_sketch.opd")
        .to_string_lossy()
        .into_owned();
    save_and_close_doc(client, doc_id, &path);
    let open = client
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    assert!(open.is_empty());
    path
}

fn save_and_close_doc(client: &Client<&WireCaller>, doc_id: u64, path: &str) {
    client
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: doc_id,
            new_full_document_name: path.into(),
        })
        .expect("documents.save_as");
    client
        .documents()
        .close(&CloseDocumentArgs {
            id: doc_id,
            force: true,
        })
        .expect("documents.close");
}

fn reopen_and_edit_sketch(client: &Client<&WireCaller>, path: &str) -> i64 {
    let open_args = OpenDocumentArgs {
        full_document_name: path.into(),
        ..Default::default()
    };
    client.documents().open(&open_args).expect("documents.open");
    let listed = client.sketch().list().expect("sketch.list");
    let sk = listed
        .sketches
        .as_deref()
        .and_then(|s| s.first())
        .expect("sketch")
        .index;
    client
        .sketch()
        .edit(&SketchArgs { sketch_index: sk })
        .expect("sketch.edit");
    sk
}

fn create_part_doc(client: &Client<&WireCaller>, name: &str) -> u64 {
    client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: name.into(),
            ..Default::default()
        })
        .expect("documents.create")
        .id
}

fn create_sketch(client: &Client<&WireCaller>, plane: &str) -> i64 {
    client
        .sketch()
        .create(&CreateSketchArgs {
            plane: plane.into(),
            ..Default::default()
        })
        .expect("sketch.create")
        .sketch_index
}

fn rename_param(client: &Client<&WireCaller>, old_name: &str, new_name: &str) {
    if old_name == new_name {
        return;
    }
    client
        .parameters()
        .rename(&ParameterRenameArgs {
            name: old_name.into(),
            new_name: new_name.into(),
        })
        .expect("parameters.rename");
}

fn drive_named_dimension(client: &Client<&WireCaller>, _sk: i64, name: &str, expr: &str) {
    client
        .parameters()
        .set(&ParameterSetArgs {
            name: name.into(),
            expression: expr.into(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("parameters.set({name} = {expr:?}) failed: {e}"));
}

fn list_dimensions(client: &Client<&WireCaller>, sk: i64) -> Vec<DimensionInfo> {
    client
        .sketch()
        .dimensions(&SketchArgs { sketch_index: sk })
        .expect("sketch.dimensions")
        .dimensions
        .unwrap_or_default()
}

fn find_dimension(client: &Client<&WireCaller>, sk: i64, name: &str) -> DimensionInfo {
    list_dimensions(client, sk)
        .into_iter()
        .find(|d| d.name == name)
        .unwrap_or_else(|| panic!("expected dimension {name:?} in sketch {sk}"))
}

fn assert_dim_cm(client: &Client<&WireCaller>, sk: i64, name: &str, cm: f64, driven: bool) {
    let dim = find_dimension(client, sk, name);
    assert_eq!(dim.driven, driven, "{name}: expected driven={driven}");
    assert!(
        (dim.value - cm).abs() < CM_TOL,
        "{name}: expected {cm} cm, got {} cm (expr {:?})",
        dim.value,
        dim.expression
    );
}

fn assert_rect_span_cm(client: &Client<&WireCaller>, sk: i64, exp_w: f64, exp_h: f64) {
    let (span_x, span_y) = measure_line_spans_cm(client, sk);
    assert!(
        (span_x - exp_w).abs() < CM_TOL,
        "width span {span_x} != {exp_w}"
    );
    assert!(
        (span_y - exp_h).abs() < CM_TOL,
        "height span {span_y} != {exp_h}"
    );
}

fn measure_line_spans_cm(client: &Client<&WireCaller>, sk: i64) -> (f64, f64) {
    let reply = client
        .sketch()
        .entities(&SketchArgs { sketch_index: sk })
        .expect("sketch.entities");
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for e in reply.entities.unwrap_or_default() {
        if e.kind == "line" {
            collect_entity_xy(e.points.as_deref(), &mut xs, &mut ys);
        }
    }
    (span_of(&xs), span_of(&ys))
}

fn collect_entity_xy(pts: Option<&[Option<Vec<f64>>]>, xs: &mut Vec<f64>, ys: &mut Vec<f64>) {
    for pt in pts.unwrap_or_default().iter().flatten() {
        if pt.len() >= 2 {
            xs.push(pt[0]);
            ys.push(pt[1]);
        }
    }
}

fn span_of(vals: &[f64]) -> f64 {
    let min = vals.iter().copied().fold(f64::INFINITY, f64::min);
    let max = vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    max - min
}

fn capture_png(client: &Client<&WireCaller>, dir: &Path, name: &str) -> Vec<u8> {
    let path = dir.join(format!("{name}.png"));
    let reply = client
        .view()
        .capture_window(&CaptureWindowArgs {
            path: path.to_string_lossy().into_owned(),
        })
        .expect("viewport.captureWindow");
    assert!(reply.width >= 640 && reply.height >= 400);
    decode_png_bytes(&path)
}

fn decode_png_bytes(path: &Path) -> Vec<u8> {
    let file = fs::File::open(path).expect("open PNG");
    let mut reader = png::Decoder::new(std::io::BufReader::new(file))
        .read_info()
        .expect("decode PNG");
    let mut buf = vec![0u8; reader.output_buffer_size().expect("PNG size")];
    let info = reader.next_frame(&mut buf).expect("next PNG frame");
    buf.truncate(info.buffer_size());
    buf
}

fn pixel_diff(a: &[u8], b: &[u8]) -> usize {
    a.as_chunks::<4>()
        .0
        .iter()
        .zip(b.as_chunks::<4>().0)
        .filter(|(pa, pb)| pa[..3] != pb[..3])
        .count()
}
