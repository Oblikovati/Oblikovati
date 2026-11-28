// SPDX-License-Identifier: GPL-2.0-only
//! Repair environment tool dialogs (`Find Errors`, `Heal Errors`, `Unstitch`, `Stitch`,
//! `Transfer Surface`, `Reverse Normal`, `Edit Regions`, `Extract Loop`, `Intersect Face`,
//! `Boundary Trim`, `Extend Faces`, `Boundary Patch`, #3918).
use super::types::{
    GuiRepairBodiesAction, GuiRepairEnvironmentState, GuiRepairIntersectMethod,
    GuiRepairIntersectTarget, GuiRepairReverseMode, GuiRepairStitchMode, GuiRepairToolKind,
};
use crate::{GuiShellAction, widget_abi};
use imgui::{Condition, Ui, WindowFlags};

pub(super) struct RepairToolLocalState {
    pub(super) transfer_create_composite: bool,
    pub(super) transfer_gap_tolerance: String,
    pub(super) transfer_maintain_surface: bool,
    pub(super) heal_allowable_change: String,
    pub(super) extract_delete_wires: bool,
    pub(super) intersect_target: GuiRepairIntersectTarget,
    pub(super) intersect_method: GuiRepairIntersectMethod,
    pub(super) extend_distance: String,
    pub(super) last_tool: GuiRepairToolKind,
}

impl Default for RepairToolLocalState {
    fn default() -> Self {
        Self {
            transfer_create_composite: false,
            transfer_gap_tolerance: "0.010 mm".into(),
            transfer_maintain_surface: false,
            heal_allowable_change: "0.010 mm".into(),
            extract_delete_wires: false,
            intersect_target: GuiRepairIntersectTarget::Face,
            intersect_method: GuiRepairIntersectMethod::Trim,
            extend_distance: "0.250 mm".into(),
            last_tool: GuiRepairToolKind::None,
        }
    }
}

pub(super) fn draw_active_tool_dialog(
    ui: &Ui,
    env: &GuiRepairEnvironmentState,
    area: crate::application::document_creation::workspaces::WorkspaceArea,
    local: &mut RepairToolLocalState,
    actions: &mut Vec<GuiShellAction>,
) {
    if env.active_tool == GuiRepairToolKind::None {
        local.last_tool = GuiRepairToolKind::None;
        return;
    }
    if local.last_tool != env.active_tool {
        local.last_tool = env.active_tool;
        if env.active_tool == GuiRepairToolKind::HealErrors {
            local.heal_allowable_change = format!("{:.3} mm", env.heal_allowable_change_mm);
        }
        if env.active_tool == GuiRepairToolKind::ExtendFaces {
            local.extend_distance = "0.250 mm".into();
        }
    }
    let title = tool_window_title(env.active_tool);
    let pos = [area.left + 16.0, area.top + 16.0];
    widget_abi::window_geometry(ui, pos, [312.0, 260.0], Condition::Appearing);
    let mut open = true;
    ui.window(title)
        .opened(&mut open)
        .flags(WindowFlags::NO_COLLAPSE | WindowFlags::NO_DOCKING)
        .build(|| match env.active_tool {
            GuiRepairToolKind::FindErrors => draw_find_errors(ui, env, actions),
            GuiRepairToolKind::HealErrors => draw_heal_errors(ui, env, local, actions),
            GuiRepairToolKind::Unstitch => draw_unstitch(ui, env, actions),
            GuiRepairToolKind::Stitch => draw_stitch(ui, env, actions),
            GuiRepairToolKind::TransferSurface => draw_transfer_surface(ui, local, actions),
            GuiRepairToolKind::ReverseNormal => draw_reverse_normal(ui, env, actions),
            GuiRepairToolKind::EditRegions => super::tools_modify::draw_edit_regions(ui, actions),
            GuiRepairToolKind::ExtractLoop => {
                super::tools_modify::draw_extract_loop(ui, local, actions)
            }
            GuiRepairToolKind::IntersectFace => {
                super::tools_modify::draw_intersect_face(ui, local, actions)
            }
            GuiRepairToolKind::BoundaryTrim => super::tools_modify::draw_boundary_trim(ui, actions),
            GuiRepairToolKind::ExtendFaces => {
                super::tools_modify::draw_extend_faces(ui, local, actions)
            }
            GuiRepairToolKind::BoundaryPatch => {
                super::tools_modify::draw_boundary_patch(ui, env, actions)
            }
            GuiRepairToolKind::None => {}
        });
    if !open {
        let close = if env.active_tool == GuiRepairToolKind::BoundaryPatch {
            GuiRepairBodiesAction::PatchCancel
        } else {
            GuiRepairBodiesAction::CloseTool
        };
        actions.push(GuiShellAction::RepairBodies(close));
    }
}

