// SPDX-License-Identifier: GPL-2.0-only
//! The window that names the file while the application reads it.
use crate::GuiFrameRequest;
use crate::accessible_controls::AccessibleControls;

/// The file that the application opens; example: `filename: "piston.opd".into()`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDocumentLoadingState {
    pub filename: String,
}

impl GuiDocumentLoadingState {
    /// Canonical modal title `"Loading <filename>"`.
    pub fn title(&self) -> String {
        format!("Loading {}", self.filename)
    }
}

pub(crate) fn draw(ui: &imgui::Ui, request: &GuiFrameRequest) {
    let Some(loading) = request.commands.document_loading.as_ref() else {
        return;
    };
    let size = ui.io().display_size;
    draw_backdrop(ui, size);
    draw_modal(ui, size, &loading.title());
}

fn draw_backdrop(ui: &imgui::Ui, [width, height]: [f32; 2]) {
    let _bg = ui.push_style_color(imgui::StyleColor::WindowBg, [0.0, 0.0, 0.0, 0.45]);
    let _border = ui.push_style_var(imgui::StyleVar::WindowBorderSize(0.0));
    ui.window("##document_loading_backdrop")
        .position([0.0, 0.0], imgui::Condition::Always)
        .size([width.max(1.0), height.max(1.0)], imgui::Condition::Always)
        .title_bar(false)
        .resizable(false)
        .movable(false)
        .collapsible(false)
        .scroll_bar(false)
        .scrollable(false)
        .bring_to_front_on_focus(false)
        .build(|| {});
}

fn draw_modal(ui: &imgui::Ui, [width, height]: [f32; 2], title: &str) {
    let window_id = format!("{title}###document_loading_modal");
    ui.window(&window_id)
        .position([width * 0.5, height * 0.5], imgui::Condition::Always)
        .position_pivot([0.5, 0.5])
        .resizable(false)
        .movable(false)
        .collapsible(false)
        .always_auto_resize(true)
        .focused(true)
        .build(|| {
            ui.plain_text(title);
            ui.spacing();
            ui.muted_text("Reading the file...");
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GuiCommandState, GuiFrameEngine, GuiFrameRequest};

    fn test_request(commands: GuiCommandState) -> GuiFrameRequest {
        GuiFrameRequest {
            extent: [1280, 720],
            events: Vec::new(),
            commands,
            status: None,
            delta_seconds: 1.0 / 60.0,
            framebuffer_scale: [1.0, 1.0],
        }
    }

    #[test]
    fn loading_modal_renders_when_active_and_disappears_when_cleared() {
        let mut engine = GuiFrameEngine::new().unwrap();
        let commands = GuiCommandState {
            document_loading: Some(GuiDocumentLoadingState {
                filename: "piston.opd".into(),
            }),
            ..Default::default()
        };
        let request = test_request(commands);
        let active_frame = engine.frame(&request).unwrap();
        assert!(!active_frame.draws.batches.is_empty());

        let cleared_request = test_request(GuiCommandState::default());
        let cleared_frame = engine.frame(&cleared_request).unwrap();
        assert!(!cleared_frame.draws.batches.is_empty());
        let mut named = active_frame.accessible_widgets.iter();
        assert!(named.any(|widget| widget.label == "Loading piston.opd"));
        assert_ne!(
            active_frame.draws.batches.len(),
            cleared_frame.draws.batches.len()
        );
    }
}
