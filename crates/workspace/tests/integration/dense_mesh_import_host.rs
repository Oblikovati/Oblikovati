// SPDX-License-Identifier: GPL-2.0-only
//! A dense STL with many coplanar triangles imports, gives its datum shapes, and answers a vertex
//! pick in linear time (#4410).

use crate::{host_caller::call, mass_rollup_host::create_document, seq_guids::SeqGuids};
use oblikovati_api::wire::*;
use oblikovati_command_core::SelectorKind;
use oblikovati_storage::NativeDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};
use std::{path::Path, time::Duration, time::Instant};

const SIDE_MM: f32 = 40.0;

/// A closed box with `squares` x `squares` squares of two triangles on each side.
fn box_triangles(squares: usize) -> Vec<[[f32; 3]; 3]> {
    let step = SIDE_MM / squares as f32;
    let mut triangles = Vec::with_capacity(12 * squares * squares);
    for side in 0..6 {
        for cell in 0..squares * squares {
            let (i, j) = (cell / squares, cell % squares);
            let corner = |di: usize, dj: usize| {
                side_point(side, (i + di) as f32 * step, (j + dj) as f32 * step)
            };
            let [a, b, c, d] = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
            triangles.extend([[a, b, c], [a, c, d]]);
        }
    }
    triangles
}

/// Sides 0..3 are at zero and sides 3..6 are at the far end of axis `side % 3`.
fn side_point(side: usize, u: f32, v: f32) -> [f32; 3] {
    let axis = side % 3;
    let mut point = [0.0; 3];
    point[axis] = if side < 3 { 0.0 } else { SIDE_MM };
    point[(axis + 1) % 3] = u;
    point[(axis + 2) % 3] = v;
    point
}

fn write_stl(path: &Path, triangles: &[[[f32; 3]; 3]]) {
    let mut bytes = vec![b' '; 80];
    bytes.extend((triangles.len() as u32).to_le_bytes());
    for triangle in triangles {
        bytes.extend([0_u8; 12]);
        bytes.extend(
            triangle
                .iter()
                .flatten()
                .flat_map(|value| value.to_le_bytes()),
        );
        bytes.extend([0_u8; 2]);
    }
    std::fs::write(path, bytes).unwrap();
}

/// The measured parts of the work, in the order of the times in a `Run`.
const PARTS: [&str; 3] = ["import and display", "datum bounds", "vertex pick"];

/// The time of each part, and the row of the body.
type Run = ([Duration; PARTS.len()], Value);

fn timed<T>(work: impl FnOnce() -> T) -> (Duration, T) {
    let start = Instant::now();
    let result = work();
    (start.elapsed(), result)
}

/// Import the box and do the work of the desktop that reads all its vertices.
fn measured_run(path: &Path) -> Run {
    let mut ws = Workspace::new(NativeDocumentFiles);
    let (import, body) = timed(|| import_and_display(&mut ws, path));
    let (bounds, datums) = timed(|| ws.shown_datums().unwrap());
    // An axis goes past the box of 4 cm by a part of its size, thus the bounds are those of the mesh.
    let axis = datums.iter().find(|(name, _)| name == "origin/axis/z");
    assert!(axis.unwrap().1[1][2] > 5.0, "{axis:?}");
    let sight = [[0.0, 0.0, 100.0], [0.0, 0.0, -1.0]];
    let (pick, corner) = timed(|| {
        let all = [([0.0, 1000.0], false)];
        ws.pick_active_item(SelectorKind::Vertex, sight, &all, [0.01, 0.0])
    });
    let corner = corner.unwrap().expect("the corner of the box");
    let corner: Vec<f64> = corner.split(',').map(|it| it.parse().unwrap()).collect();
    assert!(corner[0] == 0.0 && corner[1] == 0.0 && (corner[2] - 4.0).abs() < 1e-6);
    ([import, bounds, pick], body)
}

fn import_and_display(ws: &mut Workspace<NativeDocumentFiles>, path: &Path) -> Value {
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(ws, &mut guids, "0.171.0");
    create_document(&host, "part", "Dense");
    let axis = json!({"ref": "origin/axis/z", "visible": true});
    call(&host, METHOD_WORK_FEATURES_SET_VISIBLE, axis);
    call(
        &host,
        METHOD_DOCUMENTS_IMPORT,
        json!({"path": path, "format": "stl"}),
    );
    let body = call(&host, METHOD_BODY_LIST, json!({}))["bodies"][0].clone();
    let snapshot = ws.active_display_snapshot().unwrap().unwrap();
    let shown: usize = snapshot.faces.iter().map(|face| face.triangles.len()).sum();
    assert_eq!(body["faces"], shown, "one display triangle for each facet");
    body
}

/// The shortest time of each part, because another process can only make a run longer.
fn best_times(squares: usize) -> [Duration; PARTS.len()] {
    let name = format!("oblikovati_dense_{}_{squares}.stl", std::process::id());
    let path = std::env::temp_dir().join(name);
    write_stl(&path, &box_triangles(squares));
    let runs = [(); 3].map(|()| measured_run(&path));
    std::fs::remove_file(&path).unwrap();
    let triangles = 12 * squares * squares;
    for (_, body) in &runs {
        assert_eq!(body["faces"], triangles, "{squares} squares");
        assert_eq!(body["edges"], triangles * 3 / 2, "{squares} squares");
    }
    std::array::from_fn(|part| runs.iter().map(|(times, _)| times[part]).min().unwrap())
}