pub(super) fn tool_window_title(tool: GuiRepairToolKind) -> &'static str {
    match tool {
        GuiRepairToolKind::FindErrors => "Find Errors",
        GuiRepairToolKind::HealErrors => "Heal Errors",
        GuiRepairToolKind::Unstitch => "Unstitch",
        GuiRepairToolKind::Stitch => "Stitch",
        GuiRepairToolKind::TransferSurface => "Transfer Surface",
        GuiRepairToolKind::ReverseNormal => "Reverse Normal",
        GuiRepairToolKind::EditRegions => "Edit Regions",
        GuiRepairToolKind::ExtractLoop => "Extract Loop",
        GuiRepairToolKind::IntersectFace => "Intersect Face",
        GuiRepairToolKind::BoundaryTrim => "Boundary Trim",
        GuiRepairToolKind::ExtendFaces => "Extend Faces",
        GuiRepairToolKind::BoundaryPatch => "Boundary Patch",
        GuiRepairToolKind::None => "Repair",
    }
}

fn draw_find_errors(ui: &Ui, env: &GuiRepairEnvironmentState, actions: &mut Vec<GuiShellAction>) {
    ui.text("Bodies");
    ui.text(format!("Selected: {}", env.find_errors_selected_bodies));
    if widget_abi::button(ui, "Select All", [120.0, 0.0]) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::FindErrorsSelectAll,
        ));
    }
    if let Some(issues) = env.last_find_errors_issues {
        ui.separator();
        if issues == 0 {
            ui.text_colored([0.22, 0.78, 0.36, 1.0], "0 Errors Found");
        } else {
            ui.text_colored(
                [0.96, 0.72, 0.18, 1.0],
                format!("{issues} Face Orientation Issues"),
            );
        }
    }
    ui.separator();
    let ok_disabled = env.find_errors_selected_bodies == 0;
    {
        let _d = ui.begin_disabled(ok_disabled);
        if widget_abi::button(ui, "OK", [76.0, 0.0]) && !ok_disabled {
            actions.push(GuiShellAction::RepairBodies(
                GuiRepairBodiesAction::FindErrorsRun,
            ));
        }
    }
    ui.same_line();
    if widget_abi::button(ui, "Cancel", [76.0, 0.0]) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::CloseTool,
        ));
    }
}

fn draw_heal_errors(
    ui: &Ui,
    env: &GuiRepairEnvironmentState,
    local: &mut RepairToolLocalState,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text(format!("Bodies: {}", env.heal_selected_bodies));
    if widget_abi::button(ui, "Select Body", [120.0, 0.0]) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::HealSelectBody,
        ));
    }
    ui.text("Allowable Change");
    ui.set_next_item_width(140.0);
    ui.input_text("##heal-allowable-change", &mut local.heal_allowable_change)
        .build();
    let parsed_mm = parse_mm_value(&local.heal_allowable_change);
    let can_analyze = env.heal_selected_bodies > 0 && parsed_mm.is_some();
    {
        let _d = ui.begin_disabled(!can_analyze);
        if widget_abi::button(ui, "Analyze", [100.0, 0.0])
            && let Some(mm) = parsed_mm
        {
            actions.push(GuiShellAction::RepairBodies(
                GuiRepairBodiesAction::HealAnalyze {
                    allowable_change_mm: mm,
                },
            ));
        }
    }
    if let Some((fixed, mm)) = env.heal_analyzed_fixed {
        ui.separator();
        ui.text_colored(
            [0.22, 0.78, 0.36, 1.0],
            format!("{fixed} errors fixed at {mm:.3} mm"),
        );
    }
    ui.separator();
    let can_ok = env.heal_analyzed_fixed.is_some() && parsed_mm.is_some();
    {
        let _d = ui.begin_disabled(!can_ok);
        if widget_abi::button(ui, "OK", [76.0, 0.0])
            && let Some(mm) = parsed_mm
        {
            actions.push(GuiShellAction::RepairBodies(
                GuiRepairBodiesAction::HealCommit {
                    allowable_change_mm: mm,
                },
            ));
        }
    }
    ui.same_line();
    if widget_abi::button(ui, "Cancel", [76.0, 0.0]) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::CloseTool,
        ));
    }
}

fn draw_unstitch(ui: &Ui, env: &GuiRepairEnvironmentState, actions: &mut Vec<GuiShellAction>) {
    let selected = usize::from(env.selected_face_index.is_some());
    ui.text("Faces");
    ui.text(if selected == 0 {
        "Select faces to unstitch".to_owned()
    } else {
        format!("{selected} face selected")
    });
    ui.separator();
    let disabled = selected == 0;
    {
        let _d = ui.begin_disabled(disabled);
        if widget_abi::button(ui, "OK", [72.0, 0.0]) && !disabled {
            actions.push(GuiShellAction::RepairBodies(
                GuiRepairBodiesAction::UnstitchApply,
            ));
            actions.push(GuiShellAction::RepairBodies(
                GuiRepairBodiesAction::CloseTool,
            ));
        }
        ui.same_line();
        if widget_abi::button(ui, "Apply", [72.0, 0.0]) && !disabled {
            actions.push(GuiShellAction::RepairBodies(
                GuiRepairBodiesAction::UnstitchApply,
            ));
        }
    }
    ui.same_line();
    if widget_abi::button(ui, "Cancel", [72.0, 0.0]) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::CloseTool,
        ));
    }
}

