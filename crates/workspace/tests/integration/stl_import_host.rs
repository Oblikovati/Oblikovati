// SPDX-License-Identifier: GPL-2.0-only
//! `documents.import` of STL files whose shape or header once lost the body.
use crate::{
    host_caller::{call, call_err},
    part_harness::part_mm,
};
use oblikovati_api::wire::*;
use serde_json::{Value, json};
use std::{f32::consts::TAU, path::PathBuf};

type Facet = [[f32; 3]; 3];

/// A closed cylinder (r = 10 mm, h = 5 mm); each cap is a fan of `sides` facets.
fn cylinder(sides: usize) -> Vec<Facet> {
    let rim = |index: usize, z: f32| {
        let angle = TAU * (index % sides) as f32 / sides as f32;
        [10.0 * angle.cos(), 10.0 * angle.sin(), z]
    };
    let slice = |k: usize| {
        let [a, b, c, d] = [rim(k, 0.0), rim(k + 1, 0.0), rim(k, 5.0), rim(k + 1, 5.0)];
        let caps = [[[0.0, 0.0, 0.0], b, a], [[0.0, 0.0, 5.0], c, d]];
        [caps[0], caps[1], [a, b, d], [a, d, c]]
    };
    (0..sides).flat_map(slice).collect()
}

/// A tetrahedron with coordinates of 0 and 2, which have no byte above 127.
fn small_solid() -> Vec<Facet> {
    let [o, x, y, z] = [[0.0; 3], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 2.0]];
    vec![[o, y, x], [o, x, z], [o, z, y], [x, y, z]]
}

fn binary(facets: &[Facet]) -> Vec<u8> {
    let mut bytes = vec![0_u8; 80];
    bytes.extend(u32::try_from(facets.len()).unwrap().to_le_bytes());
    for facet in facets {
        bytes.extend([0_u8; 12]);
        bytes.extend(facet.iter().flatten().flat_map(|value| value.to_le_bytes()));
        bytes.extend([0_u8; 2]);
    }
    bytes
}

fn ascii(facets: &[Facet]) -> Vec<u8> {
    let mut text = String::from("solid part\n");
    for facet in facets {
        text.push_str("facet normal 0 0 0\nouter loop\n");
        for [x, y, z] in facet {
            text.push_str(&format!("vertex {x} {y} {z}\n"));
        }
        text.push_str("endloop\nendfacet\n");
    }
    text.push_str("endsolid part\n");
    text.into_bytes()
}

fn scratch_file(label: &str, bytes: &[u8]) -> PathBuf {
    let name = format!("oblikovati_stl_{}_{label}.stl", std::process::id());
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

/// The reply of the import and the body list after it.
fn import(bytes: &[u8], label: &str) -> (Value, Value) {
    let path = scratch_file(label, bytes);
    let mut part = part_mm();
    let host = part.host();
    let reply = call(
        &host,
        METHOD_DOCUMENTS_IMPORT,
        json!({"path": path, "format": "stl"}),
    );
    let bodies = call(&host, METHOD_BODY_LIST, json!({}))["bodies"].clone();
    std::fs::remove_file(&path).unwrap();
    (reply, bodies)
}

/// Each closed file is a solid with the volume that its facets enclose.
fn assert_one_solid(bytes: &[u8], faces: usize, label: &str) {
    let (reply, bodies) = import(bytes, label);
    assert_eq!(bodies.as_array().map_or(0, Vec::len), 1, "{label}");
    assert_eq!(bodies[0]["faces"], faces, "{label}");
    assert_eq!(reply["bodyCount"], 1, "{label}");
    assert_eq!([&reply["solid"], &bodies[0]["solid"]], [true; 2], "{label}");
}

#[test]
fn a_vertex_with_many_edges_gives_a_body() {
    for sides in [16, 17, 64] {
        let label = format!("{sides} sides");
        assert_one_solid(&binary(&cylinder(sides)), 4 * sides, &label);
    }
}

#[test]
fn a_binary_file_without_a_high_byte_is_not_read_as_text() {
    let bytes = binary(&small_solid());
    assert!(bytes[..134].iter().all(|byte| *byte <= 127));
    assert_one_solid(&bytes, 4, "binary");
    assert_one_solid(&ascii(&small_solid()), 4, "ASCII");
}

/// The body volume in cubic millimeters and its shells.
fn volume_and_shells(facets: &[Facet], label: &str) -> (f64, Value) {
    let path = scratch_file(label, &binary(facets));
    let mut part = part_mm();
    let host = part.host();
    let args = json!({"path": path, "format": "stl"});
    call(&host, METHOD_DOCUMENTS_IMPORT, args);
    std::fs::remove_file(&path).unwrap();
    let size = call(&host, METHOD_BODY_PHYSICAL_PROPS, json!({"bodyIndex": 0}));
    let shells = call(&host, METHOD_BODY_SHELLS, json!({"bodyIndex": 0}));
    (
        size["volumeMm3"].as_f64().unwrap(),
        shells["shells"].clone(),
    )
}

/// A right-angled tetrahedron with three sides of `size` from the point (`at`, `at`, `at`).
fn tetrahedron(at: f32, size: f32) -> Vec<Facet> {
    let place = |facet: Facet| facet.map(|point| point.map(|value| at + value * size / 2.0));
    small_solid().into_iter().map(place).collect()
}

#[test]
fn separate_shells_of_one_file_are_solids() {
    let two = [tetrahedron(0.0, 6.0), tetrahedron(20.0, 12.0)].concat();
    let (volume, shells) = volume_and_shells(&two, "two shells");
    assert_eq!(shells.as_array().unwrap().len(), 2, "{shells}");
    assert!(
        shells
            .as_array()
            .unwrap()
            .iter()
            .all(|shell| shell["closed"] == true)
    );
    assert!((volume - (36.0 + 288.0)).abs() < 1e-3, "{volume}");
}

#[test]
fn a_shell_inside_another_one_is_a_void() {
    let hollow = [tetrahedron(0.0, 60.0), tetrahedron(5.0, 6.0)].concat();
    let (volume, shells) = volume_and_shells(&hollow, "void");
    assert_eq!(shells.as_array().unwrap().len(), 2, "{shells}");
    assert!((volume - (36_000.0 - 36.0)).abs() < 1e-1, "{volume}");
}

#[test]
fn a_file_with_a_hole_stays_a_surface() {
    let path = scratch_file("hole", &binary(&small_solid()[..3]));
    let mut part = part_mm();
    let host = part.host();
    let args = json!({"path": path, "format": "stl"});
    let reply = call(&host, METHOD_DOCUMENTS_IMPORT, args);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(reply["solid"], false, "{reply}");
}

#[test]
fn a_file_without_facets_gives_an_error_and_no_feature() {
    let path = scratch_file("empty", &binary(&[]));
    let mut part = part_mm();
    let host = part.host();
    let args = json!({"path": path, "format": "stl"});
    let error = call_err(&host, METHOD_DOCUMENTS_IMPORT, args);
    std::fs::remove_file(&path).unwrap();
    assert!(error.contains("empty.stl"), "{error}");
    let tree = call(&host, METHOD_MODEL_TREE, json!({}));
    assert_eq!(tree["features"].as_array().map_or(0, Vec::len), 0, "{tree}");
}
