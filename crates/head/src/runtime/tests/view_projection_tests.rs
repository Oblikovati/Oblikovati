// SPDX-License-Identifier: GPL-2.0-only
//! Curve Planarize takes the direction of the camera when the user chooses the view (#4405).

use super::part_panel_picks_tests::runtime_over_box;
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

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

/// The plane of Subdiv Planarize Edges is along the view until the user chooses another one.
#[test]
fn the_plane_of_the_subdivision_tools_starts_with_the_view() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    rt.workspace.camera_mut().eye = [0.0, 7.0, 0.0];
    rt.workspace.camera_mut().target = [0.0; 3];
    rt.start_command("Surface.SubdivPlanarizeEdges").unwrap();
    let tool = rt.workspace.repl().active_tool().expect("tool");
    let values = tool.commit_values();
    let along_view = PanelValue::Text("0,7,0".into());
    assert_eq!(values.get("viewDirection"), Some(&along_view));
    let chosen = PanelValue::Choice("Planarize Edges".into());
    assert_eq!(values.get("operation"), Some(&chosen));
}

/// A second choice of the same panel can read the view too.
#[test]
fn align_to_curve_gets_the_direction_when_the_user_selects_the_view() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    rt.start_command("Surface.SubdivAlignToCurve").unwrap();
    rt.workspace.camera_mut().eye = [0.0, 7.0, 0.0];
    rt.workspace.camera_mut().target = [0.0; 3];
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "curveProjection".into(),
        value: PanelValue::Choice("View".into()),
    });
    let values = rt
        .workspace
        .repl()
        .active_tool()
        .expect("tool")
        .commit_values();
    let along_view = PanelValue::Text("0,7,0".into());
    assert_eq!(values.get("viewDirection"), Some(&along_view));
}

/// Project starts with the view, thus it needs the direction before the user makes a choice.
#[test]
fn project_has_the_direction_from_its_start_and_reads_it_again_on_refresh() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    let look_from = |rt: &mut Runtime, eye: [f64; 3]| {
        rt.workspace.camera_mut().eye = eye;
        rt.workspace.camera_mut().target = [0.0; 3];
    };
    let direction = |rt: &Runtime| {
        let tool = rt.workspace.repl().active_tool().expect("tool");
        tool.commit_values().get("viewDirection").cloned()
    };
    look_from(&mut rt, [0.0, 0.0, 9.0]);
    rt.start_command("Surface.ProjectCos").unwrap();
    assert_eq!(direction(&rt), Some(PanelValue::Text("0,0,9".into())));
    look_from(&mut rt, [5.0, 0.0, 0.0]);
    assert_eq!(direction(&rt), Some(PanelValue::Text("0,0,9".into())));
    let event = PropertyPanelEvent::FieldChanged {
        field_id: "refreshVector".into(),
        value: PanelValue::Toggle(true),
    };
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(event));
    assert_eq!(direction(&rt), Some(PanelValue::Text("5,0,0".into())));
}
