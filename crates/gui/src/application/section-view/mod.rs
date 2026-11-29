// SPDX-License-Identifier: GPL-2.0-only
//! View ribbon Section View menu, existing-section prompt, and viewport toolbar (#4207).
pub(crate) mod types;

use crate::icons::{GuiRibbonIcons, IconGlyph};
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Condition, Ui, WindowFlags};
use oblikovati_model::application_prompts::{ApplicationPrompt, PromptFrequency};
use types::{
    GuiSectionManipulationMode, GuiSectionStage, GuiSectionViewAction, GuiSectionViewMode,
    GuiSectionViewSession,
};

const MENU_POPUP: &str = "##section-view-menu";
pub(crate) const EXISTING_PROMPT_TITLE: &str = "Section View";
pub(crate) const TOOLBAR_WINDOW: &str = "Section View Toolbar##section-view-toolbar";
const FREQUENCY_LIST_WIDTH: f32 = 240.0;
const RING_COLOR: [f32; 4] = [0.22, 0.72, 1.0, 0.92];

#[derive(Debug, Default)]
pub(crate) struct SectionViewUi {
    value_text: String,
    synced_key: Option<(usize, GuiSectionManipulationMode, i64)>,
    prompt_open: bool,
}

impl SectionViewUi {
    /// Render the Section View dropdown button in the View > Visibility ribbon panel.
    pub(crate) fn ribbon_menu(
        ui: &Ui,
        icons: &GuiRibbonIcons,
        state: &GuiCommandState,
        size: [f32; 2],
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let disabled = ui.begin_disabled(state.document.is_none() || state.transaction_open);
        if icons.button(ui, "Section View", IconGlyph::SectionView, size) {
            ui.open_popup(MENU_POPUP);
            crate::widget_abi::next_window_position(
                ui,
                [ui.item_rect_min()[0], ui.item_rect_max()[1]],
            );
        }
        drop(disabled);
        let Some(_popup) = ui.begin_popup(MENU_POPUP) else {
            return false;
        };
        for mode in [
            GuiSectionViewMode::Quarter,
            GuiSectionViewMode::Half,
            GuiSectionViewMode::ThreeQuarter,
        ] {
            if ui.menu_item(mode.label()) {
                actions.push(GuiShellAction::SectionView(
                    GuiSectionViewAction::RequestMode(mode),
                ));
            }
        }
        ui.separator();
        let can_delete = state.section_view.active_section.is_some();
        if ui
            .menu_item_config("Delete Section View")
            .enabled(can_delete)
            .build()
        {
            actions.push(GuiShellAction::SectionView(GuiSectionViewAction::Delete));
        }
        true
    }

    /// Draw the existing-section modal, viewport editing toolbar, and rotate manipulator.
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        commands: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        draw_existing_prompt(ui, commands, &mut self.prompt_open, actions);
        let Some(session) = commands.section_view.session.as_ref() else {
            self.synced_key = None;
            return;
        };
        if matches!(
            session.stage,
            GuiSectionStage::EditPlane1 | GuiSectionStage::EditTwoPlanes
        ) {
            draw_rotate_manipulator(ui, session);
            self.draw_toolbar(ui, session, actions);
        } else {
            self.synced_key = None;
        }
    }

    fn draw_toolbar(
        &mut self,
        ui: &Ui,
        session: &GuiSectionViewSession,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.sync_value_text(session);
        let scale = ui.io().display_framebuffer_scale;
        let sx = if scale[0] > 0.0 { scale[0] } else { 1.0 };
        let sy = if scale[1] > 0.0 { scale[1] } else { 1.0 };
        let default_pos = session.toolbar_anchor.map_or_else(
            || {
                let size = ui.io().display_size;
                [(size[0] * 0.5 - 160.0).max(16.0), 170.0]
            },
            |[x, y]| {
                [
                    (x as f32 / sx - 140.0).max(16.0),
                    (y as f32 / sy + 24.0).max(150.0),
                ]
            },
        );
        let flags = WindowFlags::NO_TITLE_BAR
            | WindowFlags::NO_RESIZE
            | WindowFlags::NO_SAVED_SETTINGS
            | WindowFlags::NO_COLLAPSE;
        let size = if session.stage == GuiSectionStage::EditTwoPlanes {
            [450.0, 70.0]
        } else {
            [420.0, 42.0]
        };
        ui.window(TOOLBAR_WINDOW)
            .position(default_pos, Condition::Appearing)
            .size(size, Condition::Always)
            .flags(flags)
            .build(|| {
                draw_controls_row(ui, session, &mut self.value_text, actions);
                draw_plane_selector_row(ui, session, actions);
            });
    }

    fn sync_value_text(&mut self, session: &GuiSectionViewSession) {
        let raw = match session.manipulation {
            GuiSectionManipulationMode::Move => session.offset_mm,
            GuiSectionManipulationMode::Rotate => session.angle_deg,
        };
        let key = (
            session.active_plane,
            session.manipulation,
            (raw * 1000.0).round() as i64,
        );
        if self.synced_key != Some(key) {
            self.value_text = match session.manipulation {
                GuiSectionManipulationMode::Move => format!("{raw:.3} mm"),
                GuiSectionManipulationMode::Rotate => format!("{raw:.3} deg"),
            };
            self.synced_key = Some(key);
        }
    }
}

