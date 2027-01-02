// SPDX-License-Identifier: GPL-2.0-only
//! Modal feedback for sketch constraint creation, and the mark at the cursor.
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiFrameRequest, GuiShellAction, GuiSketchConstraint};
use imgui::Ui;
use oblikovati_command_core::{ApplicationPrompt, PromptFrequency};
use oblikovati_foundation::DocumentSketchId;

const TITLE: &str = "Create Constraint";
const TIP_TITLE: &str = "Tip";
const BLOCK_TITLE: &str = "Create Block Failure";
const CUT_EDGES_TITLE: &str = "Project Cut Edges";
const POLYGON_TITLE: &str = "Create Polygon";
const FIXED_GEOMETRY: &[&str] = &["Cannot constrain or dimension reference or fixed geometry"];
const TOO_FEW_EDGES: &[&str] = &["The polygon could not be created: too few edges were specified."];
const TOO_MANY_EDGES: &[&str] =
    &["The polygon could not be created: too many edges were specified."];
const STYLE_TITLE: &str = "Change Style of Multiple Sketch Objects";

/// The kind of dimension that a notice is about; it is in the title of the notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiNoticedDimension {
    Linear,
    Radial,
    Diameter,
    ArcLength,
    Angular,
}

impl GuiNoticedDimension {
    fn title(self) -> &'static str {
        match self {
            Self::Linear => "Create Linear Dimension",
            Self::Radial => "Create Radial Dimension",
            Self::Diameter => "Create Diameter Dimension",
            Self::ArcLength => "Create Arc Length Dimension",
            Self::Angular => "Create Angular Dimension",
        }
    }
}

/// Which Create Constraint notice is currently open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiConstraintDialogKind {
    FixedOrReference,
    AlreadyExists,
    /// The user fixes geometry again: nothing is wrong, thus this is only a tip.
    AlreadyFixed,
    OverConstrained,
    /// The document setting asks the user about a dimension that over-constrains the sketch.
    OverConstrainedDimension(GuiNoticedDimension),
    DimensionExists(GuiNoticedDimension),
    /// A driven dimension cannot set its size again.
    DimensionStaysDriven,
    FailedToCreate,
    /// A definition of the document has the name of the new block.
    BlockNameUsed,
    /// The plane of this sketch cuts no body.
    NoCutEdges(DocumentSketchId),
    /// A polygon needs at least three sides.
    TooFewPolygonSides,
    /// A polygon has at most 120 sides.
    TooManyPolygonSides,
}

impl GuiConstraintDialogKind {
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::OverConstrainedDimension(size) | Self::DimensionExists(size) => size.title(),
            Self::DimensionStaysDriven => STYLE_TITLE,
            Self::AlreadyFixed => TIP_TITLE,
            Self::BlockNameUsed => BLOCK_TITLE,
            Self::NoCutEdges(_) => CUT_EDGES_TITLE,
            Self::TooFewPolygonSides | Self::TooManyPolygonSides => POLYGON_TITLE,
            _ => TITLE,
        }
    }

    fn text(self) -> &'static [&'static str] {
        match self {
            Self::FixedOrReference => FIXED_GEOMETRY,
            Self::OverConstrained => &["Adding this constraint will over-constrain the sketch"],
            Self::OverConstrainedDimension(_) => &[
                "Adding this dimension will over-constrain the sketch.",
                "Click Accept to create a Driven Dimension.",
            ],
            Self::AlreadyExists | Self::AlreadyFixed => &["Sketch constraint already exists"],
            Self::DimensionExists(_) => &["Sketch dimension already exists"],
            Self::DimensionStaysDriven => &[],
            Self::FailedToCreate => &["Failed to create constraint"],
            Self::BlockNameUsed => &["Failed to create a block from sketch entities"],
            Self::NoCutEdges(_) => &["Failed to project cut edges"],
            Self::TooFewPolygonSides => TOO_FEW_EDGES,
            Self::TooManyPolygonSides => TOO_MANY_EDGES,
        }
    }
    fn help_text(self) -> &'static str {
        use GuiConstraintDialogKind as K;
        match self {
            K::FixedOrReference => "Fixed or reference geometry cannot take more constraints.",
            K::OverConstrained => "Remove a conflicting constraint before applying this one.",
            K::OverConstrainedDimension(_) => "Accept places a driven dimension; Cancel aborts.",
            K::AlreadyFixed => "The selected geometry already stays in its place.",
            K::AlreadyExists => "The selected geometry already has this constraint applied.",
            K::DimensionExists(_) => "The selected geometry already has this dimension applied.",
            K::DimensionStaysDriven => "Relax a conflicting constraint to make it driving.",
            K::FailedToCreate => "Select compatible sketch geometry and retry.",
            K::BlockNameUsed => "Give the new block a name that no other block has.",
            K::NoCutEdges(_) => "Put the sketch on a plane that goes through a solid.",
            K::TooFewPolygonSides | K::TooManyPolygonSides => {
                "Give a whole number from 3 to 120 for the sides."
            }
        }
    }
}

