// SPDX-License-Identifier: GPL-2.0-only
//! The window of Subdiv Check Model, which is beside the panel of a tool (#4405).
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};
use oblikovati_gui::{
    GuiCommandState, GuiFrameEngine, GuiFrameRequest, GuiShellAction, PropertyPanelEvent,
};

const TITLE: &str = "Subdiv Check Model";

fn window(count: usize) -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Surface.SubdivCheckModel", TITLE);
    spec.actions.ok_label = "Close";
    let note = PanelControlSpec::Note {
        id: "count".into(),
        text: format!("Triangles: {count}"),
    };
    spec.sections.push(PanelSection {
        id: "results".into(),
        title: "Results".into(),
        collapsed: false,
        controls: vec![note],
    });
    spec
}

fn request() -> GuiFrameRequest {
    GuiFrameRequest {
        extent: [1280, 720],
        events: Vec::new(),
        status: None,
        delta_seconds: 1. / 60.,
        framebuffer_scale: [1., 1.],
        commands: GuiCommandState {
            document: Some(1),
            subdiv_check: Some(window(2)),
            ..Default::default()
        },
    }
}

fn shown(engine: &mut GuiFrameEngine, request: &GuiFrameRequest) -> Vec<String> {
    engine.frame(request).unwrap();
    let widgets = engine.frame(request).unwrap().accessible_widgets;
    widgets.into_iter().map(|widget| widget.label).collect()
}

#[test]
fn the_window_follows_the_host_and_gives_its_own_action() {
    let _guard = crate::sketch_marks::GUI_CONTEXT.lock().unwrap();
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = request();
    assert!(shown(&mut engine, &request).contains(&"Triangles: 2".into()));
    request.commands.subdiv_check = Some(window(1));
    assert!(shown(&mut engine, &request).contains(&"Triangles: 1".into()));
    let given = crate::sketch_marks::click(&mut engine, &mut request, "Close");
    assert_eq!(given, [GuiShellAction::SubdivCheck(PropertyPanelEvent::Ok)]);
    request.commands.subdiv_check = None;
    assert!(!shown(&mut engine, &request).contains(&"Triangles: 1".into()));
}
