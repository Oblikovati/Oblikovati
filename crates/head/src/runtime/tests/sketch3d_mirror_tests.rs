// SPDX-License-Identifier: GPL-2.0-only
//! 3D Mirror over the box of the pick tests, with a line from (3, -1) to (3, 2) beside it.

use super::super::{
    call_wire,
    part_panel_picks_tests::{click_at, runtime_over_box},
};
use super::start;
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::METHOD_SKETCH3_D_ENTITIES;
use oblikovati_command_core::OriginItem;
use oblikovati_gui::{GuiBrowserChoice, PropertyPanelEvent, Sketch3DPanelKind};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

const GEOMETRY_PROMPT: &str = "Select geometry to mirror";
const PLANE_PROMPT: &str = "Select plane to mirror about";

fn over_line() -> Runtime {
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.Line");
    click_at(&mut rt, [3.0, -1.0]);
    click_at(&mut rt, [3.0, 2.0]);
    start(&mut rt, "Sketch3D.Mirror");
    rt
}

fn choose_yz(rt: &mut Runtime) {
    assert!(rt.try_route_sketch3d_browser_choice(&GuiBrowserChoice::Origin(OriginItem::YzPlane)));
}

fn can_apply(rt: &Runtime) -> bool {
    let spec = rt.shell().property_panel().active_spec().expect("palette");
    spec.actions.can_apply && spec.is_valid()
}

fn lines(rt: &mut Runtime) -> Vec<[[f64; 3]; 2]> {
    let reply = call_wire(rt, METHOD_SKETCH3_D_ENTITIES, json!({"sketchIndex": 0}));
    let all = reply["entities"].as_array().cloned().unwrap_or_default();
    let lines = all.into_iter().filter(|it| it["kind"] == "line");
    let ends = lines.map(|it| serde_json::from_value(it["points"].clone()).expect("two ends"));
    ends.collect()
}

#[test]
fn apply_makes_the_copy_and_leaves_an_empty_palette() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_line();
    assert_eq!(rt.status_message(), GEOMETRY_PROMPT);
    click_at(&mut rt, [3.0, 1.5]);
    assert!(!can_apply(&rt), "no plane");
    assert_eq!(rt.status_message(), GEOMETRY_PROMPT);
    assert!(rt.mirrored_outlines().is_empty());
    choose_yz(&mut rt);
    assert!(can_apply(&rt));
    assert_eq!(rt.status_message(), PLANE_PROMPT);
    let preview = rt.mirrored_outlines().concat();
    rt.handle_property_panel_event(&PropertyPanelEvent::Apply);
    let [source, copy] = lines(&mut rt)[..] else {
        panic!("expected 2 lines");
    };
    let negative = source.map(|[x, y, z]| [-x, y, z]);
    assert_eq!((copy, preview), (negative, vec![negative]));
    assert_eq!(rt.active_sketch3d_panel(), Some(Sketch3DPanelKind::Mirror));
    assert!(!can_apply(&rt) && rt.mirrored_outlines().is_empty());
    assert_eq!(rt.status_message(), GEOMETRY_PROMPT);
    let document = rt.workspace().active_document_id().expect("part");
    rt.workspace_mut().undo(document).expect("one step");
    assert_eq!(lines(&mut rt).len(), 1);
}

#[test]
fn the_field_of_the_palette_keeps_the_focus_until_the_user_leaves_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_line();
    click_at(&mut rt, [3.0, 1.5]);
    let focus = |rt: &Runtime| {
        rt.shell()
            .property_panel()
            .active_selector()
            .map(str::to_owned)
    };
    assert_eq!(focus(&rt).as_deref(), Some("entities"));
    // A plane goes to its own field, and a second one replaces the first.
    choose_yz(&mut rt);
    let xz = GuiBrowserChoice::Origin(OriginItem::XzPlane);
    assert!(rt.try_route_sketch3d_browser_choice(&xz));
    assert_eq!(rt.sketch3d_panels.selector_picks("plane").len(), 1);
    assert_eq!(rt.sketch3d_panels.selector_picks("entities").len(), 1);
    let axis = GuiBrowserChoice::Origin(OriginItem::XAxis);
    assert!(
        !rt.try_route_sketch3d_browser_choice(&axis),
        "an axis is no plane"
    );
    let field_id = "entities".to_owned();
    let event = PropertyPanelEvent::SelectorActivated {
        field_id,
        kind: oblikovati_command_core::SelectorKind::SketchEntity,
    };
    rt.handle_property_panel_event(&event);
    assert_eq!(rt.status_message(), GEOMETRY_PROMPT);
    click_at(&mut rt, [3.0, 1.5]);
    assert!(rt.sketch3d_panels.selector_picks("entities").is_empty());
}

#[test]
fn done_makes_no_copy_and_the_menu_offers_mirror_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_line();
    click_at(&mut rt, [3.0, 1.5]);
    let cue = rt.spatial_pick_cue().expect("the cue names the curve");
    assert!(cue.candidates[0].starts_with("1. Curve ("), "{cue:?}");
    choose_yz(&mut rt);
    rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert_eq!(rt.status_message(), "Ready");
    assert_eq!(lines(&mut rt).len(), 1);
    click_at(&mut rt, [3.0, 1.5]);
    let rows = rt.spatial_mark_rows();
    assert!(
        rows.iter().any(|row| row.label == "Repeat Mirror"),
        "{rows:?}"
    );
}