/// Owner-published state for the Create Constraint modal dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiConstraintDialogState {
    pub kind: GuiConstraintDialogKind,
}

/// Frame-local popup state for the Create Constraint modal.
#[derive(Default)]
pub(crate) struct ConstraintDialogUi {
    open: bool,
    /// The notice is not drawn yet.
    is_new: bool,
    prompts_open: bool,
    pub(super) show_help: bool,
    pub(super) staged_frequency: PromptFrequency,
}

impl ConstraintDialogUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(dialog) = state.constraint_dialog else {
            (self.open, self.prompts_open, self.show_help) = (false, false, false);
            return;
        };
        let prompt = prompt_for_dialog(dialog.kind);
        self.sync_open(ui, state, dialog.kind, prompt);
        if let Some(_modal) = begin_constraint_modal(ui, dialog.kind.title()) {
            self.draw_body(ui, state, dialog.kind, prompt.is_some());
            self.draw_actions(ui, state, dialog.kind, prompt, actions);
        }
    }

    fn sync_open(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        kind: GuiConstraintDialogKind,
        prompt: Option<ApplicationPrompt>,
    ) {
        if !self.open {
            self.staged_frequency =
                prompt.map_or(PromptFrequency::AlwaysShow, |p| state.prompts.frequency(p));
            self.prompts_open = false;
            self.show_help = false;
            ui.open_popup(kind.title());
            (self.open, self.is_new) = (true, true);
        }
    }

    fn draw_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        kind: GuiConstraintDialogKind,
        has_prompt: bool,
    ) {
        crate::declarative::accessible_values::record_modal(ui, kind.title());
        kind.text().iter().for_each(|line| ui.plain_text(line));
        if self.show_help {
            ui.spacing();
            ui.plain_text(kind.help_text());
        }
        if let Some((label, cause)) = failure_tree(kind, state) {
            draw_failure_tree(ui, [&label, cause], std::mem::take(&mut self.is_new));
        }
        if has_prompt {
            draw_prompt_frequency_selector(ui, &mut self.prompts_open, &mut self.staged_frequency);
        }
    }

    fn draw_actions(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        kind: GuiConstraintDialogKind,
        prompt: Option<ApplicationPrompt>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.spacing();
        if let Some(prompt) = prompt {
            draw_prompt_ok_button(ui, state, prompt, self.staged_frequency, actions);
            ui.same_line();
        }
        if matches!(kind, GuiConstraintDialogKind::OverConstrainedDimension(_)) {
            draw_accept_driven_button(ui, actions);
        }
        draw_cancel_and_help(ui, &mut self.show_help, actions);
    }
}

/// Draw the mark of the active constraint tool at the cursor.
pub(crate) fn draw_tool_aids(ui: &Ui, request: &GuiFrameRequest) {
    if let Some(choice) = request.commands.active_sketch_constraint {
        draw_cursor_badge(ui, choice);
    }
}

fn begin_constraint_modal<'ui>(ui: &'ui Ui, title: &str) -> Option<imgui::PopupToken<'ui>> {
    ui.modal_popup_config(title)
        .always_auto_resize(true)
        .begin_popup()
}

fn draw_prompt_frequency_selector(ui: &Ui, prompts_open: &mut bool, staged: &mut PromptFrequency) {
    ui.spacing();
    let label = ["Prompts >>", "Prompts <<"][usize::from(*prompts_open)];
    if crate::widget_abi::button(ui, label, [0.0; 2]) {
        *prompts_open = !*prompts_open;
    }
    if *prompts_open {
        ui.spacing();
        for frequency in PromptFrequency::ALL {
            if ui.radio_row(frequency.label(), *staged == frequency) {
                *staged = frequency;
            }
        }
    }
}

fn draw_cancel_and_help(ui: &Ui, show_help: &mut bool, actions: &mut Vec<GuiShellAction>) {
    if crate::widget_abi::button(ui, "Cancel", [0.0; 2]) {
        ui.close_current_popup();
        actions.push(GuiShellAction::DismissConstraintDialog);
    }
    ui.same_line();
    if crate::widget_abi::button(ui, "Help", [0.0; 2]) {
        *show_help = !*show_help;
    }
}

fn draw_accept_driven_button(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    if crate::widget_abi::button(ui, "Accept", [0.; 2]) {
        ui.close_current_popup();
        actions.push(GuiShellAction::MakeRefusedDimensionDriven);
    }
    ui.same_line();
}

fn draw_prompt_ok_button(
    ui: &Ui,
    state: &GuiCommandState,
    prompt: ApplicationPrompt,
    staged: PromptFrequency,
    actions: &mut Vec<GuiShellAction>,
) {
    if crate::widget_abi::button(ui, "OK", [0.0; 2]) {
        if staged != state.prompts.frequency(prompt) {
            actions.push(GuiShellAction::SetPromptFrequency {
                prompt,
                frequency: staged,
            });
        }
        ui.close_current_popup();
        actions.push(GuiShellAction::DismissConstraintDialog);
    }
}

