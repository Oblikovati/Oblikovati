// SPDX-License-Identifier: GPL-2.0-only
//! The user makes a work plane in an assembly and holds components on it (#4428, #4433).

use super::{
    assembly_panel_picks_tests::{Runtime, runtime_over_two_boxes},
    part_panel_picks_tests::frame,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DatumFeatureId;
use oblikovati_gui::{GuiBrowserChoice, GuiBrowserFeature, GuiShellAction, PropertyPanelEvent};

fn change(rt: &mut Runtime, field: &str, value: PanelValue) {
    let field_id = field.to_owned();
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged { field_id, value });
}

fn choose(rt: &mut Runtime, choice: GuiBrowserChoice) {
    let document = rt.workspace().active_document_id().unwrap().raw();
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
    frame(rt);
}

/// The browser row of a plane 45 mm from YZ, made with the panel of the ribbon command.
fn with_plane() -> (Runtime, GuiBrowserFeature) {
    let mut rt = runtime_over_two_boxes();
    rt.handle_shell_action(&GuiShellAction::Command("Work.Plane"));
    assert!(rt.active_part_panel().is_some(), "{}", rt.status_message());
    let base = PanelValue::Selection(vec!["origin/plane/yz".into()]);
    change(&mut rt, "base_plane", base);
    change(&mut rt, "distance", PanelValue::Expression("45 mm".into()));
    rt.commit_part_panel(false).expect("a work plane");
    frame(&mut rt);
    let rows = rt.frame.projection.browser_features();
    assert_eq!(rows.len(), 1, "{}", rt.status_message());
    let row = rows[0].clone();
    (rt, row)
}

fn shown(rt: &mut Runtime) -> usize {
    rt.workspace.shown_datums().expect("work features").len()
}

#[test]
fn the_ribbon_command_makes_a_plane_that_the_browser_can_hide() {
    let (mut rt, row) = with_plane();
    assert_eq!(row.kind, "Work Plane");
    assert_eq!(shown(&mut rt), 1);
    let feature: DatumFeatureId = row.id;
    choose(
        &mut rt,
        GuiBrowserChoice::DatumVisible {
            feature,
            visible: false,
        },
    );
    assert_eq!(shown(&mut rt), 0, "{}", rt.status_message());
    frame(&mut rt);
    let browser = rt.build_frame_commands().browser.expect("the browser");
    assert!(browser.hidden_datums.contains(&feature));
}

#[test]
fn a_click_on_the_row_gives_the_plane_to_the_relationship_window() {
    let (mut rt, row) = with_plane();
    rt.start_command("Assembly.Constraint").expect("the window");
    frame(&mut rt);
    choose(&mut rt, GuiBrowserChoice::ToggleFeatureSelection(row.id));
    let window = rt.build_frame_commands().relationship_window;
    let draft = window.and_then(|window| window.draft).expect("a draft");
    let side = &draft.sides[0][0];
    assert_eq!((side.component, side.label.as_str()), (0, "Work Plane"));
    assert_eq!(side.entity, format!("plane/{}", row.id.0));
}

#[test]
fn delete_in_the_browser_removes_the_plane() {
    let (mut rt, row) = with_plane();
    let choice = GuiBrowserChoice::DeleteItems {
        sketches: Vec::new(),
        features: vec![row.id],
    };
    choose(&mut rt, choice);
    let rows = rt.frame.projection.browser_features();
    assert!(rows.is_empty(), "{}", rt.status_message());
}
