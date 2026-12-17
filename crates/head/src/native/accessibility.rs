// SPDX-License-Identifier: GPL-2.0-only
//! Synchronize the native AT-SPI tree with the application bar and rendered GUI widgets.
use super::NativeHeadWindow;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
use crate::accessibility::{
    actions::FrameRequest,
    frame::{FrameControl, FrameSemantics, UiAccessibleNode},
};
use oblikovati_viewport::ViewportEvent;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod requests;

impl NativeHeadWindow {
    #[cfg(target_arch = "wasm32")]
    pub(super) fn update_accessibility(
        &mut self,
        event: Option<&ViewportEvent>,
        commands: &oblikovati_gui::GuiCommandState,
        update: &mut crate::HeadGuiUpdate,
    ) -> Result<(), String> {
        let _ = (event, commands, update);
        Ok(())
    }

    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
    pub(super) fn update_accessibility(
        &mut self,
        event: Option<&ViewportEvent>,
        commands: &oblikovati_gui::GuiCommandState,
        update: &mut crate::HeadGuiUpdate,
    ) -> Result<(), String> {
        self.sync_accessibility_bounds(event)?;
        let Some((controls, popup, focused, prompt)) =
            self.gui.as_ref().and_then(|gui| gui.frame_controls())
        else {
            return Ok(());
        };
        let widgets = self.gui_accessible_widgets();
        self.drain_accessibility_requests(event, update, (popup, focused), prompt.as_ref());
        let title = self.accessibility_title.clone();
        let semantics =
            build_frame_semantics(title, commands, (&controls, popup, prompt), &widgets);
        self.publish_accessibility_semantics(semantics, focused);
        Ok(())
    }

    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
    fn gui_accessible_widgets(&self) -> Vec<oblikovati_gui::GuiAccessibleWidget> {
        self.gui
            .as_ref()
            .map(|gui| gui.accessible_widgets.clone())
            .unwrap_or_default()
    }

    #[cfg(target_os = "linux")]
    fn sync_accessibility_bounds(&mut self, _event: Option<&ViewportEvent>) -> Result<(), String> {
        self.accessibility_bounds = self.view.window_screen_bounds()?;
        Ok(())
    }

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    fn sync_accessibility_bounds(&mut self, _event: Option<&ViewportEvent>) -> Result<(), String> {
        Ok(())
    }

    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
    fn drain_accessibility_requests(
        &mut self,
        event: Option<&ViewportEvent>,
        update: &mut crate::HeadGuiUpdate,
        state: (bool, bool),
        prompt: Option<&oblikovati_gui::GuiClosePrompt>,
    ) {
        self.sync_accessibility_focus(event);
        let (popup, focused) = state;
        let mut context = requests::RequestContext {
            view: &mut self.view,
            gui: &mut self.gui,
            notice: &mut self.command_notice,
            update,
            popup,
            focused,
            prompt,
            answered: false,
        };
        while let Some(request) = next_platform_request(&mut self.accessibility) {
            context.apply(request);
        }
    }

    #[cfg(target_os = "macos")]
    fn sync_accessibility_focus(&mut self, event: Option<&ViewportEvent>) {
        if let (Some(accessibility), Some(ViewportEvent::Focus(is_focused))) =
            (self.accessibility.as_mut(), event)
        {
            accessibility.set_focus(*is_focused);
        }
    }

    #[cfg(any(target_os = "linux", target_os = "windows"))]
    fn sync_accessibility_focus(&mut self, _event: Option<&ViewportEvent>) {}

    #[cfg(target_os = "linux")]
    fn publish_accessibility_semantics(&mut self, semantics: FrameSemantics, focused: bool) {
        let [x1, y1, x2, y2] = self.accessibility_bounds.map(f64::from);
        self.accessibility
            .update(semantics, accesskit::Rect::new(x1, y1, x2, y2), focused);
    }

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    fn publish_accessibility_semantics(&mut self, semantics: FrameSemantics, _focused: bool) {
        if let Some(accessibility) = self.accessibility.as_mut() {
            accessibility.update(semantics);
        }
    }
}

