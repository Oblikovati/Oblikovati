// SPDX-License-Identifier: GPL-2.0-only
//! Box, Cylinder, Sphere, and Torus: clicks give the shape, and the panel makes the solid (#4432).

use super::{
    call_wire,
    part_panel_picks_tests::selection,
    sketch_tool_input_tests::{Runtime, active_tool, click, entities, frame, press},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::{types::ORTHOGRAPHIC_PROJECTION, wire::*};
use oblikovati_gui::PartPanelKind;
use oblikovati_viewport::ViewportPhysicalKey;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;
use std::f64::consts::PI;

/// One pixel of the test view is about 0.01 cm.
const VOLUME_SHARE: f64 = 0.05;

/// An empty part; the view looks at the XY plane from above.
fn empty_part() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.172.0").unwrap();
    let part = json!({"type": "part", "name": "Primitives"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    let view = json!({
        "eye": [0, 0, 20], "target": [0, 0, 0], "up": [0, 1, 0], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, view);
    frame(&mut rt);
    rt
}

/// Start the command, select the XY plane in the browser, and click the points of the shape.
fn draw(rt: &mut Runtime, shape: &str, points: &[[f64; 2]]) {
    rt.start_command(&format!("Create.Primitive.{shape}"))
        .expect("the primitive");
    let plane = rt.offer_primitive_plane("origin/plane/xy");
    plane.expect("a plane").expect("a sketch on the plane");
    frame(rt);
    for point in points {
        click(rt, *point);
    }
}

fn volume_cm3(rt: &mut Runtime) -> f64 {
    let reply = call_wire(rt, METHOD_BODY_PHYSICAL_PROPS, json!({"bodyIndex": 0}));
    reply["volumeMm3"].as_f64().expect("a volume") / 1000.0
}

fn assert_volume(rt: &mut Runtime, expected: f64) {
    rt.commit_part_panel(false).expect("the solid");
    let volume = volume_cm3(rt);
    let difference = (volume - expected).abs();
    assert!(
        difference < VOLUME_SHARE * expected,
        "{volume} != {expected}"
    );
}

#[test]
fn a_box_and_a_cylinder_open_extrude_without_a_surface_output() {
    let _lease = crate::test_context::acquire();
    for (shape, expected) in [("Box", 4.0), ("Cylinder", PI * 2.0)] {
        let mut rt = empty_part();
        draw(&mut rt, shape, &[[0.0, 0.0], [1.0, 1.0]]);
        assert_eq!(
            rt.active_part_panel(),
            Some(PartPanelKind::Extrude),
            "{shape}"
        );
        assert_eq!(selection(&rt, "profiles").len(), 1, "{shape}");
        let panel = rt.shell().property_panel().active_spec().expect("a panel");
        let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
        assert!(controls.all(|it| !["surface", "primitive"].contains(&it.id())));
        assert_volume(&mut rt, expected);
    }
}

#[test]
fn a_sphere_turns_half_a_disc_about_its_diameter() {
    let _lease = crate::test_context::acquire();
    let mut rt = empty_part();
    draw(&mut rt, "Sphere", &[[0.0, 0.0], [1.5, 0.0]]);
    assert_eq!(
        rt.active_part_panel(),
        Some(PartPanelKind::Revolve),
        "{}",
        rt.status_message()
    );
    assert_volume(&mut rt, 4.0 / 3.0 * PI * 1.5_f64.powi(3));
}

#[test]
fn the_third_click_of_a_torus_gives_the_radius_of_its_section() {
    let _lease = crate::test_context::acquire();
    let mut rt = empty_part();
    draw(&mut rt, "Torus", &[[0.0, 0.0], [2.0, 0.0]]);
    assert_eq!(active_tool(&rt).as_deref(), Some("Sketch.Circle"));
    click(&mut rt, [2.5, 0.0]);
    assert_eq!(rt.active_part_panel(), Some(PartPanelKind::Revolve));
    assert_volume(&mut rt, 2.0 * PI * PI * 2.0 * 0.25);
}

#[test]
fn escape_ends_a_primitive_and_the_next_circle_is_only_a_circle() {
    let _lease = crate::test_context::acquire();
    let mut rt = empty_part();
    rt.start_command("Create.Primitive.Box").expect("the box");
    assert_eq!(
        rt.status_message(),
        "Select a plane or a planar face for the box"
    );
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    assert!(rt.offer_primitive_plane("origin/plane/xy").is_none());
    draw(&mut rt, "Cylinder", &[[0.0, 0.0]]);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    rt.start_command("Sketch.Circle").expect("a circle");
    click(&mut rt, [0.0, 0.0]);
    click(&mut rt, [1.0, 0.0]);
    assert_eq!(entities(&mut rt, "circle").len(), 1);
    assert_eq!(rt.active_part_panel(), None);
}