#[test]
fn the_work_on_a_dense_box_does_not_grow_quadratically() {
    let (small, large) = (best_times(12), best_times(36));
    for (part, (small, large)) in PARTS.iter().zip(small.iter().zip(&large)) {
        // Nine times the triangles: linear work gives a ratio near 9, quadratic work gives 81.
        let ratio = large.as_secs_f64() / small.as_secs_f64();
        assert!(
            ratio < 27.0,
            "{part}: {small:?} -> {large:?}: ratio {ratio:.1}"
        );
    }
}

#[test]
fn forty_by_forty_box_import_and_datum_bounds_stay_fast() {
    let squares = 40;
    let triangles = 12 * squares * squares;
    let name = format!("oblikovati_dense_40x40_{}.stl", std::process::id());
    let path = std::env::temp_dir().join(name);
    write_stl(&path, &box_triangles(squares));
    let ([import, bounds, pick], body) = measured_run(&path);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(body["faces"], triangles, "40x40 box = 19,200 triangles");
    assert_eq!(body["edges"], triangles * 3 / 2);
    // Regression guard for #4410: previously 20k triangles took ~8s in datum bounds alone.
    assert!(
        import < Duration::from_secs(10),
        "40x40 import+display took {import:?} (expected < 10s in debug)"
    );
    assert!(
        bounds < Duration::from_secs(1),
        "40x40 datum bounds took {bounds:?} (expected < 1s in debug)"
    );
    assert!(
        pick < Duration::from_secs(2),
        "40x40 vertex pick took {pick:?} (expected < 2s in debug)"
    );
}

#[test]
fn sixty_five_by_sixty_five_box_stays_responsive_after_import() {
    let squares = 65;
    let triangles = 12 * squares * squares;
    assert_eq!(triangles, 50_700);
    let name = format!("oblikovati_dense_65x65_{}.stl", std::process::id());
    let path = std::env::temp_dir().join(name);
    write_stl(&path, &box_triangles(squares));

    let mut ws = Workspace::new(NativeDocumentFiles);
    let mut guids = SeqGuids::default();
    let doc_id = {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
        let id = create_document(&host, "part", "Dense50k");
        let axis = json!({"ref": "origin/axis/z", "visible": true});
        call(&host, METHOD_WORK_FEATURES_SET_VISIBLE, axis);
        id
    };
    let (import, body) = timed(|| {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
        call(
            &host,
            METHOD_DOCUMENTS_IMPORT,
            json!({"path": &path, "format": "stl"}),
        );
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"][0].clone()
    });
    let (display, snapshot) = timed(|| ws.active_display_snapshot().unwrap().unwrap());
    let shown: usize = snapshot.faces.iter().map(|face| face.triangles.len()).sum();
    assert_eq!(body["faces"], triangles, "65x65 box = 50,700 triangles");
    assert_eq!(body["edges"], triangles * 3 / 2);
    assert_eq!(shown, triangles, "one display triangle for each facet");

    let (bounds, datums) = timed(|| ws.shown_datums().unwrap());
    let axis = datums.iter().find(|(name, _)| name == "origin/axis/z");
    assert!(axis.unwrap().1[1][2] > 5.0, "{axis:?}");

    let (camera, ()) = timed(|| {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
        call(
            &host,
            METHOD_VIEW_SET_CAMERA,
            json!({
                "document": doc_id,
                "eye": [15.0, 12.0, 10.0],
                "target": [2.0, 2.0, 2.0],
                "up": [0.0, 0.0, 1.0],
                "fov": 0.785
            }),
        );
    });
    let sight = [[0.0, 0.0, 100.0], [0.0, 0.0, -1.0]];
    let (pick, corner) = timed(|| {
        let all = [([0.0, 1000.0], false)];
        ws.pick_active_item(SelectorKind::Vertex, sight, &all, [0.01, 0.0])
    });
    std::fs::remove_file(&path).unwrap();
    let corner = corner.unwrap().expect("the corner of the box");
    let corner: Vec<f64> = corner.split(',').map(|it| it.parse().unwrap()).collect();
    assert!(corner[0] == 0.0 && corner[1] == 0.0 && (corner[2] - 4.0).abs() < 1e-6);

    eprintln!(
        "50,700-tri (65x65) timings: import={import:?}, display={display:?}, bounds={bounds:?}, camera={camera:?}, pick={pick:?}"
    );
    assert!(
        import < Duration::from_secs(25),
        "65x65 import took {import:?} (expected < 25s in debug)"
    );
    assert!(
        display < Duration::from_secs(5),
        "65x65 display snapshot took {display:?} (expected < 5s in debug)"
    );
    assert!(
        bounds < Duration::from_secs(1),
        "65x65 datum bounds took {bounds:?} (expected < 1s in debug)"
    );
    assert!(
        camera < Duration::from_secs(1),
        "65x65 view.setCamera took {camera:?} (expected < 1s in debug)"
    );
    assert!(
        pick < Duration::from_secs(5),
        "65x65 vertex pick took {pick:?} (expected < 5s in debug)"
    );
}
