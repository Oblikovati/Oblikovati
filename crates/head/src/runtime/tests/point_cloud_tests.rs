// SPDX-License-Identifier: GPL-2.0-only
//! What the view and a pick get from the laser scans of a part (#4390).

use super::call_wire;
use crate::runtime::DesktopRuntime;
use oblikovati_api::{types::ORTHOGRAPHIC_PROJECTION, wire::*};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiBrowserChoice, GuiShellAction};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn frame(rt: &mut Runtime) {
    rt.step_frame([1280, 800], [1.0, 1.0], 1.0 / 60.0).unwrap();
}

/// Look down on a cube of 2 cm at the origin, and on three red scan points at `z` centimeters:
/// at x = 0, 0.5, and 3 cm.
fn runtime_over_scan(z: f64) -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let part = json!({"type": "part", "name": "Scanned"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    let cube = json!({"kind": "block", "min": [-1, -1, -1], "max": [1, 1, 1]});
    let handle = call_wire(&mut rt, METHOD_BREP_CREATE_PRIMITIVE, cube)["handle"].clone();
    let base = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
    call_wire(&mut rt, METHOD_FEATURES_ADD, base);
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("scan.xyz");
    let rows = [0.0, 5.0, 30.0].map(|x| format!("{x} 0 {} 255 0 0\n", z * 10.0));
    std::fs::write(&file, rows.concat()).unwrap();
    let scan = json!({"name": "Scan", "fullFileName": file});
    call_wire(&mut rt, METHOD_POINT_CLOUDS_ATTACH, scan);
    frame(&mut rt);
    let view = json!({
        "eye": [0, 0, 20], "target": [0, 0, 0], "up": [0, 1, 0], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, view);
    frame(&mut rt);
    rt
}

fn pick(rt: &mut Runtime, x: i32, accepts: Value) -> Option<ViewportPickedEvent> {
    let pick = json!({"pickId": "p", "accepts": accepts});
    call_wire(rt, METHOD_INTERACTION_BEGIN_PICK, pick);
    let click = json!({"x": x, "y": 400, "button": "left"});
    call_wire(rt, METHOD_VIEWPORT_CLICK, click);
    frame(rt);
    rt.take_viewport_pick_events().pop()
}

fn shown(rt: &mut Runtime) -> Option<Vec<f32>> {
    let points = rt.take_point_cloud()?;
    assert!(points.iter().all(|point| point.color == [255, 0, 0]));
    Some(points.iter().map(|point| point.at[0]).collect())
}

#[test]
fn the_view_gets_the_scan_again_only_after_a_change_of_the_scan_or_the_clipping() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_scan(1.0);
    assert_eq!(shown(&mut rt), Some(vec![0.0, 0.5, 3.0]));
    let plane = json!({"origin": [0, 0, 5], "normal": [0, 0, 1]});
    call_wire(&mut rt, METHOD_WORK_PLANES_LIST, json!({}));
    frame(&mut rt);
    assert_eq!(shown(&mut rt), None);
    let clip = |plane: Value| json!({"planes": [plane], "capVisible": false});
    call_wire(&mut rt, METHOD_VIEW_SET_CLIPPING_PLANES, clip(plane));
    assert_eq!(shown(&mut rt), Some(vec![0.0, 0.5, 3.0]));
    let side = json!({"origin": [1, 0, 0], "normal": [1, 0, 0]});
    call_wire(&mut rt, METHOD_VIEW_SET_CLIPPING_PLANES, clip(side));
    assert_eq!(shown(&mut rt), Some(vec![0.0, 0.5]));
    let hide = json!({"name": "Scan", "visible": false});
    call_wire(&mut rt, METHOD_POINT_CLOUDS_SET_VISIBLE, hide);
    assert_eq!(shown(&mut rt), Some(Vec::new()));
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    assert_eq!(shown(&mut rt), Some(Vec::new()));
}

#[test]
fn a_pick_gives_the_cloud_and_the_number_of_the_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_scan(1.0);
    for accepts in [json!([]), json!(["pointCloud"])] {
        let event = pick(&mut rt, 640, accepts).expect("a scan point is on the face");
        assert_eq!(event.point_cloud, "Scan");
        assert_eq!(event.point_indices, Some(vec![0]));
        assert!((event.point[2] - 1.0).abs() < 1e-9, "{event:?}");
        assert!(event.face_key.is_empty());
    }
    let face = pick(&mut rt, 640, json!(["face"])).expect("the face");
    assert!(face.point_cloud.is_empty() && !face.face_key.is_empty());
}

#[test]
fn a_face_in_front_hides_the_scan_from_a_pick() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_scan(0.0);
    assert_eq!(pick(&mut rt, 640, json!(["pointCloud"])), None);
    let hint = rt.status_message().to_owned();
    assert!(hint.contains("scan point"), "{hint}");
    assert!(
        !pick(&mut rt, 640, json!([]))
            .expect("the face")
            .face_key
            .is_empty()
    );
}

#[test]
fn zoom_all_includes_the_scan() {
    let _lease = crate::test_context::acquire();
    let rt = runtime_over_scan(0.0);
    let corners = rt.point_cloud_corners();
    assert!(corners.contains(&[3.0, 0.0, 0.0]) && corners.contains(&[0.0; 3]));
}

/// Type the two fields of the panel and press OK; returns the status text.
fn attach(rt: &mut Runtime, file: &str, name: &str) -> String {
    rt.start_command("Shell.AttachPointCloud").unwrap();
    rt.edit_shell_panel_field("scan_file", PanelValue::Text(file.into()));
    rt.edit_shell_panel_field("scan_name", PanelValue::Text(name.into()));
    let _ = rt.apply_shell_panel();
    frame(rt);
    rt.status_message().to_owned()
}

#[test]
fn the_ribbon_panel_attaches_a_scan_that_the_browser_can_hide_and_delete() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_scan(1.0);
    let refused = attach(&mut rt, "/no/such/scan.xyz", "");
    assert!(refused.contains("/no/such/scan.xyz"), "{refused}");
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("wall.xyz");
    std::fs::write(
        &file,
        "0 0 0
1 0 0
",
    )
    .unwrap();
    attach(&mut rt, file.to_str().unwrap(), "Wall");
    let rows = |rt: &mut Runtime| {
        frame(rt);
        rt.scan_rows(&mut Vec::new())
    };
    let found = rows(&mut rt);
    assert_eq!(
        (found.len(), found[1].name.as_str(), found[1].points),
        (2, "Wall", 2)
    );
    let document = rt.workspace.active_document_id().unwrap().raw();
    let mut choose = |choice| {
        rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
        rows(&mut rt)
    };
    let hide = GuiBrowserChoice::ScanVisible {
        name: "Wall".into(),
        visible: false,
    };
    assert!(!choose(hide)[1].visible);
    assert_eq!(choose(GuiBrowserChoice::DeleteScan("Wall".into())).len(), 1);
}
