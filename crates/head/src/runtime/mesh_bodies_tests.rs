// SPDX-License-Identifier: GPL-2.0-only
//! The bodies of mesh tools on the live runtime: what stays after a merge, and which mesh a click
//! on a border selects (#4405).
use crate::runtime::{
    DesktopRuntime,
    tests::{call_wire, part_panel_picks_tests::frame},
};
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD, METHOD_MODEL_TREE, METHOD_TRANSACTION_UNDO,
    METHOD_VIEW_SET_CAMERA,
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;
use std::fmt::Write;

pub(super) type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// Flat squares with a side of 2 cm as separate meshes, each with its first corner at an X of
/// `starts`. The camera looks down on them.
pub(super) fn runtime_over_meshes(starts: &[f64]) -> Runtime {
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let part = json!({ "type": "part", "name": "Meshes" });
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    for x in starts {
        add_mesh(&mut rt, &[*x]);
    }
    let camera = json!({
        "eye": [3.0, 1.0, 20.0], "target": [3.0, 1.0, 0.0], "up": [0, 1, 0], "fov": 0.6
    });
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, camera);
    frame(&mut rt);
    rt
}

/// One mesh with a square at each X of `starts`.
pub(super) fn add_mesh(rt: &mut Runtime, starts: &[f64]) {
    let mut text = String::from("solid mesh\n");
    for x in starts {
        let [a, b] = [[*x, 0.0], [x + 2.0, 0.0]];
        let [c, d] = [[x + 2.0, 2.0], [*x, 2.0]];
        for corners in [[a, b, c], [a, c, d]] {
            text.push_str("facet normal 0 0 1\nouter loop\n");
            for [x, y] in corners {
                writeln!(text, "vertex {x} {y} 0").unwrap();
            }
            text.push_str("endloop\nendfacet\n");
        }
    }
    let args = json!({ "path": text + "endsolid mesh\n", "solid": false });
    call_wire(
        rt,
        METHOD_FEATURES_ADD,
        json!({ "kind": "mesh", "args": args }),
    );
}

/// The number of bodies in the model and in the browser.
fn bodies(rt: &mut Runtime) -> [i64; 2] {
    let tree = call_wire(rt, METHOD_MODEL_TREE, json!({}));
    rt.refresh_document_projection();
    let browser = rt
        .build_frame_commands()
        .browser
        .expect("the browser of an open part");
    let listed = i64::try_from(browser.surface_bodies.len()).unwrap();
    [tree["bodies"].as_i64().expect("a number of bodies"), listed]
}

fn body_at(rt: &mut Runtime, x: f64) -> Option<String> {
    let pixel = rt.badge_pixel([x, 1.0, 0.0]).expect("a place in the view");
    let hit = rt.pick_surface_at(pixel).expect("a pick");
    hit.map(|hit| hit.body_key)
}

/// A merge kept two of three meshes in the view when a click gave it the wrong one.
#[test]
fn a_merge_replaces_all_its_meshes_and_an_undo_gives_them_back() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_meshes(&[0.0, 2.2, 4.4]);
    let keys = [1.0, 3.2, 5.4].map(|x| body_at(&mut rt, x).expect("a mesh"));
    let before = bodies(&mut rt);
    assert_eq!(before, [3, 3]);
    let args = json!({ "operation": "merge", "surfaces": keys });
    call_wire(
        &mut rt,
        METHOD_FEATURES_ADD,
        json!({ "kind": "editMesh", "args": args }),
    );
    frame(&mut rt);
    let merged = bodies(&mut rt);
    assert_eq!(merged, [1, 1]);
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    frame(&mut rt);
    assert_eq!(bodies(&mut rt), before);
}

/// The borders are 2 mm apart. The pixel of a border can have its middle beside the mesh: then it
/// selects nothing, and never the other mesh.
#[test]
fn a_click_on_one_of_two_near_borders_selects_the_mesh_below_the_pointer() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_meshes(&[0.0, 2.2]);
    let [left, right] = [1.0, 3.2].map(|x| body_at(&mut rt, x).expect("a mesh"));
    assert_ne!(left, right);
    for (border, step, own) in [(2.0, -1, &left), (2.2, 1, &right)] {
        let [x, y] = rt.badge_pixel([border, 1.0, 0.0]).expect("a place");
        let mut at = |x| rt.pick_surface_at([x, y]).unwrap().map(|hit| hit.body_key);
        assert_eq!(at(x + step).as_ref(), Some(own), "one pixel inside");
        assert!(at(x).is_none_or(|found| found == *own), "on the border");
    }
}

#[test]
fn a_click_reverses_only_the_clicked_component_of_a_mesh() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_meshes(&[]);
    add_mesh(&mut rt, &[0.0, 3.0]);
    frame(&mut rt);
    rt.start_command("Surface.MeshReverse").unwrap();
    frame(&mut rt);
    assert!(rt.shell.property_panel().active_spec().is_none());
    let prompt = "Reverse Mesh Orientation: Click on a component of a mesh";
    assert_eq!(rt.status_message(), prompt);
    let click = |rt: &mut Runtime, x: f64| {
        let pixel = rt.badge_pixel([x, 1.0, 0.0]).expect("a place in the view");
        assert!(rt.try_route_evaluation_click(pixel, false));
        frame(rt);
    };
    click(&mut rt, 2.5);
    assert_eq!(
        rt.status_message(),
        prompt,
        "a click between the components"
    );
    click(&mut rt, 4.0);
    assert_eq!(rt.status_message(), "Reverse Mesh Orientation: 1 component");
    assert_eq!(bodies(&mut rt), [1, 1], "the result replaces the mesh");
}
