// SPDX-License-Identifier: GPL-2.0-only
//! View ribbon Section View menu, existing-section prompt, and viewport toolbar (#4207).
pub mod types;

use crate::accessible_controls::AccessibleControls;
use crate::declarative::prompt_frequency::frequency_list;
use crate::icons::{GuiRibbonIcons, IconGlyph};
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Condition, Ui, WindowFlags};
use oblikovati_command_core::ApplicationPrompt;
use types::{
    GuiSectionManipulationMode, GuiSectionStage, GuiSectionViewAction, GuiSectionViewMode,
    GuiSectionViewSession,
};

const MENU_POPUP: &str = "##section-view-menu";
pub(crate) const EXISTING_PROMPT_TITLE: &str = "Section View";
pub(crate) const TOOLBAR_WINDOW: &str = "Section View Toolbar##section-view-toolbar";
const RING_COLOR: [f32; 4] = [0.22, 0.72, 1.0, 0.92];
const PLANE_BORDER: [f32; 4] = [0.95, 0.72, 0.2, 1.0];
const PLANE_FILL: [f32; 4] = [0.95, 0.72, 0.2, 0.18];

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
            let pos = [ui.item_rect_min()[0], ui.item_rect_max()[1]];
            crate::widget_abi::next_window_position(ui, pos);
        }
        drop(disabled);
        let Some(_popup) = ui.popup_menu(MENU_POPUP) else {
            return false;
        };
        draw_section_menu_items(ui, state, actions);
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
        let Some(session) = edited_section(commands) else {
            self.synced_key = None;
            return;
        };
        draw_section_plane(ui, session);
        draw_rotate_manipulator(ui, session);
        self.draw_toolbar(ui, session, actions);
    }

    fn draw_toolbar(
        &mut self,
        ui: &Ui,
        session: &GuiSectionViewSession,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.sync_value_text(session);
        let two = session.stage == GuiSectionStage::EditTwoPlanes;
        let size = if two { [450.0, 70.0] } else { [420.0, 42.0] };
        ui.window(TOOLBAR_WINDOW)
            .position(toolbar_default_pos(ui, session), Condition::Appearing)
            .size(size, Condition::Always)
            .flags(toolbar_flags())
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

fn toolbar_flags() -> WindowFlags {
    WindowFlags::NO_TITLE_BAR
        | WindowFlags::NO_RESIZE
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_COLLAPSE
}

fn draw_section_menu_items(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    use GuiSectionViewMode as M;
    for mode in [M::Quarter, M::Half, M::ThreeQuarter] {
        if ui.menu_row(mode.label()) {
            let act = GuiSectionViewAction::RequestMode(mode);
            actions.push(GuiShellAction::SectionView(act));
        }
    }
    ui.separator();
    let can_delete = state.section_view.active_section.is_some();
    let del = ui
        .menu_row_config("Delete Section View")
        .enabled(can_delete);
    if del.build() {
        actions.push(GuiShellAction::SectionView(GuiSectionViewAction::Delete));
    }
}

fn framebuffer_scale(ui: &Ui) -> [f32; 2] {
    let scale = ui.io().display_framebuffer_scale;
    [
        if scale[0] > 0.0 { scale[0] } else { 1.0 },
        if scale[1] > 0.0 { scale[1] } else { 1.0 },
    ]
}

fn toolbar_default_pos(ui: &Ui, session: &GuiSectionViewSession) -> [f32; 2] {
    let [sx, sy] = framebuffer_scale(ui);
    session.toolbar_anchor.map_or_else(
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
    )
}

fn push_active_button(ui: &Ui, label: &str, active: bool) -> bool {
    let _style = active.then(|| {
        let color = ui.style_color(imgui::StyleColor::ButtonActive);
        ui.push_style_color(imgui::StyleColor::Button, color)
    });
    ui.push_button(label)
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
        if push_active_button(ui, label, session.active_plane == idx) {
            let act = GuiSectionViewAction::SelectPlane(idx);
            actions.push(GuiShellAction::SectionView(act));
        }
    }
    draw_two_plane_mode_toggle(ui, session.mode, actions);
}

fn draw_two_plane_mode_toggle(
    ui: &Ui,
    mode: GuiSectionViewMode,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.same_line();
    let other = match mode {
        GuiSectionViewMode::Quarter => GuiSectionViewMode::ThreeQuarter,
        _ => GuiSectionViewMode::Quarter,
    };
    if ui.push_button(other.label()) {
        let act = GuiSectionViewAction::SwitchTwoPlaneMode(other);
        actions.push(GuiShellAction::SectionView(act));
    }
}

fn draw_controls_row(
    ui: &Ui,
    session: &GuiSectionViewSession,
    value_text: &mut String,
    actions: &mut Vec<GuiShellAction>,
) {
    if ui.push_button("Flip") {
        actions.push(GuiShellAction::SectionView(GuiSectionViewAction::Flip));
    }
    draw_manipulation_buttons(ui, session, actions);
    draw_section_value_input(ui, session, value_text, actions);
    draw_section_confirm_buttons(ui, session, actions);
}

