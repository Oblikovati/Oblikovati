// SPDX-License-Identifier: GPL-2.0-only
//! A laser scan in the real window: attach, picture, save, open again, and pick (#4390).
use crate::automation::{Window, capture};
use serde_json::{Value, json};
use std::{
    f32::consts::{PI, TAU},
    io::BufRead,
    path::Path,
    time::Instant,
};

const RINGS: u32 = 400;

/// A colored sphere with a radius of 40 mm as a binary PLY file.
fn write_sphere(file: &Path, rings: u32) -> u32 {
    let count = rings * rings;
    let mut bytes = format!(
        "ply\nformat binary_little_endian 1.0\nelement vertex {count}\nproperty float x\nproperty float y\nproperty float z\nproperty uchar red\nproperty uchar green\nproperty uchar blue\nend_header\n"
    )
    .into_bytes();
    for index in 0..count {
        let down = (index / rings) as f32 / rings as f32 * PI;
        let around = (index % rings) as f32 / rings as f32 * TAU;
        let unit = [
            down.sin() * around.cos(),
            down.sin() * around.sin(),
            down.cos(),
        ];
        bytes.extend(unit.iter().flat_map(|cell| (cell * 40.).to_le_bytes()));
        bytes.extend(unit.map(|cell| ((cell + 1.) * 127.) as u8));
    }
    std::fs::write(file, bytes).unwrap();
    count
}

fn differs(before: &[u8], after: &[u8]) -> bool {
    let changed = before.iter().zip(after).filter(|(a, b)| a != b).count();
    changed > before.len() / 20
}

#[test]
fn the_window_draws_a_scan_that_stays_after_save_and_open() {
    let folder = tempfile::tempdir().unwrap();
    let target = std::env::var_os("OBK_SCAN_CAPTURE").map(std::path::PathBuf::from);
    let pictures = target.as_deref().unwrap_or(folder.path());
    let rings = std::env::var("OBK_SCAN_RINGS").map_or(RINGS, |text| text.parse().unwrap());
    let (scan, saved) = (
        folder.path().join("ball.ply"),
        folder.path().join("ball.opd"),
    );
    let count = write_sphere(&scan, rings);
    let mut window = Window::open();
    window
        .call("documents.create", json!({"type": "part", "name": "Ball"}))
        .unwrap();
    let view = json!({"eye": [0, -20, 0], "target": [0, 0, 0], "up": [0, 0, 1], "fov": 0.7});
    window.call("view.setCamera", view.clone()).unwrap();
    capture(&mut window, &pictures.join("settle.png"));
    let empty = capture(&mut window, &pictures.join("empty.png"));
    let started = Instant::now();
    let info = window
        .call("pointClouds.attach", json!({"fullFileName": scan}))
        .unwrap();
    println!("attach: {:?}", started.elapsed());
    assert_eq!(
        (&info["name"], &info["totalPointCount"]),
        (&json!("Cloud1"), &json!(count))
    );
    let started = Instant::now();
    let shown = capture(&mut window, &pictures.join("shown.png"));
    println!("first picture: {:?}", started.elapsed());
    let started = Instant::now();
    capture(&mut window, &pictures.join("shown.png"));
    println!("next picture: {:?}", started.elapsed());
    assert!(differs(&empty, &shown), "the scan is in the picture");
    let started = Instant::now();
    let crop = json!({"cloud": "Cloud1", "min": [-9, -9, 0], "max": [9, 9, 9]});
    window.call("pointClouds.addCrop", crop).unwrap();
    let cropped = capture(&mut window, &pictures.join("cropped.png"));
    println!("crop: {:?}", started.elapsed());
    assert!(differs(&shown, &cropped), "the crop is in the picture");

    let id = active_document(&mut window);
    let started = Instant::now();
    window
        .call(
            "documents.saveAs",
            json!({"document": id, "newFullDocumentName": saved}),
        )
        .unwrap();
    println!("save: {:?}", started.elapsed());
    window
        .call("documents.close", json!({"document": id}))
        .unwrap();
    std::fs::remove_file(&scan).unwrap();
    let started = Instant::now();
    window
        .call(
            "documents.open",
            json!({"fullDocumentName": saved, "visible": true}),
        )
        .unwrap();
    println!("open: {:?}", started.elapsed());
    window.call("view.setCamera", view).unwrap();
    capture(&mut window, &pictures.join("settle.png"));
    let opened = capture(&mut window, &pictures.join("opened.png"));
    assert!(differs(&empty, &opened) && differs(&shown, &opened));
    pick_the_scan(&mut window, count);
}

fn active_document(window: &mut Window) -> Value {
    let list = window.call("documents.list", json!({})).unwrap();
    list["documents"][0]["id"].clone()
}

fn pick_the_scan(window: &mut Window, count: u32) {
    let pick = json!({"pickId": "probe", "accepts": ["pointCloud"]});
    window.call("interaction.beginPick", pick).unwrap();
    let click = json!({"x": 700, "y": 400, "button": "left"});
    window.call("viewport.click", click).unwrap();
    let mut line = String::new();
    window.lines.read_line(&mut line).unwrap();
    let event: Value = serde_json::from_str(&line).unwrap();
    let found = event.to_string();
    assert!(
        found.contains("viewport.picked") && found.contains("Cloud1"),
        "{found}"
    );
    let event = &event["event"];
    let index = event["pointIndices"][0].as_u64();
    assert!(
        index.is_some_and(|index| index < u64::from(count)),
        "{found}"
    );
}
