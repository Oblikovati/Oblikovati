// SPDX-License-Identifier: GPL-2.0-only
//! A dense STL with many coplanar triangles imports in linear time (#4410).

use crate::{host_caller::call, mass_rollup_host::create_document, seq_guids::SeqGuids};
use oblikovati_api::wire::*;
use oblikovati_storage::MemoryDocumentFiles;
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

/// Import the box, prepare its display and give the time with the body.
fn import_and_display(path: &Path) -> (Duration, Value) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    create_document(&host, "part", "Dense");
    let start = Instant::now();
    call(
        &host,
        METHOD_DOCUMENTS_IMPORT,
        json!({"path": path, "format": "stl"}),
    );
    let body = call(&host, METHOD_BODY_LIST, json!({}))["bodies"][0].clone();
    let snapshot = ws.active_display_snapshot().unwrap().unwrap();
    let elapsed = start.elapsed();
    let shown: usize = snapshot.faces.iter().map(|face| face.triangles.len()).sum();
    assert_eq!(body["faces"], shown, "one display triangle for each facet");
    (elapsed, body)
}

fn best_time(squares: usize) -> Duration {
    let name = format!("oblikovati_dense_{}_{squares}.stl", std::process::id());
    let path = std::env::temp_dir().join(name);
    write_stl(&path, &box_triangles(squares));
    let runs = [(); 3].map(|()| import_and_display(&path));
    std::fs::remove_file(&path).unwrap();
    let triangles = 12 * squares * squares;
    for (_, body) in &runs {
        assert_eq!(body["faces"], triangles, "{squares} squares");
        assert_eq!(body["edges"], triangles * 3 / 2, "{squares} squares");
    }
    runs.iter().map(|(time, _)| *time).min().unwrap()
}

#[test]
fn import_time_of_a_dense_box_does_not_grow_quadratically() {
    let small = best_time(12);
    let large = best_time(36);
    // Nine times the triangles: linear work gives a ratio near 9, quadratic work gives 81.
    let ratio = large.as_secs_f64() / small.as_secs_f64();
    assert!(ratio < 27.0, "{small:?} -> {large:?}: ratio {ratio:.1}");
}

#[test]
fn tmp_measure() {
    let path = std::env::temp_dir().join(format!("oblikovati_m_{}.stl", std::process::id()));
    write_stl(&path, &box_triangles(65));
    for _ in 0..3 {
        let mut ws = Workspace::new(MemoryDocumentFiles::default());
        let mut guids = SeqGuids::default();
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
        create_document(&host, "part", "Dense");
        let start = Instant::now();
        let r = call(
            &host,
            METHOD_DOCUMENTS_IMPORT,
            json!({"path": path, "format": "stl"}),
        );
        let a = start.elapsed();
        call(&host, METHOD_BODY_LIST, json!({}));
        let b = start.elapsed();
        ws.active_display_snapshot().unwrap().unwrap();
        println!(
            "MEASURE import {a:?} list {b:?} shown {:?} {r}",
            start.elapsed()
        );
    }
}