fn draw_manipulation_buttons(
    ui: &Ui,
    session: &GuiSectionViewSession,
    actions: &mut Vec<GuiShellAction>,
) {
    for (label, mode) in [
        ("Move", GuiSectionManipulationMode::Move),
        ("Rotate", GuiSectionManipulationMode::Rotate),
    ] {
        ui.same_line();
        if push_active_button(ui, label, session.manipulation == mode) {
            let act = GuiSectionViewAction::SetManipulationMode(mode);
            actions.push(GuiShellAction::SectionView(act));
        }
    }
}

fn draw_section_value_input(
    ui: &Ui,
    session: &GuiSectionViewSession,
    value_text: &mut String,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.same_line();
    ui.set_next_item_width(96.0);
    let input = ui.input_text("##section-value", value_text);
    let committed = input.enter_returns_true(true).build() || ui.is_item_deactivated_after_edit();
    crate::accessibility::record_input(ui, "Section value", value_text, true);
    if committed && let Some(parsed) = parse_numeric_value(value_text) {
        let action = match session.manipulation {
            GuiSectionManipulationMode::Move => GuiSectionViewAction::SetOffsetMm(parsed),
            GuiSectionManipulationMode::Rotate => GuiSectionViewAction::SetAngleDeg(parsed),
        };
        actions.push(GuiShellAction::SectionView(action));
    }
}

fn draw_section_confirm_buttons(
    ui: &Ui,
    session: &GuiSectionViewSession,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.same_line();
    if session.stage == GuiSectionStage::EditPlane1 && session.mode.plane_count() == 2 {
        if ui.push_button("Next >") {
            actions.push(GuiShellAction::SectionView(GuiSectionViewAction::NextPlane));
        }
    } else if ui.push_button("OK") {
        actions.push(GuiShellAction::SectionView(GuiSectionViewAction::Accept));
    }
    ui.same_line();
    if ui.push_button("Cancel") {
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
    if !std::mem::replace(prompt_open, true) {
        ui.open_popup(EXISTING_PROMPT_TITLE);
    }
    let config = ui.modal_popup_config(EXISTING_PROMPT_TITLE);
    if let Some(_modal) = config.always_auto_resize(true).begin_popup() {
        crate::declarative::accessible_values::record_modal(ui, EXISTING_PROMPT_TITLE);
        draw_existing_prompt_body(ui, state, actions);
    }
}

fn draw_existing_prompt_body(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    ui.plain_text("A section view already exists in the active Design View.");
    ui.plain_text("Do you want to edit the existing section view?");
    ui.spacing();
    actions.extend(frequency_list(
        ui,
        state,
        ApplicationPrompt::ExistingSectionView,
    ));
    ui.spacing();
    draw_existing_prompt_buttons(ui, actions);
}

fn draw_existing_prompt_buttons(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    let choices = [
        ("Yes", GuiSectionViewAction::PromptEditExisting),
        ("No", GuiSectionViewAction::PromptReplaceExisting),
        ("Cancel", GuiSectionViewAction::PromptCancel),
    ];
    for (idx, (label, act)) in choices.into_iter().enumerate() {
        if idx > 0 {
            ui.same_line();
        }
        if ui.push_button(label) {
            ui.close_current_popup();
            actions.push(GuiShellAction::SectionView(act));
        }
    }
}

fn draw_rotate_manipulator(ui: &Ui, session: &GuiSectionViewSession) {
    if session.manipulation != GuiSectionManipulationMode::Rotate || session.rotate_ring.len() < 3 {
        return;
    }
    let pts = window_points(ui, &session.rotate_ring);
    draw_closed_ring(&ui.get_background_draw_list(), &pts, RING_COLOR);
}

fn edited_section(commands: &GuiCommandState) -> Option<&GuiSectionViewSession> {
    commands.section_view.session.as_ref().filter(|session| {
        matches!(
            session.stage,
            GuiSectionStage::EditPlane1 | GuiSectionStage::EditTwoPlanes
        )
    })
}

/// The plane is translucent, thus the user sees the cut behind it.
fn draw_section_plane(ui: &Ui, session: &GuiSectionViewSession) {
    let pts = window_points(ui, &session.plane_outline);
    let list = ui.get_background_draw_list();
    draw_closed_ring(&list, &pts, PLANE_BORDER);
    list.add_polyline(pts, PLANE_FILL).filled(true).build();
}

fn window_points(ui: &Ui, pixels: &[[i32; 2]]) -> Vec<[f32; 2]> {
    let [sx, sy] = framebuffer_scale(ui);
    let point = |&[x, y]: &[i32; 2]| [x as f32 / sx, y as f32 / sy];
    pixels.iter().map(point).collect()
}

fn draw_closed_ring(list: &imgui::DrawListMut<'_>, pts: &[[f32; 2]], color: [f32; 4]) {
    for pair in pts.windows(2) {
        list.add_line(pair[0], pair[1], color)
            .thickness(2.0)
            .build();
    }
    if let (Some(&first), Some(&last)) = (pts.first(), pts.last()) {
        list.add_line(last, first, color).thickness(2.0).build();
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
