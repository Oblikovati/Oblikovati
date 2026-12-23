// SPDX-License-Identifier: GPL-2.0-only
//! The active design view of an assembly changes the scene that the window draws (#4428).

use super::{MemoryDocumentFiles, call_wire, lock_gui_runtime};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::*;
use oblikovati_gui::GuiShellAction;
use serde_json::{Value, json};

type Desktop = DesktopRuntime<MemoryDocumentFiles>;

fn create(desktop: &mut Desktop, kind: &str) -> Value {
    let request = json!({"type": kind, "name": kind});
    call_wire(desktop, METHOD_DOCUMENTS_CREATE, request)["id"].clone()
}

fn place(desktop: &mut Desktop, document: &Value, x: f64) -> Value {
    let at = [
        1., 0., 0., x, 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    let request = json!({"document": document, "name": format!("Cube:{x}"), "transform": at});
    call_wire(desktop, METHOD_ASSEMBLY_PLACE, request)["occurrence"]["id"].clone()
}

/// Cubes of 2 cm at x = 0 and x = 4, and an active design view.
fn two_cubes() -> (Desktop, [Value; 2], Value) {
    let mut desktop = Desktop::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let part = create(&mut desktop, "part");
    let cube = json!({"kind": "block", "min": [0, 0, 0], "max": [2, 2, 2]});
    let handle = call_wire(&mut desktop, METHOD_BREP_CREATE_PRIMITIVE, cube)["handle"].clone();
    let base = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
    call_wire(&mut desktop, METHOD_FEATURES_ADD, base);
    create(&mut desktop, "assembly");
    let cubes = [0.0, 4.0].map(|x| place(&mut desktop, &part, x));
    let captured = call_wire(
        &mut desktop,
        METHOD_DESIGN_REPS_CAPTURE,
        json!({"name": "V"}),
    );
    let view = captured["representation"]["id"].clone();
    call_wire(
        &mut desktop,
        METHOD_DESIGN_REPS_ACTIVATE,
        json!({"id": view}),
    );
    desktop.sync_display_from_workspace().unwrap();
    (desktop, cubes, view)
}

/// The colors of the triangles that are left and right of x = 3.
fn colors(desktop: &mut Desktop) -> [Vec<[f32; 4]>; 2] {
    assert!(desktop.sync_display_from_workspace().unwrap());
    let shown = &desktop.current_scene().triangles;
    [false, true].map(|right| {
        let side = shown
            .iter()
            .filter(|it| (it.positions[0][0] > 3.0) == right);
        let mut found: Vec<[f32; 4]> = side.map(|it| it.color).collect();
        found.dedup();
        found
    })
}

fn x_range(desktop: &mut Desktop) -> [f32; 2] {
    assert!(desktop.sync_display_from_workspace().unwrap());
    let shown = &desktop.current_scene().triangles;
    let xs = shown.iter().flat_map(|it| it.positions).map(|at| at[0]);
    xs.fold([f32::MAX, f32::MIN], |[lo, hi], x| [lo.min(x), hi.max(x)])
}

#[test]
fn an_appearance_of_the_active_view_colors_only_its_component() {
    let _lease = lock_gui_runtime();
    let (mut desktop, [left, _], view) = two_cubes();
    let default = desktop.current_scene().triangles[0].color;
    let listed = call_wire(&mut desktop, METHOD_APPEARANCES_LIST, json!({}));
    let look = listed["appearances"].as_array().unwrap().iter().find(|it| {
        it["geometry"]["opacity"] == 1.0 && it["base"]["color"]["r"] != it["base"]["color"]["b"]
    });
    let look = look.unwrap();
    let paint = |id: &Value| json!({"rep": view, "occurrence": left, "appearanceId": id});
    call_wire(
        &mut desktop,
        METHOD_DESIGN_REPS_SET_APPEARANCE,
        paint(&look["id"]),
    );
    let base = &look["base"];
    let cell = |name: &str| {
        let shown = base["color"][name].as_f64().unwrap() * base["weight"].as_f64().unwrap();
        shown as f32
    };
    let [painted, plain] = colors(&mut desktop);
    assert_eq!(plain, [default]);
    let [found] = painted.as_slice() else {
        panic!("expected one color, got {painted:?}")
    };
    for (found, expected) in found.iter().zip([cell("r"), cell("g"), cell("b"), 1.0]) {
        assert!((found - expected).abs() < 1e-6, "{painted:?} for {look}");
    }
    call_wire(
        &mut desktop,
        METHOD_DESIGN_REPS_SET_APPEARANCE,
        paint(&json!("")),
    );
    assert_eq!(colors(&mut desktop), [[default], [default]]);
}

#[test]
fn a_section_of_the_active_view_cuts_the_scene_until_the_view_goes_away() {
    let _lease = lock_gui_runtime();
    let (mut desktop, _, view) = two_cubes();
    let plane = json!({"origin": [5, 0, 0], "normal": [3, 0, 0]});
    let section = json!({"rep": view, "plane": plane});
    call_wire(&mut desktop, METHOD_DESIGN_REPS_ADD_SECTION, section);
    assert_eq!(x_range(&mut desktop), [0.0, 5.0]);
    assert_eq!(desktop.design_view_planes().len(), 1, "a pick uses it too");
    call_wire(&mut desktop, METHOD_DESIGN_REPS_DELETE, json!({"id": view}));
    assert_eq!(x_range(&mut desktop), [0.0, 6.0]);
}

#[test]
fn finish_sketch_leaves_a_sketch_of_an_assembly() {
    let _lease = lock_gui_runtime();
    let (mut desktop, _, _) = two_cubes();
    call_wire(&mut desktop, METHOD_SKETCH_CREATE, json!({"plane": "XY"}));
    desktop.sync_display_from_workspace().unwrap();
    assert!(desktop.frame.in_sketch);
    desktop.run_action(&GuiShellAction::FinishSketch).unwrap();
    desktop.sync_display_from_workspace().unwrap();
    assert_eq!(desktop.status_message(), "Finished sketch");
    assert!(!desktop.frame.in_sketch);
}