fn draw_stitch(ui: &Ui, env: &GuiRepairEnvironmentState, actions: &mut Vec<GuiShellAction>) {
    ui.text("Selection");
    if mode_button(
        ui,
        "Surface",
        env.stitch_mode == GuiRepairStitchMode::Surface,
    ) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::StitchSetMode(GuiRepairStitchMode::Surface),
        ));
    }
    ui.same_line();
    if mode_button(ui, "Body", env.stitch_mode == GuiRepairStitchMode::Body) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::StitchSetMode(GuiRepairStitchMode::Body),
        ));
    }
    ui.text(if env.stitch_body_selected {
        format!("Selected: {}", env.body_name)
    } else {
        "Select repair body".to_owned()
    });
    if widget_abi::button(ui, "Select Repair Body", [144.0, 0.0]) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::StitchSelectBody,
        ));
    }
    ui.separator();
    let disabled = !env.stitch_body_selected;
    {
        let _d = ui.begin_disabled(disabled);
        if widget_abi::button(ui, "OK", [76.0, 0.0]) && !disabled {
            actions.push(GuiShellAction::RepairBodies(
                GuiRepairBodiesAction::StitchCommit,
            ));
        }
    }
    ui.same_line();
    if widget_abi::button(ui, "Cancel", [76.0, 0.0]) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::CloseTool,
        ));
    }
}

fn draw_transfer_surface(
    ui: &Ui,
    local: &mut RepairToolLocalState,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text("Surfaces");
    ui.checkbox("Create New Composite", &mut local.transfer_create_composite);
    ui.separator();
    let disabled = local.transfer_create_composite;
    {
        let _d = ui.begin_disabled(disabled);
        ui.text("Destination Body");
        let _ = widget_abi::button(ui, "Select Destination Body", [180.0, 0.0]);
        ui.text("Gap Tolerance");
        ui.set_next_item_width(140.0);
        ui.input_text("##transfer-gap-tol", &mut local.transfer_gap_tolerance)
            .build();
        ui.checkbox("Maintain as surface", &mut local.transfer_maintain_surface);
    }
    ui.separator();
    {
        let _d = ui.begin_disabled(true);
        let _ = widget_abi::button(ui, "OK", [72.0, 0.0]);
        ui.same_line();
        let _ = widget_abi::button(ui, "Apply", [72.0, 0.0]);
    }
    ui.same_line();
    if widget_abi::button(ui, "Cancel", [72.0, 0.0]) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::CloseTool,
        ));
    }
}

fn draw_reverse_normal(
    ui: &Ui,
    env: &GuiRepairEnvironmentState,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text("Selection Mode");
    if mode_button(ui, "Face", env.reverse_mode == GuiRepairReverseMode::Face) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::ReverseSetMode(GuiRepairReverseMode::Face),
        ));
    }
    ui.same_line();
    if mode_button(ui, "Lump", env.reverse_mode == GuiRepairReverseMode::Lump) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::ReverseSetMode(GuiRepairReverseMode::Lump),
        ));
    }
    let has_selection = env.selected_face_index.is_some();
    ui.text(if has_selection {
        "1 face selected".to_owned()
    } else if env.reverse_mode == GuiRepairReverseMode::Lump {
        "Select a lump to reverse".to_owned()
    } else {
        "Select a face to reverse".to_owned()
    });
    ui.separator();
    let disabled = !has_selection;
    {
        let _d = ui.begin_disabled(disabled);
        if widget_abi::button(ui, "OK", [72.0, 0.0]) && !disabled {
            actions.push(GuiShellAction::RepairBodies(
                GuiRepairBodiesAction::ReverseApply,
            ));
            actions.push(GuiShellAction::RepairBodies(
                GuiRepairBodiesAction::CloseTool,
            ));
        }
        ui.same_line();
        if widget_abi::button(ui, "Apply", [72.0, 0.0]) && !disabled {
            actions.push(GuiShellAction::RepairBodies(
                GuiRepairBodiesAction::ReverseApply,
            ));
        }
    }
    ui.same_line();
    if widget_abi::button(ui, "Cancel", [72.0, 0.0]) {
        actions.push(GuiShellAction::RepairBodies(
            GuiRepairBodiesAction::CloseTool,
        ));
    }
}

pub(super) fn mode_button(ui: &Ui, label: &str, selected: bool) -> bool {
    let active_color = ui.style_color(imgui::StyleColor::ButtonActive);
    let _token = selected.then(|| ui.push_style_color(imgui::StyleColor::Button, active_color));
    widget_abi::button(ui, label, [84.0, 0.0])
}

fn parse_mm_value(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    let number = trimmed
        .strip_suffix("mm")
        .or_else(|| trimmed.strip_suffix("MM"))
        .unwrap_or(trimmed)
        .trim();
    let val: f64 = number.parse().ok()?;
    (val.is_finite() && val > 0.0).then_some(val)
}
