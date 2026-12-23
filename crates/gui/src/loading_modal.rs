// SPDX-License-Identifier: GPL-2.0-only
//! Modal progress window shown while a document is opening and evaluating.
use crate::GuiFrameRequest;
use crate::accessible_controls::AccessibleControls;

/// Live state for the document-loading modal window.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDocumentLoadingState {
    pub filename: String,
    pub progress: f32,
    pub detail: String,
}

impl GuiDocumentLoadingState {
    /// Create a loading state with clamped progress in `0.0..=1.0`.
    /// Example: `GuiDocumentLoadingState::new("piston.opd", 0.25, "Opening document...")`.
    pub fn new(filename: impl Into<String>, progress: f32, detail: impl Into<String>) -> Self {
        let clamped = if progress.is_finite() {
            progress.clamp(0.0, 1.0)
        } else {
            0.0
        };
        Self {
            filename: filename.into(),
            progress: clamped,
            detail: detail.into(),
        }
    }

    /// Canonical modal title `"Loading <filename>"`.
    pub fn title(&self) -> String {
        format!("Loading {}", self.filename)
    }
}

pub(crate) fn draw(ui: &imgui::Ui, request: &GuiFrameRequest) {
    let Some(loading) = request.commands.document_loading.as_ref() else {
        return;
    };
    let [width, height] = ui.io().display_size;
    let _backdrop_bg = ui.push_style_color(imgui::StyleColor::WindowBg, [0.0, 0.0, 0.0, 0.45]);
    let _backdrop_border = ui.push_style_var(imgui::StyleVar::WindowBorderSize(0.0));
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
    drop(_backdrop_border);
    drop(_backdrop_bg);

    let title = loading.title();
    let window_id = format!("{title}###document_loading_modal");
    let center = [width * 0.5, height * 0.5];
    ui.window(&window_id)
        .position(center, imgui::Condition::Always)
        .position_pivot([0.5, 0.5])
        .resizable(false)
        .movable(false)
        .collapsible(false)
        .always_auto_resize(true)
        .focused(true)
        .build(|| {
            ui.plain_text(&title);
            ui.spacing();
            let progress = if loading.progress.is_finite() {
                loading.progress.clamp(0.0, 1.0)
            } else {
                0.0
            };
            let percent = format!("{:.0}%", progress * 100.0);
            imgui::ProgressBar::new(progress)
                .size([320.0, 20.0])
                .overlay_text(&percent)
                .build(ui);
            if !loading.detail.is_empty() {
                ui.spacing();
                ui.text_disabled(&loading.detail);
            }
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
            document_loading: Some(GuiDocumentLoadingState::new(
                "piston.opd",
                0.45,
                "Evaluating model...",
            )),
            ..Default::default()
        };
        let request = test_request(commands);
        let active_frame = engine.frame(&request).unwrap();
        assert!(!active_frame.draws.batches.is_empty());

        let cleared_request = test_request(GuiCommandState::default());
        let cleared_frame = engine.frame(&cleared_request).unwrap();
        assert!(!cleared_frame.draws.batches.is_empty());
        assert_ne!(
            active_frame.draws.batches.len(),
            cleared_frame.draws.batches.len()
        );
    }

    #[test]
    fn loading_state_clamps_progress_and_formats_title() {
        let state = GuiDocumentLoadingState::new("piston.opd", 1.5, "Done");
        assert_eq!(state.title(), "Loading piston.opd");
        assert_eq!(state.progress, 1.0);
        let nan_state = GuiDocumentLoadingState::new("part.opd", f32::NAN, "");
        assert_eq!(nan_state.progress, 0.0);
    }
}
