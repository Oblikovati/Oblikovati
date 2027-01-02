// SPDX-License-Identifier: GPL-2.0-only
//! The browser tells which work features are hidden, and shows a hidden one again (#4432).
use super::{
    call_wire,
    model_selection_tests::{Runtime, runtime_over_box},
};
use oblikovati_api::wire::{
    METHOD_FEATURES_ADD, METHOD_WORK_PLANES_CREATE, METHOD_WORK_PLANES_LIST,
    METHOD_WORK_PLANES_REDEFINE,
};
use oblikovati_command_core::OriginItem;
use oblikovati_foundation::DatumFeatureId;
use oblikovati_gui::{GuiBrowserChoice, GuiModelBrowser, GuiShellAction};
use serde_json::json;

fn browser(rt: &mut Runtime) -> GuiModelBrowser {
    rt.step_frame([1280, 800], [1.0; 2], 0.016).expect("frame");
    rt.build_frame_commands().browser.expect("browser")
}

fn choose(rt: &mut Runtime, choice: GuiBrowserChoice) {
    let document = rt.workspace.active_document_id().expect("a document").raw();
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
}

/// The browser row of the last feature of `kind`.
fn row(rt: &mut Runtime, kind: &str) -> DatumFeatureId {
    let rows = browser(rt).features;
    let row = rows.iter().rfind(|row| row.kind == kind);
    row.unwrap_or_else(|| panic!("kind {kind:?}: expected a row, got {rows:?}"))
        .id
}

fn hide_and_show(rt: &mut Runtime, feature: DatumFeatureId) {
    assert!(!browser(rt).hidden_datums.contains(&feature));
    for visible in [false, true] {
        choose(rt, GuiBrowserChoice::DatumVisible { feature, visible });
        let is_hidden = browser(rt).hidden_datums.contains(&feature);
        assert_eq!(is_hidden, !visible, "{}", rt.status_message);
    }
}

#[test]
fn a_work_plane_loses_and_gets_its_mark() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let plane = json!({"kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "5 mm"});
    call_wire(&mut rt, METHOD_WORK_PLANES_CREATE, plane);
    let plane = row(&mut rt, "Work Plane");
    hide_and_show(&mut rt, plane);
}

#[test]
fn a_coordinate_system_can_be_hidden_and_its_items_can_be_selected() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    call_wire(
        &mut rt,
        METHOD_FEATURES_ADD,
        json!({"kind": "ucs", "args": {}}),
    );
    let feature = row(&mut rt, "UCS");
    hide_and_show(&mut rt, feature);
    let item = OriginItem::XyPlane;
    choose(&mut rt, GuiBrowserChoice::UcsItem { feature, item });
    let expected = format!("ucs/{}/plane/xy", feature.0);
    assert_eq!(
        rt.selected_model_items(),
        [expected],
        "{}",
        rt.status_message
    );
}

#[test]
fn an_assembly_keeps_the_size_of_its_origin_items() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    call_wire(&mut rt, "documents.create", json!({"type": "assembly"}));
    assert_eq!(browser(&mut rt).fixed_origin_items, Some([].into()));
    let (item, automatic) = (OriginItem::YzPlane, false);
    choose(
        &mut rt,
        GuiBrowserChoice::OriginAutoResize { item, automatic },
    );
    let fixed = browser(&mut rt).fixed_origin_items;
    assert_eq!(fixed, Some([item].into()), "{}", rt.status_message);
}

/// The size that the view shows for the first work plane of the part.
fn shown_width(rt: &mut Runtime, plane: DatumFeatureId) -> f64 {
    let shown = rt
        .workspace
        .shown_datums()
        .expect("the shown work features");
    let name = format!("plane/{}", plane.0);
    let found = shown.iter().find(|(reference, _)| *reference == name);
    let (_, corners) = found.unwrap_or_else(|| panic!("no {name} in {shown:?}"));
    (corners[2][0] - corners[0][0]).abs()
}

#[test]
fn a_work_plane_follows_the_model_after_auto_resize_and_stops_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let plane = json!({"kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "5 mm"});
    call_wire(&mut rt, METHOD_WORK_PLANES_CREATE, plane);
    let feature = row(&mut rt, "Work Plane");
    let fixed = shown_width(&mut rt, feature);
    assert_eq!(
        browser(&mut rt).plane_auto_resize.get(&feature),
        Some(&false)
    );
    for automatic in [true, false] {
        choose(
            &mut rt,
            GuiBrowserChoice::PlaneAutoResize { feature, automatic },
        );
        let shown = browser(&mut rt).plane_auto_resize;
        assert_eq!(
            shown.get(&feature),
            Some(&automatic),
            "{}",
            rt.status_message
        );
        assert_eq!(shown_width(&mut rt, feature) == fixed, !automatic);
    }
}

#[test]
fn an_origin_plane_and_an_origin_axis_keep_a_constant_size_in_the_document() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let items = [OriginItem::XyPlane, OriginItem::XAxis];
    for (item, automatic) in items.into_iter().flat_map(|it| [(it, false), (it, true)]) {
        choose(
            &mut rt,
            GuiBrowserChoice::OriginAutoResize { item, automatic },
        );
        let fixed = browser(&mut rt).fixed_origin_items.unwrap();
        assert_eq!(fixed.contains(&item), !automatic, "{}", rt.status_message);
        rt.start_command("Edit.Undo").expect("undo");
        let fixed = browser(&mut rt).fixed_origin_items.unwrap();
        assert_eq!(fixed.contains(&item), automatic, "Undo of {item:?}");
        rt.start_command("Edit.Redo").expect("redo");
    }
}

fn heights(rt: &mut Runtime) -> Vec<f64> {
    let list = call_wire(rt, METHOD_WORK_PLANES_LIST, json!({}));
    let planes = list["planes"].as_array().expect("planes").iter();
    let own = planes.filter(|plane| plane["isOrigin"] != true);
    own.map(|plane| plane["origin"][2].as_f64().expect("a height"))
        .collect()
}

/// The flag had no row, and a grounded plane moved with its source (#4432).
#[test]
fn a_grounded_plane_stays_until_undo_removes_the_flag() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let low = json!({"kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "5 mm"});
    let low = call_wire(&mut rt, METHOD_WORK_PLANES_CREATE, low);
    let high = json!({"kind": "plane-offset", "refs": [low["ref"]], "offset": "5 mm"});
    call_wire(&mut rt, METHOD_WORK_PLANES_CREATE, high);
    let feature = row(&mut rt, "Work Plane");
    let grounded = true;
    choose(
        &mut rt,
        GuiBrowserChoice::PlaneGrounded { feature, grounded },
    );
    assert!(browser(&mut rt).grounded_planes.contains(&feature));
    let raised = json!({"index": low["index"], "scalars": [{"index": 0, "value": "2 cm"}]});
    call_wire(&mut rt, METHOD_WORK_PLANES_REDEFINE, raised.clone());
    assert_eq!(heights(&mut rt), [2.0, 1.0]);
    for (command, grounded, expected) in [
        ("Edit.Undo", true, [0.5, 1.0]),
        ("Edit.Undo", false, [0.5, 1.0]),
        ("Edit.Redo", true, [0.5, 1.0]),
        ("Edit.Redo", true, [2.0, 1.0]),
    ] {
        rt.start_command(command).expect(command);
        assert_eq!(heights(&mut rt), expected, "{command}");
        let shown = browser(&mut rt).grounded_planes;
        assert_eq!(shown.contains(&feature), grounded, "{command}");
    }
}