/// The reason is in a tree, because one operation can fail for more than one object.
fn failure_tree(
    kind: GuiConstraintDialogKind,
    state: &GuiCommandState,
) -> Option<(String, &'static str)> {
    match kind {
        GuiConstraintDialogKind::DimensionStaysDriven => Some((
            "Errors occurred while the style was changed".into(),
            "Changing this dimension to Normal would over-constrain the sketch",
        )),
        GuiConstraintDialogKind::BlockNameUsed => {
            Some(("Create Block".into(), "The new name is already used"))
        }
        GuiConstraintDialogKind::NoCutEdges(sketch) => Some((
            format!("Problems while building {}", sketch_name(state, sketch)),
            "Project Cut Edges did not produce any output geometry",
        )),
        _ => None,
    }
}

fn sketch_name(state: &GuiCommandState, sketch: DocumentSketchId) -> &str {
    let mut rows = state.browser.iter().flat_map(|browser| &browser.sketches);
    let row = rows.find(|row| row.id == sketch);
    row.map_or("the sketch", |row| &row.name)
}

fn draw_failure_tree(ui: &Ui, [label, cause]: [&str; 2], is_new: bool) {
    // ImGui keeps the state of the row, but each new notice starts with its cause closed.
    let row = ui.tree_node_config(label);
    let node = match is_new {
        true => row.opened(false, imgui::Condition::Always).push(),
        false => row.push(),
    };
    crate::accessibility::record_tree_item(ui, label, true);
    if let Some(_node) = node {
        ui.plain_text(cause);
    }
}

fn prompt_for_dialog(kind: GuiConstraintDialogKind) -> Option<ApplicationPrompt> {
    match kind {
        GuiConstraintDialogKind::FixedOrReference
        | GuiConstraintDialogKind::OverConstrainedDimension(_)
        | GuiConstraintDialogKind::DimensionExists(_)
        | GuiConstraintDialogKind::DimensionStaysDriven
        | GuiConstraintDialogKind::FailedToCreate
        | GuiConstraintDialogKind::BlockNameUsed
        | GuiConstraintDialogKind::NoCutEdges(_)
        | GuiConstraintDialogKind::TooFewPolygonSides
        | GuiConstraintDialogKind::TooManyPolygonSides => None,
        GuiConstraintDialogKind::AlreadyExists | GuiConstraintDialogKind::AlreadyFixed => {
            Some(ApplicationPrompt::DuplicateSketchConstraint)
        }
        GuiConstraintDialogKind::OverConstrained => Some(ApplicationPrompt::OverConstrainedSketch),
    }
}

fn draw_cursor_badge(ui: &Ui, choice: GuiSketchConstraint) {
    let label = match choice {
        GuiSketchConstraint::Horizontal => "H",
        GuiSketchConstraint::Vertical => "V",
        _ => return,
    };
    let mouse = ui.io().mouse_pos;
    if !mouse[0].is_finite() || !mouse[1].is_finite() || mouse[0] < 0.0 || mouse[1] < 0.0 {
        return;
    }
    let at = [mouse[0] + 14.0, mouse[1] + 14.0];
    let size = ui.calc_text_size(label);
    let list = ui.get_foreground_draw_list();
    draw_badge_frame(&list, at, size);
    draw_badge_glyph(&list, at, size, choice == GuiSketchConstraint::Horizontal);
    list.add_text([at[0] + 13.0, at[1]], [0.95, 0.96, 0.99, 1.0], label);
}

fn draw_badge_frame(list: &imgui::DrawListMut<'_>, at: [f32; 2], size: [f32; 2]) {
    let pad = 3.0;
    let min = [at[0] - pad, at[1] - pad];
    let max = [at[0] + size[0] + pad + 14.0, at[1] + size[1] + pad];
    list.add_rect(min, max, [0.14, 0.16, 0.22, 0.92])
        .filled(true)
        .build();
    list.add_rect(min, max, [0.51, 0.45, 0.98, 1.0]).build();
}

fn draw_badge_glyph(list: &imgui::DrawListMut<'_>, at: [f32; 2], size: [f32; 2], horizontal: bool) {
    let (a, b) = if horizontal {
        let mid_y = at[1] + size[1] * 0.5;
        ([at[0], mid_y], [at[0] + 10.0, mid_y])
    } else {
        (
            [at[0] + 5.0, at[1] + 1.0],
            [at[0] + 5.0, at[1] + size[1] - 1.0],
        )
    };
    list.add_line(a, b, [0.18, 0.83, 0.75, 1.0])
        .thickness(2.0)
        .build();
}

#[cfg(test)]
#[path = "constraint_dialog_tests.rs"]
mod constraint_dialog_tests;