fn draw_plane_selector_row(
    ui: &Ui,
    session: &GuiSectionViewSession,
    actions: &mut Vec<GuiShellAction>,
) {
    if session.stage != GuiSectionStage::EditTwoPlanes {
        return;
    }
    for (idx, label) in [(0, "Section Plane 1"), (1, "Section Plane 2")] {
        if idx > 0 {
            ui.same_line();
        }
        let active = session.active_plane == idx;
        let style = active.then(|| {
            ui.push_style_color(
                imgui::StyleColor::Button,
                ui.style_color(imgui::StyleColor::ButtonActive),
            )
        });
        if ui.button(label) {
            actions.push(GuiShellAction::SectionView(
                GuiSectionViewAction::SelectPlane(idx),
            ));
        }
        drop(style);
    }
    ui.same_line();
    let other_mode = match session.mode {
        GuiSectionViewMode::Quarter => GuiSectionViewMode::ThreeQuarter,
        _ => GuiSectionViewMode::Quarter,
    };
    if ui.button(other_mode.label()) {
        actions.push(GuiShellAction::SectionView(
            GuiSectionViewAction::SwitchTwoPlaneMode(other_mode),
        ));
    }
}

fn draw_controls_row(
    ui: &Ui,
    session: &GuiSectionViewSession,
    value_text: &mut String,
    actions: &mut Vec<GuiShellAction>,
) {
    if ui.button("Flip") {
        actions.push(GuiShellAction::SectionView(GuiSectionViewAction::Flip));
    }
    ui.same_line();
    let move_active = session.manipulation == GuiSectionManipulationMode::Move;
    let move_style = move_active.then(|| {
        ui.push_style_color(
            imgui::StyleColor::Button,
            ui.style_color(imgui::StyleColor::ButtonActive),
        )
    });
    if ui.button("Move") {
        actions.push(GuiShellAction::SectionView(
            GuiSectionViewAction::SetManipulationMode(GuiSectionManipulationMode::Move),
        ));
    }
    drop(move_style);
    ui.same_line();
    let rot_active = session.manipulation == GuiSectionManipulationMode::Rotate;
    let rot_style = rot_active.then(|| {
        ui.push_style_color(
            imgui::StyleColor::Button,
            ui.style_color(imgui::StyleColor::ButtonActive),
        )
    });
    if ui.button("Rotate") {
        actions.push(GuiShellAction::SectionView(
            GuiSectionViewAction::SetManipulationMode(GuiSectionManipulationMode::Rotate),
        ));
    }
    drop(rot_style);
    ui.same_line();
    ui.set_next_item_width(96.0);
    let submitted = ui
        .input_text("##section-value", value_text)
        .enter_returns_true(true)
        .build();
    let deactivated = ui.is_item_deactivated_after_edit();
    if (submitted || deactivated)
        && let Some(parsed) = parse_numeric_value(value_text)
    {
        let action = match session.manipulation {
            GuiSectionManipulationMode::Move => GuiSectionViewAction::SetOffsetMm(parsed),
            GuiSectionManipulationMode::Rotate => GuiSectionViewAction::SetAngleDeg(parsed),
        };
        actions.push(GuiShellAction::SectionView(action));
    }
    ui.same_line();
    if session.stage == GuiSectionStage::EditPlane1 && session.mode.plane_count() == 2 {
        if ui.button("Next >") {
            actions.push(GuiShellAction::SectionView(GuiSectionViewAction::NextPlane));
        }
    } else if ui.button("OK") {
        actions.push(GuiShellAction::SectionView(GuiSectionViewAction::Accept));
    }
    ui.same_line();
    if ui.button("Cancel") {
        actions.push(GuiShellAction::SectionView(GuiSectionViewAction::Cancel));
    }
}

