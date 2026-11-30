// SPDX-License-Identifier: GPL-2.0-only
//! Model Browser child rows and health badges (`green check` / `warning`) for `Repaired Geometry` (#3918).
use crate::{GuiBrowserFeature, GuiCommandState, GuiModelBrowser, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::repair_bodies::RepairBodyStatus;

const GREEN_CHECK_COLOR: [f32; 4] = [0.20, 0.80, 0.36, 1.0];
const WARNING_COLOR: [f32; 4] = [0.96, 0.72, 0.16, 1.0];

/// Render feature-specific child rows (`Direct Edit`, `UCS`, `Repaired Geometry`) under a feature.
pub(crate) fn feature_child_rows(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
    view: &mut crate::application::workspace_layout::browser_view::BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::browser::browser_direct_edit::direct_edit_operation_rows(
        ui, state, browser, feature, actions,
    );
    crate::browser::browser_ucs::ucs_child_rows(ui, browser, feature, view);
    repair_child_rows(ui, state, browser, feature, actions);
}

/// Render the child repair body row (`Solid1:1` / `Base3`) and status indicator under `Repaired Geometry1`.
pub(crate) fn repair_child_rows(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(seed) = browser.repair_bodies_entries.get(&feature.id) else {
        return;
    };
    let status_badge = match seed.status {
        RepairBodyStatus::Unchecked => "",
        RepairBodyStatus::Valid => " [OK]",
        RepairBodyStatus::Warning { .. } => " [!]",
    };
    let label = format!("      {}{status_badge}", seed.body_name);
    let _id = ui.push_id(format!("repair-body-{}", feature.id.0));
    if ui.selectable_config(&label).build()
        && let Some(env) = &state.repair_environment
        && env.feature == feature.id
    {
        match env.active_tool {
            crate::GuiRepairToolKind::Stitch => {
                actions.push(GuiShellAction::RepairBodies(
                    crate::GuiRepairBodiesAction::StitchSelectBody,
                ));
            }
            crate::GuiRepairToolKind::HealErrors => {
                actions.push(GuiShellAction::RepairBodies(
                    crate::GuiRepairBodiesAction::HealSelectBody,
                ));
            }
            _ => {}
        }
    }
    let min = ui.item_rect_min();
    draw_status_glyph(ui, seed.status, min);

    if let Some(env) = &state.repair_environment
        && env.feature == feature.id
        && let Some(issues) = env.last_find_errors_issues
        && issues > 0
    {
        ui.text_colored(
            WARNING_COLOR,
            format!("      Errors: {issues} Face Orientation Issues"),
        );
    }
}

fn draw_status_glyph(ui: &Ui, status: RepairBodyStatus, min: [f32; 2]) {
    let x = min[0] + 4.0;
    let y = min[1] + (ui.text_line_height() - 12.0) * 0.5;
    let draw = ui.get_window_draw_list();
    match status {
        RepairBodyStatus::Valid => {
            draw.add_line([x + 1.0, y + 6.5], [x + 4.5, y + 10.0], GREEN_CHECK_COLOR)
                .thickness(2.0)
                .build();
            draw.add_line([x + 4.5, y + 10.0], [x + 11.0, y + 2.0], GREEN_CHECK_COLOR)
                .thickness(2.0)
                .build();
        }
        RepairBodyStatus::Warning { .. } => {
            draw.add_triangle(
                [x + 6.0, y + 1.0],
                [x + 1.0, y + 11.0],
                [x + 11.0, y + 11.0],
                WARNING_COLOR,
            )
            .filled(true)
            .build();
        }
        RepairBodyStatus::Unchecked => {}
    }
}
