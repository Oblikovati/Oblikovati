// SPDX-License-Identifier: GPL-2.0-only
//! The browser tells which work features are hidden, and shows a hidden one again (#4432).
use super::{
    call_wire,
    model_selection_tests::{Runtime, runtime_over_box},
};
use oblikovati_api::wire::{METHOD_FEATURES_ADD, METHOD_WORK_PLANES_CREATE};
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
fn an_origin_plane_keeps_a_constant_size_in_the_document() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let item = oblikovati_command_core::OriginItem::XyPlane;
    for automatic in [false, true] {
        choose(
            &mut rt,
            GuiBrowserChoice::OriginAutoResize { item, automatic },
        );
        let fixed = browser(&mut rt).fixed_origin_planes.unwrap();
        assert_eq!(fixed.contains(&item), !automatic, "{}", rt.status_message);
    }
}
