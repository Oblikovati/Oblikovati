// SPDX-License-Identifier: GPL-2.0-only
//! One sketch's browser row: choosing, opening and its menu.
use super::*;
use crate::application::model_browser::relationships::RelatedRow;
pub(super) fn sketch_row(
    ui: &Ui,
    state: &GuiCommandState,
    row: &GuiBrowserSketch,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let _sketch = ui.push_id(format!("sketch-{}", row.id.0));
    let is_spatial = row.inspection.as_ref().is_ok_and(|info| info.plane == "3D");
    let action = if is_spatial {
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::Edit(row.id))
    } else {
        GuiShellAction::EditSketch {
            document: state.document.unwrap_or(0),
            sketch: row.id,
        }
    };
    if sketch_selectable(
        ui,
        row,
        view,
        state
            .browser
            .as_ref()
            .is_some_and(|browser| browser.selected_sketches.contains(&row.id)),
    ) {
        view.selected_origin_row = None;
        view.origin_folder_chosen = false;
        sketch_activation(ui, state, row.id, &action, actions);
    }
    #[cfg(test)]
    view.test_sketch_bounds
        .insert(row.id.0, [ui.item_rect_min(), ui.item_rect_max()]);
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::TreeItem, &row.name, true);
    sketch_context_menu(ui, state, row, view, action, actions);
    sketch_blocks::block_instances(ui, state, row.id, view, actions);
    super::browser_sketch_images::sketch_images(ui, state, row.id, actions);
    rectangular_patterns(ui, state, row.id, actions);
    circular_patterns(ui, state, row.id, actions);
    curves_on_face(ui, state, row.id, actions);
    sketch_child_rows_curves(ui, state, row.id, actions);
}
#[path = "browser_sketch_curves.rs"]
mod curves;
#[path = "browser_sketch_blocks.rs"]
pub(crate) mod sketch_blocks;

