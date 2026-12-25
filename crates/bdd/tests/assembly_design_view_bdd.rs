// SPDX-License-Identifier: GPL-2.0-only
//! The live window shows a cut from a sketch of the assembly, and then the appearance and the
//! section plane of the active design view (#4428).
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{types::ORTHOGRAPHIC_PROJECTION, wire::*};
use oblikovati_bdd::BddWorld;
use serde_json::{Value, json};
use std::{fs::File, io::BufReader, path::PathBuf};

/// Channels of a painted pixel are far apart; the default grey of a component is not.
const PAINTED_SPREAD: u8 = 25;

fn call(world: &BddWorld, method: &str, request: Value) -> Value {
    let app = world.app().expect("live app");
    let reply = app
        .call_wire(method, request.to_string().as_bytes())
        .unwrap_or_else(|e| panic!("{method} {request}: {e}"));
    serde_json::from_slice(&reply).expect("JSON reply")
}

fn create(world: &BddWorld, kind: &str) -> Value {
    let request = json!({"type": kind, "name": kind});
    call(world, METHOD_DOCUMENTS_CREATE, request)["id"].clone()
}

/// Two blocks of 2 cm at x = 0 and x = 4 in one assembly.
fn build_assembly(world: &BddWorld) -> Value {
    let part = create(world, "part");
    let block = json!({"kind": "block", "min": [0, 0, 0], "max": [2, 2, 2]});
    let handle = call(world, METHOD_BREP_CREATE_PRIMITIVE, block)["handle"].clone();
    let base = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
    call(world, METHOD_FEATURES_ADD, base);
    create(world, "assembly");
    let blocks = [0.0, 4.0].map(|x| {
        let at = [
            1., 0., 0., x, 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ];
        let request = json!({"document": part, "name": format!("Block:{x}"), "transform": at});
        call(world, METHOD_ASSEMBLY_PLACE, request)["occurrence"]["id"].clone()
    });
    blocks[0].clone()
}

fn cut_with_assembly_sketch(world: &BddWorld) {
    let made = call(world, METHOD_SKETCH_CREATE, json!({"plane": "XY"}));
    let sketch = made["sketchIndex"].clone();
    let circle = json!({
        "sketchIndex": sketch, "kind": "circle", "points": [[5, 1]], "radius": "6 mm",
    });
    call(world, METHOD_SKETCH_ADD_ENTITY, circle);
    let cut = json!({
        "sketchIndex": sketch, "profileIndex": 0, "distance": 2, "operation": "cut",
    });
    let made = call(world, METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE, cut);
    assert!(made["feature"].get("health").is_none(), "{made}");
}

fn look_from_above(world: &BddWorld) {
    let camera = json!({
        "eye": [9, -9, 14], "target": [3, 1, 1], "up": [0, 0, 1], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    call(world, METHOD_VIEW_SET_CAMERA, camera);
}

/// A strong color of the catalog, thus its pixels differ from the default grey.
fn strong_appearance(world: &BddWorld) -> Value {
    let listed = call(world, METHOD_APPEARANCES_LIST, json!({}));
    let spread = |look: &Value| {
        let cell = |name: &str| look["base"]["color"][name].as_f64().unwrap_or_default();
        cell("r") - cell("g").max(cell("b"))
    };
    let looks = listed["appearances"].as_array().expect("appearances");
    let opaque = looks.iter().filter(|it| it["geometry"]["opacity"] == 1.0);
    let strongest = opaque.max_by(|a, b| spread(a).total_cmp(&spread(b)));
    strongest.expect("an appearance")["id"].clone()
}

/// The number of pixels with a strong red color, and the number that are not the background.
fn count_pixels(world: &BddWorld, name: &str) -> [usize; 2] {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.png"));
    let request = json!({"path": path});
    call(world, METHOD_VIEWPORT_CAPTURE, request);
    let file = File::open(&path).unwrap_or_else(|e| panic!("capture {path:?}: {e}"));
    let mut reader = png::Decoder::new(BufReader::new(file))
        .read_info()
        .expect("PNG header");
    let mut pixels = vec![0; reader.output_buffer_size().expect("PNG size")];
    let frame = reader.next_frame(&mut pixels).expect("PNG pixels");
    let size = frame.color_type.samples();
    let rows: Vec<&[u8]> = pixels[..frame.buffer_size()].chunks(size).collect();
    let red = |it: &&&[u8]| it[0].saturating_sub(it[1].max(it[2])) > PAINTED_SPREAD;
    let lit = |it: &&&[u8]| it[0] > 120;
    [
        rows.iter().filter(red).count(),
        rows.iter().filter(lit).count(),
    ]
}

#[test]
fn the_window_shows_the_active_design_view_of_an_assembly() {
    let mut world = BddWorld::new();
    world
        .launch_app(&[])
        .expect("launch live oblikovati desktop");
    let left = build_assembly(&world);
    look_from_above(&world);
    let [_, whole] = count_pixels(&world, "assembly_whole");
    cut_with_assembly_sketch(&world);
    let [red, cut] = count_pixels(&world, "assembly_cut");
    assert_ne!(whole, cut, "the hole changes the picture");

    let made = call(&world, METHOD_DESIGN_REPS_CAPTURE, json!({"name": "Shop"}));
    let view = made["representation"]["id"].clone();
    call(&world, METHOD_DESIGN_REPS_ACTIVATE, json!({"id": view}));
    let look = strong_appearance(&world);
    let paint = json!({"rep": view, "occurrence": left, "appearanceId": look});
    call(&world, METHOD_DESIGN_REPS_SET_APPEARANCE, paint);
    let [painted, _] = count_pixels(&world, "assembly_painted");
    assert!(
        painted > red + 1000,
        "{look}: {red} red pixels, then {painted}"
    );

    let plane = json!({"origin": [5, 0, 0], "normal": [1, 0, 0]});
    let section = json!({"rep": view, "plane": plane});
    call(&world, METHOD_DESIGN_REPS_ADD_SECTION, section);
    let [_, sectioned] = count_pixels(&world, "assembly_sectioned");
    assert_ne!(sectioned, cut, "the section plane changes the picture");
    world.shutdown_app();
}