#[cfg(target_os = "linux")]
fn next_platform_request(
    accessibility: &mut crate::accessibility::unix::UnixFrameAccessibility,
) -> Option<FrameRequest> {
    accessibility.next_request()
}

#[cfg(target_os = "windows")]
fn next_platform_request(
    accessibility: &mut Option<crate::accessibility::windows::WindowsFrameAccessibility>,
) -> Option<FrameRequest> {
    accessibility.as_mut()?.next_request()
}

#[cfg(target_os = "macos")]
fn next_platform_request(
    accessibility: &mut Option<crate::runtime::macos_accessibility::MacosFrameAccessibility>,
) -> Option<FrameRequest> {
    accessibility.as_mut()?.next_request()
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn build_frame_semantics(
    title: String,
    commands: &oblikovati_gui::GuiCommandState,
    frame: (
        &oblikovati_gui::GuiWindowControls,
        bool,
        Option<oblikovati_gui::GuiClosePrompt>,
    ),
    widgets: &[oblikovati_gui::GuiAccessibleWidget],
) -> FrameSemantics {
    let (controls, popup, prompt) = frame;
    let window_width = f64::from(controls.bounds[2][2]).max(1.0);
    let ui_nodes = collect_native_ui_nodes(widgets, commands, window_width);
    FrameSemantics {
        title,
        maximized: commands.window_maximized,
        enabled: !popup,
        bounds: controls.bounds.map(|bounds| bounds.map(f64::from)),
        focused: controls.focused.and_then(frame_control),
        prompt,
        ui_nodes,
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn collect_native_ui_nodes(
    widgets: &[oblikovati_gui::GuiAccessibleWidget],
    commands: &oblikovati_gui::GuiCommandState,
    window_width: f64,
) -> Vec<UiAccessibleNode> {
    if !widgets.is_empty() {
        return crate::runtime::accessibility_ui::collect_gui_widgets_ui_nodes(widgets);
    }
    collect_command_state_ui_nodes(commands, window_width)
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn collect_command_state_ui_nodes(
    commands: &oblikovati_gui::GuiCommandState,
    window_width: f64,
) -> Vec<UiAccessibleNode> {
    let mut out = crate::runtime::accessibility_ui::UiNodeCollector::new();
    push_legacy_doc_tabs(&mut out, &commands.documents, window_width.max(1.0));
    let mut row_y = 96.0;
    if let Some(browser) = &commands.browser {
        push_legacy_browser_nodes(&mut out, browser, &mut row_y);
    }
    for doc in commands.drawing_documents.values() {
        push_legacy_drawing_nodes(&mut out, doc, &mut row_y);
    }
    push_legacy_dimension_labels(&mut out, &commands.dimension_labels);
    out.finish()
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn push_legacy_doc_tabs(
    out: &mut crate::runtime::accessibility_ui::UiNodeCollector,
    docs: &[oblikovati_api::wire::DocumentInfo],
    max_w: f64,
) {
    let mut x = 8.0_f64;
    for doc in docs.iter().filter(|d| d.visible) {
        let right = (x + 140.0).min(max_w);
        out.push(&doc.name, accesskit::Role::Tab, [x, 32.0, right, 56.0]);
        x = right + 4.0;
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn push_legacy_dimension_labels(
    out: &mut crate::runtime::accessibility_ui::UiNodeCollector,
    labels: &[oblikovati_gui::GuiDimensionLabel],
) {
    for label in labels {
        let (lx, ly) = (f64::from(label.pixel[0]), f64::from(label.pixel[1]));
        out.push(
            &label.text,
            accesskit::Role::Label,
            [lx - 24.0, ly - 10.0, lx + 24.0, ly + 10.0],
        );
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn push_legacy_browser_nodes(
    out: &mut crate::runtime::accessibility_ui::UiNodeCollector,
    browser: &oblikovati_gui::GuiModelBrowser,
    row_y: &mut f64,
) {
    push_legacy_row(out, &browser.name, row_y);
    let names = browser
        .sketches
        .iter()
        .map(|s| s.name.as_str())
        .chain(browser.features.iter().map(|f| f.name.as_str()))
        .chain(browser.bodies.iter().map(|b| b.name.as_str()))
        .chain(browser.occurrences.iter().map(|o| o.name.as_str()))
        .chain(browser.layers.iter().map(|l| l.name.as_str()));
    for name in names {
        push_legacy_row(out, name, row_y);
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn push_legacy_drawing_nodes(
    out: &mut crate::runtime::accessibility_ui::UiNodeCollector,
    doc: &oblikovati_model::drawing::DrawingDocument,
    row_y: &mut f64,
) {
    for sheet in doc.sheets() {
        push_legacy_row(out, &sheet.name, row_y);
        for view in &sheet.views {
            push_legacy_row(out, &view.name, row_y);
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn push_legacy_row(
    out: &mut crate::runtime::accessibility_ui::UiNodeCollector,
    name: &str,
    row_y: &mut f64,
) {
    let y0 = *row_y;
    out.push(name, accesskit::Role::TreeItem, [8.0, y0, 240.0, y0 + 22.0]);
    *row_y = y0 + 24.0;
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn focus_target(control: FrameControl) -> oblikovati_gui::GuiAccessibleFocus {
    match control {
        FrameControl::Minimize => oblikovati_gui::GuiAccessibleFocus::Frame(0),
        FrameControl::Maximize => oblikovati_gui::GuiAccessibleFocus::Frame(1),
        FrameControl::Close => oblikovati_gui::GuiAccessibleFocus::Frame(2),
        FrameControl::Answer(choice) => oblikovati_gui::GuiAccessibleFocus::ClosePrompt(choice),
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn frame_control(index: usize) -> Option<FrameControl> {
    match index {
        0 => Some(FrameControl::Minimize),
        1 => Some(FrameControl::Maximize),
        2 => Some(FrameControl::Close),
        _ => None,
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn dispatch_control(control: FrameControl, update: &mut crate::HeadGuiUpdate) {
    match control {
        FrameControl::Minimize => {
            update.window_action = Some(oblikovati_gui::GuiWindowAction::Minimize)
        }
        FrameControl::Maximize => {
            update.window_action = Some(oblikovati_gui::GuiWindowAction::ToggleMaximize)
        }
        FrameControl::Close => update.actions.push(oblikovati_gui::GuiShellAction::Exit),
        FrameControl::Answer(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accesskit::Role;
    use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};
    use oblikovati_foundation::Dimension;
    use oblikovati_gui::{GuiFrameEngine, GuiFrameRequest};

    #[test]
    fn control_actions_use_the_gui_close_and_window_paths() {
        let mut update = crate::HeadGuiUpdate::default();
        dispatch_control(FrameControl::Minimize, &mut update);
        assert_eq!(
            update.window_action,
            Some(oblikovati_gui::GuiWindowAction::Minimize)
        );
        dispatch_control(FrameControl::Maximize, &mut update);
        assert_eq!(
            update.window_action,
            Some(oblikovati_gui::GuiWindowAction::ToggleMaximize)
        );
        dispatch_control(FrameControl::Close, &mut update);
        assert_eq!(update.actions, vec![oblikovati_gui::GuiShellAction::Exit]);
        assert_eq!(frame_control(3), None);
        assert_eq!(
            focus_target(FrameControl::Maximize),
            oblikovati_gui::GuiAccessibleFocus::Frame(1)
        );
        assert_eq!(
            focus_target(FrameControl::Answer(
                oblikovati_gui::GuiClosePromptChoice::Cancel
            )),
            oblikovati_gui::GuiAccessibleFocus::ClosePrompt(
                oblikovati_gui::GuiClosePromptChoice::Cancel
            )
        );
    }

    #[test]
    fn native_frame_semantics_publishes_rendered_dialog_ribbon_and_status_bar() {
        let _lease = crate::test_context::acquire();
        let mut engine = GuiFrameEngine::new().expect("gui frame engine");
        let mut spec = PropertyPanelSpec::new("Part.Extrude", "Extrude");
        spec.sections.push(PanelSection {
            id: "shape".into(),
            title: "Shape".into(),
            collapsed: false,
            controls: vec![PanelControlSpec::QuantityInput {
                id: "distance".into(),
                label: "Distance".into(),
                dimension: Dimension::Length,
                expression: "10 mm".into(),
                parameter_menu: false,
            }],
        });
        engine.open_property_panel(spec);
        let request = GuiFrameRequest {
            extent: [1280, 800],
            events: Vec::new(),
            commands: oblikovati_gui::GuiCommandState::default(),
            status: Some("Ready".into()),
            delta_seconds: 1.0 / 60.0,
            framebuffer_scale: [1.0, 1.0],
        };
        let _ = engine.frame(&request).expect("warm-up frame");
        let output = engine.frame(&request).expect("rendered frame");
        let semantics = build_frame_semantics(
            "Oblikovati".into(),
            &request.commands,
            (&output.window_controls, false, None),
            &output.accessible_widgets,
        );
        let tree = semantics.tree();
        let has_ribbon = tree.nodes.iter().any(|(_, node)| {
            node.role() == Role::Toolbar
                && node.label() == Some("Ribbon")
                && node.bounds().is_some_and(|r| r.x1 > r.x0 && r.y1 > r.y0)
        });
        let has_dialog = tree.nodes.iter().any(|(_, node)| {
            node.role() == Role::Dialog
                && node.label() == Some("Extrude")
                && node.bounds().is_some_and(|r| r.x1 > r.x0 && r.y1 > r.y0)
        });
        let has_ok = tree.nodes.iter().any(|(_, node)| {
            node.role() == Role::Button
                && node.label() == Some("OK")
                && node.bounds().is_some_and(|r| r.x1 > r.x0 && r.y1 > r.y0)
        });
        let has_cancel = tree.nodes.iter().any(|(_, node)| {
            node.role() == Role::Button
                && node.label() == Some("Cancel")
                && node.bounds().is_some_and(|r| r.x1 > r.x0 && r.y1 > r.y0)
        });
        let has_status = tree.nodes.iter().any(|(_, node)| {
            node.role() == Role::Status
                && node.label() == Some("Ready")
                && node.bounds().is_some_and(|r| r.x1 > r.x0 && r.y1 > r.y0)
        });
        assert!(has_ribbon, "expected Ribbon Toolbar node in native tree");
        assert!(has_dialog, "expected Extrude Dialog node in native tree");
        assert!(has_ok, "expected OK Button node in native tree");
        assert!(has_cancel, "expected Cancel Button node in native tree");
        assert!(has_status, "expected Ready StatusBar node in native tree");
    }

    #[test]
    fn command_state_collects_tabs_browser_drawing_and_dimension_labels() {
        let mut commands = oblikovati_gui::GuiCommandState::default();
        commands.documents.push(oblikovati_api::wire::DocumentInfo {
            id: 1,
            name: "Part1.opd".into(),
            type_: "Part".into(),
            active: true,
            visible: true,
            ..Default::default()
        });
        commands.documents.push(oblikovati_api::wire::DocumentInfo {
            id: 2,
            name: "Hidden.opd".into(),
            type_: "Part".into(),
            visible: false,
            ..Default::default()
        });
        commands.browser = Some(oblikovati_gui::GuiModelBrowser {
            name: "Part1".into(),
            ..Default::default()
        });
        commands
            .drawing_documents
            .insert(1, oblikovati_model::drawing::DrawingDocument::default());
        commands
            .dimension_labels
            .push(oblikovati_gui::GuiDimensionLabel {
                pixel: [200, 150],
                line: None,
                witnesses: None,
                unit: Some("mm".into()),
                text: "25.00 mm".into(),
                basic_box: false,
                role: oblikovati_gui::GuiDimensionLabelRole::Driving,
                edit: None,
            });
        let nodes = collect_command_state_ui_nodes(&commands, 1280.0);
        let names: Vec<&str> = nodes.iter().map(|n| n.name.as_str()).collect();
        assert!(names.contains(&"Part1.opd"));
        assert!(!names.contains(&"Hidden.opd"));
        assert!(names.contains(&"Part1"));
        assert!(names.contains(&"25.00 mm"));
    }
}