fn draw_existing_prompt(
    ui: &Ui,
    state: &GuiCommandState,
    prompt_open: &mut bool,
    actions: &mut Vec<GuiShellAction>,
) {
    if state.section_view.existing_prompt_mode.is_none() {
        *prompt_open = false;
        return;
    }
    if !*prompt_open {
        ui.open_popup(EXISTING_PROMPT_TITLE);
        *prompt_open = true;
    }
    let Some(_modal) = ui
        .modal_popup_config(EXISTING_PROMPT_TITLE)
        .always_auto_resize(true)
        .begin_popup()
    else {
        return;
    };
    ui.text("A section view already exists in the active Design View.");
    ui.text("Do you want to edit the existing section view?");
    ui.spacing();
    frequency_selector(ui, state, actions);
    ui.spacing();
    if ui.button("Yes") {
        ui.close_current_popup();
        actions.push(GuiShellAction::SectionView(
            GuiSectionViewAction::PromptEditExisting,
        ));
    }
    ui.same_line();
    if ui.button("No") {
        ui.close_current_popup();
        actions.push(GuiShellAction::SectionView(
            GuiSectionViewAction::PromptReplaceExisting,
        ));
    }
    ui.same_line();
    if ui.button("Cancel") {
        ui.close_current_popup();
        actions.push(GuiShellAction::SectionView(
            GuiSectionViewAction::PromptCancel,
        ));
    }
}

fn frequency_selector(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let prompt = ApplicationPrompt::ExistingSectionView;
    let current = state.prompts.frequency(prompt);
    ui.set_next_item_width(FREQUENCY_LIST_WIDTH);
    let Some(_combo) = ui.begin_combo("##section-prompt-frequency", frequency_label(current))
    else {
        return;
    };
    for frequency in PromptFrequency::ALL {
        if ui.selectable(frequency_label(frequency)) && frequency != current {
            actions.push(GuiShellAction::SetPromptFrequency { prompt, frequency });
        }
    }
}

fn frequency_label(frequency: PromptFrequency) -> &'static str {
    match frequency {
        PromptFrequency::AlwaysShow => "Always show this message",
        PromptFrequency::OncePerOperation => "Show once per operation",
        PromptFrequency::SuppressForSession => "Suppress for this session",
        PromptFrequency::SuppressPermanently => "Suppress permanently",
    }
}

fn draw_rotate_manipulator(ui: &Ui, session: &GuiSectionViewSession) {
    if session.manipulation != GuiSectionManipulationMode::Rotate || session.rotate_ring.len() < 3 {
        return;
    }
    let scale = ui.io().display_framebuffer_scale;
    let sx = if scale[0] > 0.0 { scale[0] } else { 1.0 };
    let sy = if scale[1] > 0.0 { scale[1] } else { 1.0 };
    let list = ui.get_background_draw_list();
    let pts: Vec<[f32; 2]> = session
        .rotate_ring
        .iter()
        .map(|&[x, y]| [x as f32 / sx, y as f32 / sy])
        .collect();
    for pair in pts.windows(2) {
        list.add_line(pair[0], pair[1], RING_COLOR)
            .thickness(2.0)
            .build();
    }
    if let (Some(&first), Some(&last)) = (pts.first(), pts.last()) {
        list.add_line(last, first, RING_COLOR)
            .thickness(2.0)
            .build();
    }
}

fn parse_numeric_value(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    let numeric = trimmed
        .strip_suffix("mm")
        .or_else(|| trimmed.strip_suffix("deg"))
        .or_else(|| trimmed.strip_suffix('°'))
        .unwrap_or(trimmed)
        .trim();
    numeric.parse::<f64>().ok().filter(|v| v.is_finite())
}