fn sketch_child_rows_curves(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    curves::projected_curves(ui, state, sketch, actions);
    curves::silhouette_curves(ui, state, sketch, actions);
    curves::equation_curves(ui, state, sketch, actions);
}
fn curves_on_face(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(browser) = &state.browser else {
        return;
    };
    ui.indent();
    for row in browser
        .curves_on_face
        .iter()
        .filter(|row| row.sketch == sketch)
    {
        let _id = ui.push_id(format!("curve-on-face-{}", row.id.0));
        let position = ui.cursor_screen_pos();
        let selected = state
            .spatial_line
            .as_ref()
            .and_then(|l| l.curve_on_face.selected_curve)
            == Some((sketch, row.id));
        let _ = crate::widget_abi::selectable(ui, "##curve-on-face", selected, true);
        crate::widget_abi::literal_text(
            ui,
            position,
            ui.style_color(StyleColor::Text),
            &format!("Curve On Face{}", row.ordinal),
        );
        if let Some(_popup) = ui.begin_popup_context_item() {
            if ui.menu_item("Repeat Curve on Face") {
                actions.push(GuiShellAction::SpatialSketch(
                    crate::GuiSpatialSketchAction::StartCurveOnFace,
                ));
            }
            if ui.menu_item("Insert Point") {
                actions.push(GuiShellAction::SpatialSketch(
                    crate::GuiSpatialSketchAction::InsertCurveOnFacePoint {
                        sketch,
                        curve: row.id,
                    },
                ));
            }
            if ui
                .menu_item_config("Close Spline")
                .selected(row.closed)
                .build()
            {
                actions.push(GuiShellAction::SpatialSketch(
                    crate::GuiSpatialSketchAction::ToggleCurveOnFaceClosed {
                        sketch,
                        curve: row.id,
                    },
                ));
            }
            if ui
                .menu_item_config("Break Link")
                .enabled(!row.link_broken)
                .build()
            {
                actions.push(GuiShellAction::SpatialSketch(
                    crate::GuiSpatialSketchAction::BreakCurveOnFaceLink {
                        sketch,
                        curve: row.id,
                    },
                ));
            }
            ui.separator();
            if ui.menu_item("Delete") {
                actions.push(GuiShellAction::SpatialSketch(
                    crate::GuiSpatialSketchAction::DeleteCurveOnFace {
                        sketch,
                        curve: row.id,
                    },
                ));
            }
            if ui.menu_item("Finish 3D Sketch") {
                actions.push(GuiShellAction::SpatialSketch(
                    crate::GuiSpatialSketchAction::Finish,
                ));
            }
        }
    }
    ui.unindent();
}
fn circular_patterns(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(browser) = &state.browser else {
        return;
    };
    ui.indent();
    for row in browser
        .circular_patterns
        .iter()
        .filter(|row| row.sketch == sketch)
    {
        let _id = ui.push_id(format!("circular-pattern-{}", row.pattern.id.0));
        let position = ui.cursor_screen_pos();
        let edit_action =
            GuiShellAction::SketchCircularPattern(crate::GuiSketchCircularPatternAction::Edit {
                sketch,
                pattern: row.pattern.id,
            });
        let select_action = GuiShellAction::SketchCircularPattern(
            crate::GuiSketchCircularPatternAction::SelectBrowserEntry {
                sketch,
                pattern: row.pattern.id,
            },
        );
        if crate::widget_abi::selectable(ui, "##circular-pattern", false, true) {
            if ui.is_mouse_double_clicked(MouseButton::Left) && edit_action.dispatchable(state) {
                actions.push(edit_action.clone());
            } else if select_action.dispatchable(state) {
                actions.push(select_action);
            }
        }
        crate::widget_abi::literal_text(
            ui,
            position,
            ui.style_color(StyleColor::Text),
            &format!("Circular Pattern{}", row.ordinal),
        );
        if let Some(_popup) = ui.begin_popup_context_item()
            && ui
                .menu_item_config("Edit Pattern")
                .enabled(edit_action.dispatchable(state))
                .build()
        {
            actions.push(edit_action);
        }
    }
    ui.unindent();
}
fn rectangular_patterns(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(browser) = &state.browser else {
        return;
    };
    ui.indent();
    for row in browser
        .rectangular_patterns
        .iter()
        .filter(|row| row.sketch == sketch)
    {
        let _id = ui.push_id(format!("rectangular-pattern-{}", row.pattern.id.0));
        let position = ui.cursor_screen_pos();
        let action = GuiShellAction::OpenSketchPattern {
            sketch,
            pattern: row.pattern.id,
        };
        if crate::widget_abi::selectable(ui, "##pattern", false, true)
            && ui.is_mouse_double_clicked(MouseButton::Left)
            && action.dispatchable(state)
        {
            actions.push(action.clone());
        }
        crate::widget_abi::literal_text(
            ui,
            position,
            ui.style_color(StyleColor::Text),
            &format!("Rectangular Pattern{}", row.ordinal),
        );
        if let Some(_popup) = ui.begin_popup_context_item()
            && ui
                .menu_item_config("Edit Pattern")
                .enabled(action.dispatchable(state))
                .build()
        {
            actions.push(action);
        }
    }
    ui.unindent();
}
fn sketch_activation(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    edit: &GuiShellAction,
    actions: &mut Vec<GuiShellAction>,
) {
    let select = GuiShellAction::SelectBrowserSketch {
        document: state.document.unwrap_or(0),
        sketch,
        // #3811: edit activation must retain its sketch even after a modified first click.
        toggle: !ui.is_mouse_double_clicked(MouseButton::Left)
            && (ui.io().key_shift || ui.io().key_ctrl),
    };
    if select.dispatchable(state) {
        actions.push(select);
    }
    if ui.is_mouse_double_clicked(MouseButton::Left) && edit.dispatchable(state) {
        actions.push(edit.clone());
    }
}
fn sketch_selectable(ui: &Ui, row: &GuiBrowserSketch, view: &BrowserView, selected: bool) -> bool {
    let [x, y] = ui.cursor_screen_pos();
    let activated = crate::widget_abi::selectable(ui, "##sketch-row", selected, true);
    // Literal labels are drawn separately so imported names containing ## remain visible.
    crate::browser::browser_art::prefix(ui, view, crate::icons::IconGlyph::CreateSketch, [x, y]);
    let fully_constrained = is_sketch_fully_constrained(row);
    if fully_constrained {
        draw_fully_constrained_pin(ui, [x, y]);
    }
    let caption_x = x + 20.;
    crate::widget_abi::literal_text(
        ui,
        [caption_x, y],
        ui.style_color(StyleColor::Text),
        &row.name,
    );
    let metadata = sketch_metadata(row);
    let metadata_x = caption_x + ui.calc_text_size(&row.name)[0] + 14.;
    let row_height = ui.text_line_height();
    let _badge = crate::ui_scale::group_caption_font(ui);
    let metadata_y = y + ((row_height - ui.text_line_height()) * 0.5).floor();
    let badge_color = if fully_constrained {
        crate::theme::success_accent(ui)
    } else {
        ui.style_color(StyleColor::TextDisabled)
    };
    crate::widget_abi::literal_text(ui, [metadata_x, metadata_y], badge_color, &metadata);
    if fully_constrained {
        let tag_x = metadata_x + ui.calc_text_size(&metadata)[0] + 6.;
        crate::widget_abi::literal_text(
            ui,
            [tag_x, metadata_y],
            badge_color,
            "[Fully Constrained]",
        );
    }
    if ui.is_item_hovered() {
        ui.tooltip_text(sketch_tooltip(row));
    }
    activated
}
/// Draw a pushpin badge on the bottom-right corner of a fully constrained sketch icon (#4200).
fn draw_fully_constrained_pin(ui: &Ui, [x, y]: [f32; 2]) {
    let icon_top = y + (ui.text_line_height() - 16.) * 0.5;
    let center = [x + 13., icon_top + 11.];
    let draw = ui.get_window_draw_list();
    let accent = crate::theme::success_accent(ui);
    draw.add_circle(center, 4., ui.style_color(StyleColor::WindowBg))
        .filled(true)
        .build();
    draw.add_circle(center, 2.7, accent).filled(true).build();
    draw.add_line(
        [center[0] - 1.5, center[1] + 1.5],
        [center[0] - 4.5, center[1] + 4.5],
        accent,
    )
    .thickness(1.5)
    .build();
}
/// True when a planar sketch is solved with zero degrees of freedom and no constraint errors (#4200).
pub(crate) fn is_sketch_fully_constrained(row: &GuiBrowserSketch) -> bool {
    row.inspection
        .as_ref()
        .is_ok_and(|summary| summary.dof == 0 && summary.healthy && summary.plane != "3D")
}
fn sketch_context_menu(
    ui: &Ui,
    state: &GuiCommandState,
    row: &GuiBrowserSketch,
    view: &mut BrowserView,
    action: GuiShellAction,
    actions: &mut Vec<GuiShellAction>,
) {
    let select = GuiShellAction::SelectBrowserSketch {
        document: state.document.unwrap_or(0),
        sketch: row.id,
        toggle: false,
    };
    // An open sketch keeps what its tools chose; a right-click there only asks for the menu.
    let may_choose =
        select.dispatchable(state) && state.authoring != crate::GuiAuthoringContext::Sketch;
    if may_choose && ui.is_item_hovered() && ui.is_mouse_clicked(imgui::MouseButton::Right) {
        view.selected_origin_row = None;
        view.origin_folder_chosen = false;
        actions.push(select);
    }
    let Some(_popup) = ui.begin_popup_context_item() else {
        return;
    };
    let is_spatial = row.inspection.as_ref().is_ok_and(|info| info.plane == "3D");
    let edit_label = if is_spatial {
        "Edit 3D Sketch"
    } else {
        "Edit Sketch"
    };
    let edit_selected = ui
        .menu_item_config(edit_label)
        .enabled(action.dispatchable(state))
        .build();
    #[cfg(test)]
    {
        view.test_edit_bounds = Some([ui.item_rect_min(), ui.item_rect_max()]);
    }
    if edit_selected {
        actions.push(action);
    }
    let edit_coord = GuiShellAction::SketchCoordinateSystem(crate::GuiSketchCoordAction::Start {
        document: state.document.unwrap_or(0),
        sketch: row.id,
    });
    if ui
        .menu_item_config("Edit Coordinate System")
        .enabled(edit_coord.dispatchable(state) && row.inspection.is_ok())
        .build()
    {
        actions.push(edit_coord);
    }
    use crate::application::workspace_layout::browser_view::muted_menu_item;
    muted_menu_item(ui, "Redefine");
    muted_menu_item(
        ui,
        if is_spatial && row.consumed_by.is_some() {
            "Unshare"
        } else {
            "Share Sketch"
        },
    );
    if ui.menu_item("Properties") {
        view.geometry.request(row.id, row.line_style.clone());
    }
    crate::sketch_delete::sketch_delete_menu(ui, state, row, view, actions);
    muted_menu_item(ui, "Measure");
    let visibility = GuiShellAction::SetSketchVisibility {
        document: state.document.unwrap_or(0),
        sketch: row.id,
        visible: !row.visible,
    };
    if ui
        .menu_item_config("Visibility")
        .selected(row.visible)
        .enabled(visibility.dispatchable(state))
        .build()
    {
        actions.push(visibility);
    }
    #[cfg(test)]
    {
        view.test_visibility_bounds = Some([ui.item_rect_min(), ui.item_rect_max()]);
    }
    if ui
        .menu_item_config("Dimension Visibility")
        .selected(row.dimensions_shown)
        .enabled(row.visible)
        .build()
    {
        actions.push(GuiShellAction::BrowserChoice {
            document: state.document.unwrap_or(0),
            choice: crate::GuiBrowserChoice::SketchDimensionsShown {
                sketch: row.id,
                shown: !row.dimensions_shown,
            },
        });
    }
    if ui.menu_item("Show Input")
        && let Some(RelatedRow::Origin(place)) = state.browser.as_ref().and_then(|browser| {
            crate::application::model_browser::relationships::plane_of_sketch(browser, row.id)
        })
    {
        view.selected_origin_row = Some(place);
        actions.push(GuiShellAction::BrowserChoice {
            document: state.document.unwrap_or(0),
            choice: crate::GuiBrowserChoice::Nothing,
        });
    }
    if ui.menu_item("Relationships") {
        view.relationships.request(RelatedRow::Sketch(row.id));
    }
    muted_menu_item(ui, "Export Sketch As");
}
#[cfg(test)]
fn sketch_caption(row: &GuiBrowserSketch) -> String {
    format!("{}  {}", row.name, sketch_metadata(row))
}
fn sketch_metadata(row: &GuiBrowserSketch) -> String {
    match &row.inspection {
        Ok(summary) => format!(
            "[DOF {}{}]",
            summary.dof,
            if summary.healthy { "" } else { ", sick" }
        ),
        Err(_) => "[unavailable]".into(),
    }
}
fn sketch_tooltip(row: &GuiBrowserSketch) -> String {
    match &row.inspection {
        Ok(summary) if is_sketch_fully_constrained(row) => format!(
            "Fully constrained. {} plane, {} entities. Double-click to edit.",
            summary.plane, summary.entity_count
        ),
        Ok(summary) => format!(
            "{} plane, {} entities. Double-click to edit.",
            summary.plane, summary.entity_count
        ),
        Err(cause) => format!("{}: {cause}", row.name),
    }
}

#[cfg(test)]
#[path = "browser_sketch_row/tests.rs"]
mod tests;
