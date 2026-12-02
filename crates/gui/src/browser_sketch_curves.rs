// SPDX-License-Identifier: GPL-2.0-only
//! Model browser child rows for 3D sketch projected and silhouette curves.
use crate::{GuiCommandState, GuiShellAction};
use imgui::{MouseButton, StyleColor, Ui};
use oblikovati_model::document_sketch::DocumentSketchId;

fn with_sketch_browser(
    ui: &Ui,
    state: &GuiCommandState,
    draw: impl FnOnce(&crate::GuiModelBrowser),
) {
    let Some(browser) = &state.browser else {
        return;
    };
    ui.indent();
    draw(browser);
    ui.unindent();
}

pub(super) fn projected_curves(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    with_sketch_browser(ui, state, |browser| {
        for row in browser
            .projected_curves
            .iter()
            .filter(|row| row.sketch == sketch)
        {
            let _id = ui.push_id(format!("project-to-surface-{}", row.id.0));
            let position = ui.cursor_screen_pos();
            let selected = state
                .spatial_line
                .as_ref()
                .and_then(|l| l.project_to_surface.editing)
                == Some(row.id);
            let edit = GuiShellAction::SpatialSketch(
                crate::GuiSpatialSketchAction::OpenEditProjectToSurface {
                    sketch,
                    feature: row.id,
                },
            );
            if crate::widget_abi::selectable(ui, "##project-to-surface", selected, true)
                && ui.is_mouse_double_clicked(MouseButton::Left)
                && edit.dispatchable(state)
            {
                actions.push(edit);
            }
            crate::widget_abi::literal_text(
                ui,
                position,
                ui.style_color(StyleColor::Text),
                &format!("Project to Surface{}", row.ordinal),
            );
        }
        for row in browser
            .projected_2d_sketches
            .iter()
            .filter(|row| row.sketch == sketch)
        {
            let _id = ui.push_id(format!("project-from-2d-{}", row.id.0));
            let position = ui.cursor_screen_pos();
            let select_action = GuiShellAction::SketchProjectGeometry(
                crate::GuiSketchProjectGeometryAction::SelectProjected2dChild {
                    sketch,
                    feature: row.id,
                },
            );
            if crate::widget_abi::selectable(ui, "##project-from-2d", row.selected, true)
                && select_action.dispatchable(state)
            {
                actions.push(select_action);
            }
            if let Some(_popup) = ui.begin_popup_context_item() {
                let break_action = GuiShellAction::SketchProjectGeometry(
                    crate::GuiSketchProjectGeometryAction::BreakProjected2dLink {
                        sketch,
                        feature: row.id,
                    },
                );
                if ui
                    .menu_item_config("Break Link")
                    .enabled(break_action.dispatchable(state))
                    .build()
                {
                    actions.push(break_action);
                }
            }
            crate::widget_abi::literal_text(
                ui,
                position,
                ui.style_color(StyleColor::Text),
                &row.label,
            );
        }
    });
}

pub(super) fn silhouette_curves(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    with_sketch_browser(ui, state, |browser| {
        for row in browser
            .silhouette_curves
            .iter()
            .filter(|row| row.sketch == sketch)
        {
            let _id = ui.push_id(format!("silhouette-curve-{}", row.id.0));
            let position = ui.cursor_screen_pos();
            let selected = state
                .spatial_line
                .as_ref()
                .and_then(|l| l.silhouette.editing)
                == Some((sketch, row.id));
            let _ = crate::widget_abi::selectable(ui, "##silhouette-curve", selected, true);
            if ui.is_item_hovered() && ui.is_mouse_double_clicked(imgui::MouseButton::Left) {
                actions.push(GuiShellAction::SpatialSketch(
                    crate::GuiSpatialSketchAction::EditSilhouetteCurve {
                        sketch,
                        curve: row.id,
                    },
                ));
            }
            crate::widget_abi::literal_text(
                ui,
                position,
                ui.style_color(StyleColor::Text),
                &format!("Silhouette Curve{}", row.ordinal),
            );
        }
    });
}

pub(super) fn equation_curves(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    with_sketch_browser(ui, state, |browser| {
        for row in browser
            .equation_curves
            .iter()
            .filter(|row| row.sketch == sketch)
        {
            let _id = ui.push_id(format!("equation-curve-2d-{}", row.id.0));
            let position = ui.cursor_screen_pos();
            let selected = state
                .sketch_equation_curve
                .as_ref()
                .and_then(|eq| eq.editing_entity)
                == Some(row.id);
            let _ = crate::widget_abi::selectable(ui, "##equation-curve-2d", selected, true);
            if ui.is_item_hovered() && ui.is_mouse_double_clicked(MouseButton::Left) {
                actions.push(GuiShellAction::SketchEquationCurve(
                    crate::GuiSketchEquationCurveAction::EditExisting {
                        sketch,
                        entity: row.id,
                    },
                ));
            }
            if let Some(_popup) = ui.begin_popup_context_item()
                && ui.menu_item("Edit Equation Curve")
            {
                actions.push(GuiShellAction::SketchEquationCurve(
                    crate::GuiSketchEquationCurveAction::EditExisting {
                        sketch,
                        entity: row.id,
                    },
                ));
            }
            crate::widget_abi::literal_text(
                ui,
                position,
                ui.style_color(StyleColor::Text),
                &format!("Equation Curve{}", row.ordinal),
            );
        }
    });
}
