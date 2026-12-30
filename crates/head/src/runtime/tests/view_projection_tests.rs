// SPDX-License-Identifier: GPL-2.0-only
//! Curve Planarize takes the direction of the camera when the user chooses the view (#4405).

use super::part_panel_picks_tests::runtime_over_box;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};

#[test]
fn the_view_choice_gives_the_direction_of_the_camera_to_the_tool() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    rt.start_command("Surface.PlanarizeCurve").unwrap();
    rt.workspace.camera_mut().eye = [3.0, 4.0, 50.0];
    rt.workspace.camera_mut().target = [1.0, 4.0, 10.0];
    let mut direction_after = |choice: &str| {
        let event = PropertyPanelEvent::FieldChanged {
            field_id: "projection".into(),
            value: PanelValue::Choice(choice.into()),
        };
        rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(event));
        let tool = rt.workspace.repl().active_tool().expect("tool");
        tool.commit_values().get("viewDirection").cloned()
    };
    assert_eq!(direction_after("Axis"), None);
    let along_view = PanelValue::Text("2,0,40".into());
    assert_eq!(direction_after("View"), Some(along_view));
}
