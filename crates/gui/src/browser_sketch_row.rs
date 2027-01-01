// SPDX-License-Identifier: GPL-2.0-only
//! One sketch's browser row: choosing, opening and its menu.
#[path = "browser_face_curve_rows.rs"]
mod face_curve_rows;
#[path = "browser_sketch_patterns.rs"]
mod patterns;
use super::*;
use crate::accessible_controls::AccessibleControls;
use crate::application::model_browser::relationships::RelatedRow;
use crate::declarative::browser_rename_field::rename_field;
use patterns::{circular_patterns, equation_curves, rectangular_patterns};
pub(super) fn sketch_row(
    ui: &Ui,
    state: &GuiCommandState,
    row: &GuiBrowserSketch,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let _sketch = ui.push_id(format!("sketch-{}", row.id.0));
    let action = sketch_edit_action(state, row);
    let chosen = is_sketch_selected(state, row.id);
    if sketch_selectable(ui, row, view, chosen) {
        view.selected_origin_row = None;
        view.origin_folder_chosen = false;
        sketch_activation(ui, state, row.id, &action, actions);
    }
    record_sketch_item(ui, row, view, chosen);
    found_row::scroll_to(ui, state, GuiBrowserRow::Sketch(row.id));
    SketchMenuCtx { ui, state, row }.draw(view, action, actions);
    sketch_children(ui, state, (row.id, view), actions);
}
fn is_sketch_selected(state: &GuiCommandState, id: DocumentSketchId) -> bool {
    let is_found = found_row::is_found(state, GuiBrowserRow::Sketch(id));
    is_found
        || state
            .browser
            .as_ref()
            .is_some_and(|b| b.selected_sketches.contains(&id))
}
fn sketch_edit_action(state: &GuiCommandState, row: &GuiBrowserSketch) -> GuiShellAction {
    if row.inspection.as_ref().is_ok_and(|info| info.plane == "3D") {
        GuiShellAction::Command("Sketch3D.Edit")
    } else {
        GuiShellAction::EditSketch {
            document: state.document.unwrap_or(0),
            sketch: row.id,
        }
    }
}
fn record_sketch_item(ui: &Ui, row: &GuiBrowserSketch, view: &mut BrowserView, chosen: bool) {
    #[cfg(test)]
    view.test_sketch_bounds
        .insert(row.id.0, [ui.item_rect_min(), ui.item_rect_max()]);
    let _ = view;
    let role = crate::GuiAccessibleRole::TreeItem;
    crate::accessibility::record_last_item_checked(ui, role, &row.name, true, Some(chosen));
}
fn sketch_children(
    ui: &Ui,
    state: &GuiCommandState,
    (sketch, view): (DocumentSketchId, &mut BrowserView),
    actions: &mut Vec<GuiShellAction>,
) {
    rectangular_patterns(ui, state, sketch, actions);
    circular_patterns(ui, state, sketch, actions);
    equation_curves(ui, state, sketch, actions);
    face_curve_rows::draw(ui, state, sketch, actions);
    super::block_rows::instance_rows(ui, state, (sketch, view), actions);
    super::image_rows::image_rows(ui, state, sketch, actions);
}
fn sketch_activation(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    edit: &GuiShellAction,
    actions: &mut Vec<GuiShellAction>,
) {
    let dbl = ui.is_mouse_double_clicked(MouseButton::Left);
    // #3811: edit activation must retain its sketch even after a modified first click.
    let toggle = !dbl && (ui.io().key_shift || ui.io().key_ctrl);
    let select = select_sketch_action(state, sketch, toggle);
    if select.dispatchable(state) {
        actions.push(select);
    }
    if dbl && edit.dispatchable(state) {
        actions.push(edit.clone());
    }
}
fn select_sketch_action(
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    toggle: bool,
) -> GuiShellAction {
    GuiShellAction::SelectBrowserSketch {
        document: state.document.unwrap_or(0),
        sketch,
        toggle,
    }
}
fn sketch_selectable(ui: &Ui, row: &GuiBrowserSketch, view: &BrowserView, selected: bool) -> bool {
    let [x, y] = ui.cursor_screen_pos();
    let activated = crate::widget_abi::selectable(ui, "##sketch-row", selected, true);
    // Literal labels are drawn separately so imported names containing ## remain visible.
    crate::browser::browser_art::prefix(ui, view, crate::icons::IconGlyph::CreateSketch, [x, y]);
    let constrained = is_sketch_fully_constrained(row);
    if constrained {
        draw_fully_constrained_pin(ui, [x, y]);
    }
    let caption_x = x + 20.;
    let color = ui.style_color(StyleColor::Text);
    crate::widget_abi::literal_text(ui, [caption_x, y], color, &row.name);
    draw_sketch_badges(ui, row, [caption_x, y], constrained);
    if ui.is_item_hovered() {
        ui.tip_text(sketch_tooltip(row));
    }
    activated
}
fn draw_sketch_badges(ui: &Ui, row: &GuiBrowserSketch, [cx, y]: [f32; 2], constrained: bool) {
    let metadata = sketch_metadata(row);
    let mx = cx + ui.calc_text_size(&row.name)[0] + 14.;
    let row_h = ui.text_line_height();
    let _badge = crate::ui_scale::group_caption_font(ui);
    let my = y + ((row_h - ui.text_line_height()) * 0.5).floor();
    let color = if constrained {
        crate::theme::success_accent(ui)
    } else {
        ui.style_color(StyleColor::TextDisabled)
    };
    crate::widget_abi::literal_text(ui, [mx, my], color, &metadata);
    if constrained {
        let tx = mx + ui.calc_text_size(&metadata)[0] + 6.;
        crate::widget_abi::literal_text(ui, [tx, my], color, "[Fully Constrained]");
    }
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
struct SketchMenuCtx<'a> {
    ui: &'a Ui,
    state: &'a GuiCommandState,
    row: &'a GuiBrowserSketch,
}
impl SketchMenuCtx<'_> {
    fn draw(
        &self,
        view: &mut BrowserView,
        action: GuiShellAction,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.select_on_right_click(view, actions);
        let Some(_popup) = self.ui.item_menu(None) else {
            return;
        };
        let spatial = self.row.inspection.as_ref().is_ok_and(|i| i.plane == "3D");
        self.edit_items(spatial, view, action, actions);
        self.property_items(spatial, view, actions);
        self.visibility_items(view, actions);
        self.tail_items(view, actions);
    }
    fn select_on_right_click(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        let document = self.state.document.unwrap_or(0);
        let select = GuiShellAction::SelectBrowserSketch {
            document,
            sketch: self.row.id,
            toggle: false,
        };
        // An open sketch keeps what its tools chose; a right-click there only asks for the menu.
        let ok = select.dispatchable(self.state)
            && self.state.authoring != crate::GuiAuthoringContext::Sketch;
        if ok && self.ui.is_item_hovered() && self.ui.is_mouse_clicked(MouseButton::Right) {
            view.selected_origin_row = None;
            view.origin_folder_chosen = false;
            actions.push(select);
        }
    }
    fn edit_items(
        &self,
        spatial: bool,
        view: &mut BrowserView,
        action: GuiShellAction,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.edit_sketch_item(spatial, view, action, actions);
        let coord = GuiShellAction::Command("Sketch.EditCoordinateSystem");
        let ok = coord.dispatchable(self.state) && self.row.inspection.is_ok() && !spatial;
        if self
            .ui
            .menu_row_config("Edit Coordinate System")
            .enabled(ok)
            .build()
        {
            actions.push(coord);
        }
    }
    fn edit_sketch_item(
        &self,
        spatial: bool,
        view: &mut BrowserView,
        action: GuiShellAction,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let label = if spatial {
            "Edit 3D Sketch"
        } else {
            "Edit Sketch"
        };
        let ok = action.dispatchable(self.state);
        let chosen = self.ui.menu_row_config(label).enabled(ok).build();
        record_edit_bounds(self.ui, view);
        if chosen {
            actions.push(action);
        }
    }
    fn property_items(
        &self,
        spatial: bool,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        use crate::application::workspace_layout::browser_view::muted_menu_item;
        muted_menu_item(self.ui, "Redefine");
        self.share_item(actions);
        self.sketch_properties_item(spatial, view);
        crate::sketch_delete::sketch_delete_menu(self.ui, self.state, self.row, view, actions);
        self.name_field(view, actions);
        muted_menu_item(self.ui, "Measure");
    }

    fn name_field(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        if self.state.transaction_open {
            return;
        }
        let typed = &mut view.representations.rename_buffer;
        let Some(name) = rename_field(self.ui, typed, &self.row.name) else {
            return;
        };
        let (document, sketch) = (self.state.document.unwrap_or(0), self.row.id);
        let choice = crate::GuiBrowserChoice::RenameSketch { sketch, name };
        actions.push(GuiShellAction::BrowserChoice { document, choice });
    }

    /// Only a sketch below a feature can be shared; a shared one can always go back.
    fn share_item(&self, actions: &mut Vec<GuiShellAction>) {
        let shared = self.row.is_shared();
        let choice = crate::GuiBrowserChoice::ShareSketch {
            sketch: self.row.id,
            shared: !shared,
        };
        let document = self.state.document.unwrap_or(0);
        let share = GuiShellAction::BrowserChoice { document, choice };
        let applies = shared || self.row.consumed_by.is_some();
        let enabled = applies && share.dispatchable(self.state);
        let item = self.ui.menu_row_config(share_sketch_label(shared));
        if item.enabled(enabled).build() {
            actions.push(share);
        }
    }

    fn sketch_properties_item(&self, spatial: bool, view: &mut BrowserView) {
        if self
            .ui
            .menu_row_config("Properties")
            .enabled(!spatial)
            .build()
        {
            view.geometry
                .request(self.row.id, self.row.line_style.clone());
        }
    }
    fn visibility_items(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        let doc = self.state.document.unwrap_or(0);
        self.sketch_visibility_item(doc, view, actions);
        self.dimension_visibility_item(doc, actions);
    }
    fn sketch_visibility_item(
        &self,
        doc: u64,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let vis = self.visibility_action(doc);
        let ok = vis.dispatchable(self.state);
        if self
            .ui
            .menu_row_config("Visibility")
            .selected(self.row.visible)
            .enabled(ok)
            .build()
        {
            actions.push(vis);
        }
        record_vis_bounds(self.ui, view);
    }
    fn visibility_action(&self, document: u64) -> GuiShellAction {
        GuiShellAction::SetSketchVisibility {
            document,
            sketch: self.row.id,
            visible: !self.row.visible,
        }
    }
    fn dimension_visibility_item(&self, document: u64, actions: &mut Vec<GuiShellAction>) {
        let shown = self.row.dimensions_shown;
        let item = self
            .ui
            .menu_row_config("Dimension Visibility")
            .selected(shown)
            .enabled(self.row.visible);
        if item.build() {
            let choice = crate::GuiBrowserChoice::SketchDimensionsShown {
                sketch: self.row.id,
                shown: !shown,
            };
            actions.push(GuiShellAction::BrowserChoice { document, choice });
        }
    }
    fn tail_items(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        use crate::application::workspace_layout::browser_view::muted_menu_item;
        if self.ui.menu_row("Show Input") {
            self.select_input_plane(view, actions);
        }
        if self.ui.menu_row("Relationships") {
            view.relationships.request(RelatedRow::Sketch(self.row.id));
        }
        muted_menu_item(self.ui, "Export Sketch As");
        crate::declarative::addin_menu::draw_addin_rows(self.ui, self.state, "sketch", actions);
    }

    fn select_input_plane(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        let Some(RelatedRow::Origin(place)) = self.state.browser.as_ref().and_then(|b| {
            crate::application::model_browser::relationships::plane_of_sketch(b, self.row.id)
        }) else {
            return;
        };
        view.selected_origin_row = Some(place);
        let choice = oblikovati_command_core::OriginItem::ALL
            .get(place)
            .copied()
            .map_or(
                crate::GuiBrowserChoice::Nothing,
                crate::GuiBrowserChoice::Origin,
            );
        actions.push(GuiShellAction::BrowserChoice {
            document: self.state.document.unwrap_or(0),
            choice,
        });
    }
}
fn share_sketch_label(shared: bool) -> &'static str {
    if shared { "Unshare" } else { "Share Sketch" }
}
fn record_edit_bounds(ui: &Ui, view: &mut BrowserView) {
    #[cfg(test)]
    {
        view.test_edit_bounds = Some([ui.item_rect_min(), ui.item_rect_max()]);
    }
    let _ = (ui, view);
}
fn record_vis_bounds(ui: &Ui, view: &mut BrowserView) {
    #[cfg(test)]
    {
        view.test_visibility_bounds = Some([ui.item_rect_min(), ui.item_rect_max()]);
    }
    let _ = (ui, view);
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
